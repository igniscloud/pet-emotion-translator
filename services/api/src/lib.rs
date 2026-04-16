use std::env;

use base64::Engine;
use ignis_sdk::http::{Context, Router};
use serde::{Deserialize, Serialize};
use wstd::http::{Body, Client, Method, Request, Response, Result, StatusCode};
use wstd::time::Duration;

const MAX_UPLOAD_BYTES: usize = 18 * 1024 * 1024;
const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024;
const DEFAULT_BASE_URL: &str = "https://api.hpc-ai.com/inference/v1";
const DEFAULT_MODEL: &str = "moonshotai/kimi-k2.5";

#[wstd::http_server]
async fn main(req: Request<Body>) -> Result<Response<Body>> {
    let router = build_router();
    Ok(router.handle(req).await)
}

fn build_router() -> Router {
    let mut router = Router::new();

    router
        .get("/health", |_context: Context| async move {
            json_response(
                StatusCode::OK,
                &serde_json::json!({ "ok": true, "service": "pet-emotion-api" }),
            )
        })
        .expect("register GET /health");

    router
        .get("/api/health", |_context: Context| async move {
            json_response(
                StatusCode::OK,
                &serde_json::json!({ "ok": true, "service": "pet-emotion-api" }),
            )
        })
        .expect("register GET /api/health");

    router
        .post("/analyze", |context: Context| async move {
            match handle_analyze(context).await {
                Ok(result) => json_response(StatusCode::OK, &result),
                Err(error) => json_response(error.status, &error),
            }
        })
        .expect("register POST /analyze");

    router
        .post("/api/analyze", |context: Context| async move {
            match handle_analyze(context).await {
                Ok(result) => json_response(StatusCode::OK, &result),
                Err(error) => json_response(error.status, &error),
            }
        })
        .expect("register POST /api/analyze");

    router
}

async fn handle_analyze(context: Context) -> std::result::Result<AnalyzeResponse, ApiError> {
    let language =
        ResponseLanguage::from_header(header_value(context.request().headers(), "x-locale"));
    let content_type = header_value(context.request().headers(), "content-type")
        .ok_or_else(|| ApiError::bad_request(language.upload_missing()))?;
    if !content_type
        .to_ascii_lowercase()
        .starts_with("multipart/form-data")
    {
        return Err(ApiError::bad_request(language.upload_format()));
    }

    let mut request = context.into_request();
    let body = request
        .body_mut()
        .contents()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|_| ApiError::bad_request(language.upload_read_failed()))?;
    if body.len() > MAX_UPLOAD_BYTES + MAX_FRAME_BYTES {
        return Err(ApiError::bad_request(language.upload_too_large_generic()));
    }

    let boundary = multipart_boundary(&content_type)
        .ok_or_else(|| ApiError::bad_request(language.upload_parse_failed()))?;
    let files = extract_file_parts(&body, &boundary, language)?;
    let original = files
        .iter()
        .find(|file| file.field_name == "file")
        .or_else(|| files.first())
        .ok_or_else(|| ApiError::bad_request(language.upload_file_missing()))?;
    validate_original_upload(original, language)?;

    let model_input = model_input_for_upload(original, &files, language)?;
    let config = VisionConfig::from_env()?;
    let model_result = call_vision_model(&config, &model_input, language).await?;
    Ok(model_result.with_disclaimer(language))
}

fn model_input_for_upload<'a>(
    original: &'a UploadFile,
    files: &'a [UploadFile],
    language: ResponseLanguage,
) -> std::result::Result<ModelInput<'a>, ApiError> {
    if original.is_image() {
        return Ok(ModelInput {
            content_type: &original.content_type,
            bytes: &original.bytes,
            source_kind: SourceKind::Image,
        });
    }

    if original.is_video() {
        let frame = files
            .iter()
            .find(|file| file.field_name == "frame" && file.is_image())
            .ok_or_else(|| ApiError::unprocessable(language.video_frame_required()))?;
        validate_frame(frame, language)?;
        return Ok(ModelInput {
            content_type: &frame.content_type,
            bytes: &frame.bytes,
            source_kind: SourceKind::VideoFrame,
        });
    }

    Err(ApiError::bad_request(language.upload_unsupported()))
}

