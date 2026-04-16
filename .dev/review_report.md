# Findings

## 无阻塞 findings

第三轮复测未发现阻塞上线的缺陷。上一轮阻塞项“真实 `/api/analyze` 不可用、返回 503/text/plain 或入口层改写错误”本轮未复现。

## Medium：真实狗图结果的分析依据偶发出现模型格式残留，影响结果质感

- 严重度：Medium / Non-blocking
- 影响范围：结果页“从这些线索看出来”区域、分享前的结果可信度感知。
- 证据：
  - 直接 `POST /api/analyze` 狗图返回 HTTP 200 JSON，但 `observations` 中曾出现单独引号类脏文本。
  - Playwright 真实狗图流程到达结果页，但页面展示的依据中包含类似标签候选/数组格式的文案，例如“可以是[...]”，不完全是用户可感知的画面线索。
  - 截图：`/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-dog-result.png`
- 风险：不影响核心链路成功，但部分结果看起来像模型中间格式或解析降级残留，削弱 PRD 要求的“分析依据围绕画面线索表达”。
- 建议：服务端对 `observations` 做更严格清洗，过滤只含引号、数组候选、字段解释、标签枚举等非画面线索；必要时对不合格依据用安全的视觉线索兜底。

# 测试执行结果

## 文档与范围

- 已读取并对照：
  - `/home/hy/workplace/opensource/pet/.dev/prd_doc.md`
  - `/home/hy/workplace/opensource/pet/.dev/test_plan.md`
  - `/home/hy/workplace/opensource/pet/.dev/frontend_design_doc.md`
  - `/home/hy/workplace/opensource/pet/.dev/review_report.md`
- 审查范围：只做第三轮独立审查、测试、截图和报告覆盖；未修改业务代码，未部署。

## 构建与静态检查

- `npm run build`：通过。
- `cargo check --target wasm32-wasip2`：通过。
- 明显敏感信息泄露检查：未输出或查找任何 API key 的值。排除 `node_modules`、`target`、`dist` 后做通用密钥形态扫描，仅命中 `.codex` 文档示例和 `ignis.hcl` 的 `secret://vision-api-key` 引用，未发现明显明文凭证。

## 部署后 HTTP/API 探测

- `GET /`：HTTP 200，`text/html; charset=utf-8`，返回中文首页 HTML。
- `GET /api/health`：HTTP 200，`application/json; charset=utf-8`，返回 `{"ok":true,"service":"pet-emotion-api"}`。
- `POST /api/analyze` 空请求：HTTP 400，`application/json; charset=utf-8`，返回稳定 JSON 错误。
- 真实猫图 `POST /api/analyze`：HTTP 200，`application/json; charset=utf-8`，返回 `petType=cat`、内心 OS、情绪标签、分析依据。
- 真实狗图 `POST /api/analyze`：HTTP 200，`application/json; charset=utf-8`，返回 `petType=dog`、内心 OS、情绪标签、分析依据。
- 真实非宠物图 `POST /api/analyze`：HTTP 422，`application/json; charset=utf-8`，返回“没有识别到清晰的猫或狗...”错误合同。

## 部署后 Playwright 截图测试

Playwright 部署站点 E2E 共 15 项，15 项通过。

- 首页桌面：通过，上传入口首屏可见，无登录/注册/个人中心入口，无横向溢出。
- 首页移动端：通过，上传入口和流程说明可见，无横向溢出。
- 不支持文件类型：通过，显示中文可恢复提示，并保留重新选择入口。
- 文件过大：通过，显示中文可恢复提示，并保留重新选择入口。
- 图片预览与重新选择：通过，可从预览回到上传状态。
- 真实猫图主流程：通过，预览、分析中、结果页均可达；结果包含 OS、原始媒体、情绪标签、可信度、依据、免责声明、分享/重新上传。
- 真实狗图主流程：通过，预览、分析中、结果页均可达；存在上方 Medium 质量 finding。
- 真实短视频主流程：通过，视频可预览，前端抽帧后真实 `/api/analyze` 返回狗图结果。
- 真实低质图：通过，模糊偏暗猫图返回 422 并进入不可分析状态。
- 真实非宠物图：通过，返回 422 并进入不可分析状态，未生成猫狗 OS。
- 分享降级：通过，禁用 `navigator.share` 后显示复制弹层，复制后有反馈，不阻断重新上传。
- 网络中断 mock：通过，显示“网络好像断了一下”，提供“重试 / 重新上传”，UI 未暴露内部服务细节。
- 分析失败 mock：通过，显示“这次没翻译出来”，提供恢复入口，UI 未暴露内部服务细节。
- 慢分析与刷新恢复：通过，慢请求期间显示“还在分析”；刷新后回到可重新上传路径。
- 移动端预览/分析/结果 mock：通过，390px 视口下核心内容和按钮可见，无横向溢出。

# 部署站点截图路径

- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-desktop-home.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-mobile-home.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-unsupported-file-error.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-oversized-file-error.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-reselect-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-reselect-upload.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-cat-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-cat-analyzing.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-cat-result.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-dog-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-dog-analyzing.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-dog-result.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-video-dog-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-video-dog-analyzing.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-video-dog-result.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-blurry-dark-cat-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-blurry-dark-cat-analyzing.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-blurry-dark-cat-terminal.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-nonpet-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-real-nonpet-unavailable.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-share-fallback-dialog.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-share-copy-feedback.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-result-reupload-reset.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-network-error.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-analysis-failure.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-slow-analysis-wait.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-refresh-recovery-upload.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-mobile-preview.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-mobile-analyzing.png`
- `/home/hy/workplace/opensource/pet/.dev/review-screenshots/third-mobile-result.png`

# 剩余风险 / 测试缺口

- 原生移动设备 Web Share 调起未验证；本轮在桌面 Chromium 中验证了浏览器不支持分享时的复制降级。
- 浏览器“返回上一页”未单独验证；当前产品是单页状态流，没有独立路由历史，本轮覆盖了刷新恢复和重新上传路径。
- 模型输出具有随机性，本轮验证了真实猫图、狗图、狗短视频、非宠物、低质图，但未覆盖大量不同品种、极端光照、长视频或连续多轮质量分布。
- 狗图依据出现格式残留，建议修复清洗后再做一轮针对模型输出格式的回归抽样。

# 结论

当前结论：可继续交付，无阻塞 findings。

第三轮验证确认：线上首页、移动端、上传/预览、真实猫图分析、真实狗图分析、真实短视频抽帧分析、非宠物不可分析状态、分享降级、网络/分析失败 UI、稳定 JSON 错误合同和敏感信息不泄露均达到上线验收的核心要求。仅保留 1 个非阻塞 Medium 质量 finding：狗图分析依据偶发出现模型格式残留。
