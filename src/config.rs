use std::env;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub api_url: String,
    pub api_model: Option<String>,
    pub google_speech_key: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();

        let api_key = env::var("API_KEY").context("Missing API_KEY environment variable")?;
        let api_url = env::var("API_URL").context("Missing API_URL environment variable")?;
        let api_model = env::var("API_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let google_speech_key = env::var("GOOGLE_SPEECH_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Ok(Self {
            api_key,
            api_url,
            api_model,
            google_speech_key,
        })
    }
}