fn validate_original_upload(
    upload: &UploadFile,
    language: ResponseLanguage,
) -> std::result::Result<(), ApiError> {
    if upload.bytes.is_empty() {
        return Err(ApiError::bad_request(language.upload_empty()));
    }
    if upload.bytes.len() > MAX_UPLOAD_BYTES {
        return Err(ApiError::bad_request(language.upload_too_large()));
    }
    if !upload.is_image() && !upload.is_video() {
        return Err(ApiError::bad_request(language.upload_unsupported()));
    }
    Ok(())
}

fn validate_frame(
    upload: &UploadFile,
    language: ResponseLanguage,
) -> std::result::Result<(), ApiError> {
    if upload.bytes.is_empty() {
        return Err(ApiError::unprocessable(language.video_frame_failed()));
    }
    if upload.bytes.len() > MAX_FRAME_BYTES {
        return Err(ApiError::unprocessable(language.video_frame_failed()));
    }
    if !upload.is_image() {
        return Err(ApiError::unprocessable(language.video_frame_failed()));
    }
    Ok(())
}

async fn call_vision_model(
    config: &VisionConfig,
    input: &ModelInput<'_>,
    language: ResponseLanguage,
) -> std::result::Result<AnalyzeResponse, ApiError> {
    let first = send_vision_request(config, input, true, language).await?;
    if first.0.is_success() {
        if let Ok(result) = parse_model_payload(&first.1, language) {
            return Ok(result);
        }
    }

    let retry = send_vision_request(config, input, false, language).await?;
    if !retry.0.is_success() {
        return Err(ApiError::model_error(language.model_failed()));
    }
    parse_model_payload(&retry.1, language)
}

async fn send_vision_request(
    config: &VisionConfig,
    input: &ModelInput<'_>,
    response_format: bool,
    language: ResponseLanguage,
) -> std::result::Result<(StatusCode, String), ApiError> {
    let body = serde_json::to_string(&build_model_request(
        config,
        input,
        response_format,
        language,
    ))
    .map_err(|_| ApiError::model_error(language.request_build_failed()))?;
    let uri = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", format!("Bearer {}", config.api_key))
        .header("content-type", "application/json")
        .body(Body::from(body))
        .map_err(|_| ApiError::model_error(language.service_unavailable()))?;

    let mut response = http_client()
        .send(request)
        .await
        .map_err(|_| ApiError::model_error(language.model_temporary_failed()))?;
    let status = response.status();
    let payload = response
        .body_mut()
        .str_contents()
        .await
        .map_err(|_| ApiError::model_error(language.result_read_failed()))?
        .to_owned();
    Ok((status, payload))
}

fn build_model_request(
    config: &VisionConfig,
    input: &ModelInput<'_>,
    response_format: bool,
    language: ResponseLanguage,
) -> serde_json::Value {
    let encoded = base64::engine::general_purpose::STANDARD.encode(input.bytes);
    let data_url = format!("data:{};base64,{}", input.content_type, encoded);
    let media_note = language.media_note(input.source_kind);
    let instruction = language.model_instruction(media_note);

    let mut request = serde_json::json!({
        "model": config.model,
        "max_tokens": 450,
        "temperature": 0.45,
        "messages": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": instruction
                    },
                    {
                        "type": "image_url",
                        "image_url": { "url": data_url }
                    }
                ]
            }
        ]
    });
    if response_format {
        request["response_format"] = serde_json::json!({ "type": "json_object" });
    }
    request
}

fn parse_model_json(
    content: &str,
    language: ResponseLanguage,
) -> std::result::Result<AnalyzeResponse, ApiError> {
    let cleaned = extract_json_object(content)
        .ok_or_else(|| ApiError::model_error(language.result_format_failed()))?;
    let mut parsed: AnalyzeResponse = serde_json::from_str(cleaned)
        .map_err(|_| ApiError::model_error(language.result_format_failed()))?;
    parsed.normalize(language);
    if parsed.pet_type == "unknown" {
        return Err(ApiError::unprocessable(language.no_clear_pet()));
    }
    Ok(parsed)
}

