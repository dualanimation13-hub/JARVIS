use std::env;

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiProvider {
    Local,
    DeepSeek,
    RouterAi,
}

impl ApiProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::DeepSeek => "deepseek",
            Self::RouterAi => "routerai",
        }
    }

    fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_lowercase().as_str() {
            "local" | "ollama" | "lmstudio" => Ok(Self::Local),
            "deepseek" => Ok(Self::DeepSeek),
            "routerai" | "router_ai" | "router-ai" => Ok(Self::RouterAi),
            other => bail!("Неизвестный API_PROVIDER: '{other}' (ожидается local, deepseek или routerai)"),
        }
    }

    fn default_url(self) -> &'static str {
        match self {
            Self::Local => "http://localhost:11434/v1/chat/completions",
            Self::DeepSeek => "https://api.deepseek.com/chat/completions",
            Self::RouterAi => "https://routerai.ru/api/v1/chat/completions",
        }
    }

    fn default_model(self) -> Option<&'static str> {
        match self {
            Self::Local => None,
            Self::DeepSeek => Some("deepseek-chat"),
            Self::RouterAi => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub provider: ApiProvider,
    pub api_key: Option<String>,
    pub api_url: String,
    pub api_model: Option<String>,
    pub google_speech_key: Option<String>,
    #[allow(dead_code)]
    pub rvc_model_path: Option<String>,
    #[allow(dead_code)]
    pub rvc_index_path: Option<String>,
    #[allow(dead_code)]
    pub fish_audio_api_key: Option<String>,
    #[allow(dead_code)]
    pub fish_audio_voice_id: Option<String>,
    #[allow(dead_code)]
    pub fish_audio_model: String,
    #[allow(dead_code)]
    pub tts_provider: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();

        let provider = match env_opt("API_PROVIDER") {
            Some(raw) => ApiProvider::parse(&raw)?,
            None => detect_provider(),
        };

        let api_key = match provider {
            ApiProvider::DeepSeek => env_opt("DEEPSEEK_API_KEY").or_else(|| env_opt("API_KEY")),
            ApiProvider::RouterAi => env_opt("ROUTERAI_API_KEY").or_else(|| env_opt("API_KEY")),
            ApiProvider::Local => env_opt("API_KEY"),
        };

        if provider != ApiProvider::Local && api_key.is_none() {
            bail!(
                "Для провайдера {} требуется API_KEY (или {}_API_KEY) в .env",
                provider.as_str(),
                provider.as_str().to_uppercase()
            );
        }

        let api_url = env_opt("API_URL")
            .unwrap_or_else(|| provider.default_url().to_string());

        let api_model = env_opt("API_MODEL")
            .or_else(|| provider.default_model().map(str::to_owned));

        let google_speech_key = env_opt("GOOGLE_SPEECH_KEY");
        let rvc_model_path = env_opt("RVC_MODEL_PATH");
        let rvc_index_path = env_opt("RVC_INDEX_PATH");
        let fish_audio_api_key = env_opt("FISH_AUDIO_API_KEY");
        let fish_audio_voice_id = env_opt("FISH_AUDIO_VOICE_ID");
        let fish_audio_model =
            env_opt("FISH_AUDIO_MODEL").unwrap_or_else(|| "s3-pro-free".to_string());
        let tts_provider = env_opt("TTS_PROVIDER")
            .map(|s| s.to_lowercase())
            .unwrap_or_else(|| "auto".to_string());

        Ok(Self {
            provider,
            api_key,
            api_url,
            api_model,
            google_speech_key,
            rvc_model_path,
            rvc_index_path,
            fish_audio_api_key,
            fish_audio_voice_id,
            fish_audio_model,
            tts_provider,
        })
    }
}

fn detect_provider() -> ApiProvider {
    if env_opt("DEEPSEEK_API_KEY").is_some() {
        ApiProvider::DeepSeek
    } else if env_opt("ROUTERAI_API_KEY").is_some() {
        ApiProvider::RouterAi
    } else {
        ApiProvider::Local
    }
}

fn env_opt(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[allow(dead_code)]
fn _require_env(name: &str) -> Result<String> {
    env::var(name).with_context(|| format!("Missing {name} environment variable"))
}
