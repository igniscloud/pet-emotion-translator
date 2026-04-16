project = {
  name = "pet-emotion-translator"
  domain = "pet-emotion-translator.igniscloud.app"
}

listeners = [
  {
    name = "public"
    protocol = "http"
  }
]

exposes = [
  {
    name = "api"
    listener = "public"
    service = "api"
    path = "/api"
  },
  {
    name = "web"
    listener = "public"
    service = "web"
    path = "/"
  }
]

services = [
  {
    name = "api"
    kind = "http"
    path = "services/api"
    http = {
      component = "target/wasm32-wasip2/release/api.wasm"
      base_path = "/"
    }
    env = {
      VISION_API_BASE_URL = "https://api.hpc-ai.com/inference/v1"
      VISION_MODEL = "moonshotai/kimi-k2.5"
    }
    secrets = {
      VISION_API_KEY = "secret://vision-api-key"
    }
    resources = {
      cpu_time_limit_ms = 20000
      memory_limit_bytes = 268435456
    }
  },
  {
    name = "web"
    kind = "frontend"
    path = "services/web"
    frontend = {
      build_command = ["npm", "run", "build"]
      output_dir = "dist"
      spa_fallback = true
    }
  }
]