fn parse_model_payload(
    payload: &str,
    language: ResponseLanguage,
) -> std::result::Result<AnalyzeResponse, ApiError> {
    let content = assistant_content(payload, language)?;
    match parse_model_json(&content, language) {
        Ok(result) => Ok(result),
        Err(error) if error.status == StatusCode::UNPROCESSABLE_ENTITY => Err(error),
        Err(_) => parse_loose_model_text(&content, language),
    }
}

fn assistant_content(
    payload: &str,
    language: ResponseLanguage,
) -> std::result::Result<String, ApiError> {
    let value: serde_json::Value = serde_json::from_str(payload)
        .map_err(|_| ApiError::model_error(language.result_format_failed()))?;
    for pointer in [
        "/choices/0/message/content",
        "/choices/0/message/reasoning_content",
        "/choices/0/text",
        "/output_text",
        "/message/content",
    ] {
        if let Some(text) = text_from_json_value(value.pointer(pointer)) {
            return Ok(text);
        }
    }

    if let Some(choice) = value.pointer("/choices/0") {
        let mut strings = Vec::new();
        collect_json_strings(choice, &mut strings);
        strings.sort_by_key(|text| {
            let preferred = text.contains('{')
                || text.contains('猫')
                || text.contains('狗')
                || text.to_ascii_lowercase().contains("cat")
                || text.to_ascii_lowercase().contains("dog");
            (!preferred, std::cmp::Reverse(text.chars().count()))
        });
        if let Some(text) = strings.into_iter().find(|text| text.chars().count() > 10) {
            return Ok(text);
        }
    }

    Err(ApiError::model_error(language.no_valid_result()))
}

fn text_from_json_value(value: Option<&serde_json::Value>) -> Option<String> {
    let value = value?;
    if let Some(text) = value
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        return Some(text.to_owned());
    }
    if let Some(parts) = value.as_array() {
        let text = parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(serde_json::Value::as_str)
                    .or_else(|| part.as_str())
            })
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !text.is_empty() {
            return Some(text);
        }
    }
    if value.is_object() {
        return Some(value.to_string());
    }
    None
}

fn collect_json_strings(value: &serde_json::Value, strings: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => {
            let text = text.trim();
            if !text.is_empty() {
                strings.push(text.to_owned());
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_json_strings(item, strings);
            }
        }
        serde_json::Value::Object(map) => {
            for item in map.values() {
                collect_json_strings(item, strings);
            }
        }
        _ => {}
    }
}

fn parse_loose_model_text(
    content: &str,
    language: ResponseLanguage,
) -> std::result::Result<AnalyzeResponse, ApiError> {
    let normalized = content.trim();
    if normalized.is_empty() {
        return Err(ApiError::model_error(language.no_valid_result()));
    }

    let lower = normalized.to_ascii_lowercase();
    let no_pet = [
        "不是猫",
        "不是狗",
        "没有猫",
        "没有狗",
        "没有宠物",
        "没有明显宠物",
        "无法识别",
        "无法判断",
        "not a cat",
        "not a dog",
        "no cat",
        "no dog",
        "no pet",
        "cannot determine",
        "can't determine",
        "unable to determine",
    ]
    .iter()
    .any(|needle| lower.contains(needle) || normalized.contains(needle));
    if no_pet {
        return Err(ApiError::unprocessable(language.no_clear_pet()));
    }

    let evidence = normalized
        .replace("猫或狗", "")
        .replace("猫和狗", "")
        .replace("cat or dog", "")
        .replace("cat/dog", "");
    let evidence_lower = evidence.to_ascii_lowercase();
    let cat_seen = evidence.contains('猫')
        || evidence_lower.contains("cat")
        || evidence_lower.contains("kitten");
    let dog_seen = evidence.contains('狗')
        || evidence.contains('犬')
        || evidence.contains("金毛")
        || evidence_lower.contains("dog")
        || evidence_lower.contains("puppy")
        || evidence_lower.contains("retriever")
        || evidence_lower.contains("labrador");
    let pet_type = if dog_seen {
        "dog"
    } else if cat_seen {
        "cat"
    } else {
        return Err(ApiError::unprocessable(language.no_clear_pet()));
    };

    let mut observations = split_observations(normalized);
    if observations.len() < 2 {
        if pet_type == "cat" {
            observations.extend(language.cat_fallback_observations());
        } else {
            observations.extend(language.dog_fallback_observations());
        }
        observations.truncate(3);
    }
    let inner_voice = language.fallback_inner_voice(pet_type);
    let emotion_label = if normalized.contains("兴奋") || lower.contains("excited") {
        language.label_excited()
    } else if normalized.contains("紧张") || lower.contains("nervous") {
        language.label_nervous()
    } else if normalized.contains("放松") || lower.contains("relaxed") {
        language.label_relaxed()
    } else {
        language.label_curious()
    };

    Ok(AnalyzeResponse {
        pet_type: pet_type.to_owned(),
        emotion_label: emotion_label.to_owned(),
        emotion_labels: vec![
            emotion_label.to_owned(),
            language.label_attentive().to_owned(),
        ],
        inner_voice: inner_voice.to_owned(),
        observations,
        confidence: 0.58,
        disclaimer: String::new(),
    })
}

