use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "jarvis.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub weather_city: String,
    pub weather_url: String,
    pub vad_threshold: f32,
    pub tts_enabled: bool,
    pub require_wake_word: bool,
    pub history_limit: usize,
    pub custom_sites: Vec<CustomSite>,
    pub custom_apps: Vec<CustomApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSite {
    pub names: Vec<String>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomApp {
    pub aliases: Vec<String>,
    pub linux_cmd: String,
    pub windows_cmd: String,
    #[serde(default)]
    pub fallback_url: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            weather_city: "Владивосток".to_string(),
            weather_url: "https://www.gismeteo.ru/weather-vladivostok-4877/".to_string(),
            vad_threshold: 0.015,
            tts_enabled: true,
            require_wake_word: true,
            history_limit: 10,
            custom_sites: Vec::new(),
            custom_apps: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = Path::new(SETTINGS_FILE);
        if !path.is_file() {
            return Self::default();
        }

        match fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|err| {
                eprintln!(
                    "Предупреждение: не удалось разобрать {SETTINGS_FILE} ({err}). Используются значения по умолчанию."
                );
                Self::default()
            }),
            Err(err) => {
                eprintln!(
                    "Предупреждение: не удалось прочитать {SETTINGS_FILE} ({err}). Используются значения по умолчанию."
                );
                Self::default()
            }
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(SETTINGS_FILE, json)?;
        Ok(())
    }
}