fn split_observations(content: &str) -> Vec<String> {
    let mut observations = content
        .split(|ch| matches!(ch, '。' | '！' | '？' | '\n' | '.' | '!' | '?'))
        .map(str::trim)
        .filter(|item| valid_observation(item))
        .take(3)
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    if observations.is_empty() {
        observations.push("画面中可以看到宠物主体和姿态".to_owned());
    }
    observations
}

fn valid_observation(item: &str) -> bool {
    let item = item.trim();
    if item.is_empty()
        || item.chars().count() > 80
        || item.chars().all(|ch| ch.is_ascii_digit())
        || item.contains('{')
        || item.contains('}')
        || item.contains("\\\"")
    {
        return false;
    }

    let lower = item.to_ascii_lowercase();
    if lower.contains("json")
        || lower.contains("pettype")
        || lower.contains("emotionlabel")
        || lower.contains("emotionlabels")
        || lower.contains("innervoice")
        || lower.contains("observations")
        || lower.contains("confidence")
        || lower.contains("os")
        || item.contains("用户要求")
        || item.contains("用户上传")
        || item.contains("根据要求")
        || item.contains("让我")
        || item.contains("我需要")
        || item.contains("首先")
        || item.contains("情绪")
        || item.contains("内心")
        || item.contains("比如")
        || item.contains("要幽默")
        || item.trim_end_matches('：').ends_with("分析")
        || item.trim_end_matches(':').ends_with("analysis")
    {
        return false;
    }

    true
}

fn extract_json_object(content: &str) -> Option<&str> {
    let trimmed = content
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    if serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        return Some(trimmed);
    }

    let mut start = None;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (index, ch) in trimmed.char_indices() {
        if start.is_none() {
            if ch == '{' {
                start = Some(index);
                depth = 1;
            }
            continue;
        }

        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }

        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end = index + ch.len_utf8();
                    let candidate = &trimmed[start?..end];
                    if serde_json::from_str::<serde_json::Value>(candidate).is_ok() {
                        return Some(candidate);
                    }
                    start = None;
                }
            }
            _ => {}
        }
    }

    None
}

fn extract_file_parts(
    body: &[u8],
    boundary: &str,
    language: ResponseLanguage,
) -> std::result::Result<Vec<UploadFile>, ApiError> {
    let delimiter = format!("--{boundary}");
    let marker = delimiter.as_bytes();
    let next_marker = format!("\r\n--{boundary}");
    let next_marker = next_marker.as_bytes();
    let mut files = Vec::new();
    let mut cursor = find_bytes(body, marker)
        .ok_or_else(|| ApiError::bad_request(language.upload_parse_failed()))?;

    loop {
        cursor += marker.len();
        if body.get(cursor..cursor + 2) == Some(b"--") {
            break;
        }
        if body.get(cursor..cursor + 2) == Some(b"\r\n") {
            cursor += 2;
        }

        let header_end = match find_bytes(&body[cursor..], b"\r\n\r\n") {
            Some(offset) => cursor + offset,
            None => break,
        };
        let headers = String::from_utf8_lossy(&body[cursor..header_end]).to_string();
        let data_start = header_end + 4;
        let next = find_bytes(&body[data_start..], next_marker)
            .ok_or_else(|| ApiError::bad_request(language.upload_parse_failed()))?;
        let data_end = data_start + next;

        if let Some(disposition) = header_value_from_part(&headers, "content-disposition") {
            let field_name = disposition_attr(&disposition, "name").unwrap_or_default();
            if disposition_attr(&disposition, "filename").is_some() {
                files.push(UploadFile {
                    field_name,
                    content_type: header_value_from_part(&headers, "content-type")
                        .unwrap_or_else(|| "application/octet-stream".to_owned()),
                    bytes: body[data_start..data_end].to_vec(),
                });
            }
        }

        cursor = data_end + 2;
        if body.get(cursor + marker.len()..cursor + marker.len() + 2) == Some(b"--") {
            break;
        }
    }

    Ok(files)
}

fn multipart_boundary(content_type: &str) -> Option<String> {
    content_type.split(';').find_map(|part| {
        let trimmed = part.trim();
        trimmed
            .strip_prefix("boundary=")
            .map(|value| value.trim_matches('"').to_owned())
    })
}

fn header_value_from_part(headers: &str, name: &str) -> Option<String> {
    headers.lines().find_map(|line| {
        let (header_name, value) = line.split_once(':')?;
        if header_name.eq_ignore_ascii_case(name) {
            Some(value.trim().to_owned())
        } else {
            None
        }
    })
}

fn disposition_attr(disposition: &str, name: &str) -> Option<String> {
    disposition.split(';').find_map(|part| {
        let (key, value) = part.trim().split_once('=')?;
        if key.eq_ignore_ascii_case(name) {
            Some(value.trim().trim_matches('"').to_owned())
        } else {
            None
        }
    })
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn header_value(headers: &wstd::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn http_client() -> Client {
    let mut client = Client::new();
    client.set_connect_timeout(Duration::from_secs(8));
    client.set_first_byte_timeout(Duration::from_secs(45));
    client.set_between_bytes_timeout(Duration::from_secs(20));
    client
}

fn json_response<T: Serialize>(status: StatusCode, value: &T) -> Response<Body> {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_owned());
    typed_response(status, "application/json; charset=utf-8", body)
}

fn typed_response(
    status: StatusCode,
    content_type: &str,
    body: impl Into<String>,
) -> Response<Body> {
    Response::builder()
        .status(status)
        .header("content-type", content_type)
        .body(Body::from(body.into()))
        .expect("response should build")
}

#[derive(Debug)]
struct UploadFile {
    field_name: String,
    content_type: String,
    bytes: Vec<u8>,
}

impl UploadFile {
    fn is_image(&self) -> bool {
        matches!(
            self.content_type.to_ascii_lowercase().as_str(),
            "image/jpeg" | "image/jpg" | "image/png" | "image/webp"
        )
    }

    fn is_video(&self) -> bool {
        matches!(
            self.content_type.to_ascii_lowercase().as_str(),
            "video/mp4" | "video/webm" | "video/quicktime"
        )
    }
}

struct ModelInput<'a> {
    content_type: &'a str,
    bytes: &'a [u8],
    source_kind: SourceKind,
}

#[derive(Clone, Copy)]
enum SourceKind {
    Image,
    VideoFrame,
}

#[derive(Debug)]
struct VisionConfig {
    base_url: String,
    api_key: String,
    model: String,
}

impl VisionConfig {
    fn from_env() -> std::result::Result<Self, ApiError> {
        let api_key = env::var("VISION_API_KEY")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| ApiError::model_error("分析服务还没有配置，请稍后再试。"))?;
        Ok(Self {
            base_url: env::var("VISION_API_BASE_URL")
                .unwrap_or_else(|_| DEFAULT_BASE_URL.to_owned()),
            api_key,
            model: env::var("VISION_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_owned()),
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnalyzeResponse {
    #[serde(default = "default_unknown")]
    pet_type: String,
    #[serde(default = "default_emotion")]
    emotion_label: String,
    #[serde(default)]
    emotion_labels: Vec<String>,
    #[serde(default = "default_inner_voice")]
    inner_voice: String,
    #[serde(default)]
    observations: Vec<String>,
    #[serde(default)]
    confidence: f32,
    #[serde(default)]
    disclaimer: String,
}

impl AnalyzeResponse {
    fn normalize(&mut self, language: ResponseLanguage) {
        self.pet_type = match self.pet_type.to_ascii_lowercase().as_str() {
            "cat" | "猫" => "cat".to_owned(),
            "dog" | "狗" => "dog".to_owned(),
            _ => "unknown".to_owned(),
        };
        self.emotion_label = self.emotion_label.trim().to_owned();
        if self.emotion_label.is_empty() {
            self.emotion_label = language.default_emotion().to_owned();
        }
        self.emotion_labels = self
            .emotion_labels
            .iter()
            .map(|item| item.trim().to_owned())
            .filter(|item| !item.is_empty())
            .take(3)
            .collect();
        if self.emotion_labels.is_empty() {
            self.emotion_labels.push(self.emotion_label.clone());
        }
        self.inner_voice = self.inner_voice.trim().to_owned();
        if self.inner_voice.is_empty() {
            self.inner_voice = language.default_inner_voice().to_owned();
        }
        self.observations = self
            .observations
            .iter()
            .map(|item| item.trim().to_owned())
            .filter(|item| valid_observation(item))
            .take(4)
            .collect();
        if self.observations.is_empty() {
            self.observations
                .push(language.default_observation().to_owned());
        }
        self.correct_pet_type_from_text();
        self.confidence = self.confidence.clamp(0.0, 1.0);
    }

    fn with_disclaimer(mut self, language: ResponseLanguage) -> Self {
        self.disclaimer = language.disclaimer().to_owned();
        self
    }

    fn correct_pet_type_from_text(&mut self) {
        let evidence = format!(
            "{} {} {} {}",
            self.emotion_label,
            self.emotion_labels.join(" "),
            self.inner_voice,
            self.observations.join(" ")
        );
        let lower = evidence.to_ascii_lowercase();
        let cat_seen = evidence.contains('猫')
            || lower.contains("cat")
            || lower.contains("kitten")
            || lower.contains("feline");
        let dog_seen = evidence.contains('狗')
            || evidence.contains('犬')
            || lower.contains("dog")
            || lower.contains("puppy")
            || lower.contains("canine");

        if cat_seen && !dog_seen {
            self.pet_type = "cat".to_owned();
        } else if dog_seen && !cat_seen {
            self.pet_type = "dog".to_owned();
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiError {
    error: String,
    message: String,
    #[serde(skip)]
    status: StatusCode,
}

impl ApiError {
    fn bad_request(message: &str) -> Self {
        Self {
            error: message.to_owned(),
            message: message.to_owned(),
            status: StatusCode::BAD_REQUEST,
        }
    }

    fn unprocessable(message: &str) -> Self {
        Self {
            error: message.to_owned(),
            message: message.to_owned(),
            status: StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    fn model_error(message: &str) -> Self {
        Self {
            error: message.to_owned(),
            message: message.to_owned(),
            status: StatusCode::BAD_REQUEST,
        }
    }
}

fn default_unknown() -> String {
    "unknown".to_owned()
}

fn default_emotion() -> String {
    "Hard to read".to_owned()
}

fn default_inner_voice() -> String {
    "My face is complicated. Snacks would clarify things.".to_owned()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResponseLanguage {
    En,
    Zh,
}

impl ResponseLanguage {
    fn from_header(value: Option<String>) -> Self {
        match value.as_deref().unwrap_or("").to_ascii_lowercase().as_str() {
            value if value.starts_with("zh") => Self::Zh,
            _ => Self::En,
        }
    }

    fn media_note(self, source_kind: SourceKind) -> &'static str {
        match (self, source_kind) {
            (Self::Zh, SourceKind::Image) => {
                "用户上传的是图片。请基于可见画面判断猫或狗的肢体语言。"
            }
            (Self::Zh, SourceKind::VideoFrame) => {
                "用户上传的是短视频。本次提供的是从视频中截取的代表画面，请基于这一帧判断，不要声称看完整段视频。"
            }
            (Self::En, SourceKind::Image) => {
                "The user uploaded an image. Judge the visible body language of a cat or dog."
            }
            (Self::En, SourceKind::VideoFrame) => {
                "The user uploaded a short video. This request includes one representative frame from the video; judge only this frame and do not claim to have watched the full video."
            }
        }
    }

    fn model_instruction(self, media_note: &str) -> String {
        match self {
            Self::Zh => format!(
                "{media_note}\n你是一个宠物情绪娱乐翻译助手，只分析猫或狗，不做医疗、训练、健康或安全诊断。\n必须只返回一个 JSON 对象，不要 Markdown，不要解释文字。字段要求：petType 为 cat/dog/unknown；emotionLabel 为 2-6 个中文字；emotionLabels 为 1-3 个中文短标签数组；innerVoice 为一句好玩中文内心 OS，30 字以内；observations 为 2-4 条中文可见线索；confidence 为 0 到 1。若不是猫狗、没有明显宠物、画面模糊过暗或无法判断，petType 返回 unknown，innerVoice 简短说明无法翻译。"
            ),
            Self::En => format!(
                "{media_note}\nYou are a playful pet emotion translator. Only analyze cats or dogs. Do not provide medical, training, health, or safety diagnosis.\nReturn only one JSON object. Do not use Markdown or extra explanation. Required fields: petType must be cat/dog/unknown; emotionLabel must be a 2-4 word English label; emotionLabels must be an array of 1-3 short English labels; innerVoice must be one funny English inner monologue under 18 words; observations must be 2-4 concise English visible clues from the frame; confidence must be 0 to 1. If the image is not a cat or dog, has no obvious pet, is blurry/dark, or cannot be judged, return petType unknown and a short innerVoice explaining that it cannot be translated."
            ),
        }
    }

    fn disclaimer(self) -> &'static str {
        match self {
            Self::Zh => "结果只是娱乐解读，不代表医学、行为训练或安全判断。",
            Self::En => {
                "This is a playful interpretation only, not medical, training, or safety advice."
            }
        }
    }

    fn upload_missing(self) -> &'static str {
        match self {
            Self::Zh => "缺少上传内容，请重新选择文件。",
            Self::En => "No upload was found. Please choose a file again.",
        }
    }

    fn upload_format(self) -> &'static str {
        match self {
            Self::Zh => "上传格式不正确，请上传图片或短视频。",
            Self::En => "The upload format is not supported. Please upload a photo or short video.",
        }
    }

    fn upload_read_failed(self) -> &'static str {
        match self {
            Self::Zh => "读取上传文件失败，请重新上传。",
            Self::En => "The uploaded file could not be read. Please upload it again.",
        }
    }

    fn upload_too_large_generic(self) -> &'static str {
        match self {
            Self::Zh => "文件有点大，请上传更轻的图片或短视频。",
            Self::En => "This file is a bit large. Please upload a lighter photo or short video.",
        }
    }

    fn upload_parse_failed(self) -> &'static str {
        match self {
            Self::Zh => "上传内容无法解析，请重新选择文件。",
            Self::En => "The upload could not be parsed. Please choose the file again.",
        }
    }

    fn upload_file_missing(self) -> &'static str {
        match self {
            Self::Zh => "没有找到可分析的文件，请重新上传。",
            Self::En => "No analyzable file was found. Please upload again.",
        }
    }

    fn upload_empty(self) -> &'static str {
        match self {
            Self::Zh => "文件是空的，请重新上传。",
            Self::En => "The file is empty. Please upload again.",
        }
    }

    fn upload_too_large(self) -> &'static str {
        match self {
            Self::Zh => "文件有点大，请上传 18MB 以内的图片或短视频。",
            Self::En => {
                "This file is a bit large. Please upload a photo or short video under 18MB."
            }
        }
    }

    fn upload_unsupported(self) -> &'static str {
        match self {
            Self::Zh => "这个文件暂时不支持，请上传图片或短视频。",
            Self::En => "This file is not supported yet. Please upload a photo or short video.",
        }
    }

    fn video_frame_required(self) -> &'static str {
        match self {
            Self::Zh => "短视频需要先截取清晰画面才能翻译，请换成照片或重试视频上传。",
            Self::En => {
                "A clear frame is required for short videos. Try a photo or upload the video again."
            }
        }
    }

    fn video_frame_failed(self) -> &'static str {
        match self {
            Self::Zh => "短视频画面截取失败，请换成照片再试。",
            Self::En => "The video frame could not be extracted. Please try a photo instead.",
        }
    }

    fn model_failed(self) -> &'static str {
        match self {
            Self::Zh => "这次翻译失败了，请换一张更清晰的猫狗照片或稍后再试。",
            Self::En => {
                "This translation failed. Try a clearer cat or dog photo, or try again later."
            }
        }
    }

    fn request_build_failed(self) -> &'static str {
        match self {
            Self::Zh => "分析请求准备失败，请稍后再试。",
            Self::En => "The analysis request could not be prepared. Please try again later.",
        }
    }

    fn service_unavailable(self) -> &'static str {
        match self {
            Self::Zh => "分析服务暂时不可用，请稍后再试。",
            Self::En => "The analysis service is temporarily unavailable. Please try again later.",
        }
    }

    fn model_temporary_failed(self) -> &'static str {
        match self {
            Self::Zh => "暂时没法完成分析，请稍后再试。",
            Self::En => "The analysis could not be completed right now. Please try again later.",
        }
    }

    fn result_read_failed(self) -> &'static str {
        match self {
            Self::Zh => "分析结果读取失败，请再试一次。",
            Self::En => "The analysis result could not be read. Please try again.",
        }
    }

    fn result_format_failed(self) -> &'static str {
        match self {
            Self::Zh => "分析结果格式异常，请再试一次。",
            Self::En => "The analysis result had an unexpected format. Please try again.",
        }
    }

    fn no_valid_result(self) -> &'static str {
        match self {
            Self::Zh => "没有得到有效分析结果，请再试一次。",
            Self::En => "No valid analysis result was returned. Please try again.",
        }
    }

    fn no_clear_pet(self) -> &'static str {
        match self {
            Self::Zh => "没有识别到清晰的猫或狗，请换一张主体更清楚的照片或短视频。",
            Self::En => {
                "No clear cat or dog was identified. Please try a photo or short video with a clearer subject."
            }
        }
    }

    fn default_emotion(self) -> &'static str {
        match self {
            Self::Zh => "有点难猜",
            Self::En => "Hard to read",
        }
    }

    fn default_inner_voice(self) -> &'static str {
        match self {
            Self::Zh => "我现在的表情很复杂，先给我一点小零食。",
            Self::En => "My face is complicated. Snacks would clarify things.",
        }
    }

    fn default_observation(self) -> &'static str {
        match self {
            Self::Zh => "画面线索有限",
            Self::En => "The visible clues are limited.",
        }
    }

    fn cat_fallback_observations(self) -> Vec<String> {
        match self {
            Self::Zh => vec![
                "画面中可以看到猫的主体和面部朝向".to_owned(),
                "姿态较稳定，注意力集中在镜头附近".to_owned(),
            ],
            Self::En => vec![
                "The cat's body and face direction are visible.".to_owned(),
                "The posture looks steady and attentive.".to_owned(),
            ],
        }
    }

    fn dog_fallback_observations(self) -> Vec<String> {
        match self {
            Self::Zh => vec![
                "画面中可以看到狗狗主体和稳定坐姿".to_owned(),
                "嘴部和身体姿态显示注意力在线".to_owned(),
            ],
            Self::En => vec![
                "The dog's body and stable posture are visible.".to_owned(),
                "The mouth and body position suggest attention.".to_owned(),
            ],
        }
    }

    fn fallback_inner_voice(self, pet_type: &str) -> &'static str {
        match (self, pet_type) {
            (Self::Zh, "cat") => "我表面很淡定，其实已经把你的下一步看穿了。",
            (Self::Zh, _) => "我已经准备好配合了，奖励什么时候到位？",
            (Self::En, "cat") => "I look calm, but I already know your next move.",
            (Self::En, _) => "I am ready to cooperate. When do the treats arrive?",
        }
    }

    fn label_excited(self) -> &'static str {
        match self {
            Self::Zh => "有点兴奋",
            Self::En => "A little excited",
        }
    }

    fn label_nervous(self) -> &'static str {
        match self {
            Self::Zh => "有点紧张",
            Self::En => "A little nervous",
        }
    }

    fn label_relaxed(self) -> &'static str {
        match self {
            Self::Zh => "比较放松",
            Self::En => "Mostly relaxed",
        }
    }

    fn label_curious(self) -> &'static str {
        match self {
            Self::Zh => "有点好奇",
            Self::En => "A little curious",
        }
    }

    fn label_attentive(self) -> &'static str {
        match self {
            Self::Zh => "注意力在线",
            Self::En => "Paying attention",
        }
    }
}
