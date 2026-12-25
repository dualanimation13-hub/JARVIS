use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde_json::{Value, json};

use crate::config::Config;

const SYSTEM_PROMPT: &str =
    "Ты Джарвис, краткий и полезный голосовой ассистент. Отвечай по делу на русском языке.";

pub async fn ask(config: &Config, prompt: &str) -> Result<String> {
    let client = Client::new();

    let mut body = json!({
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT },
            { "role": "user", "content": prompt }
        ]
    });

    if let Some(model) = &config.api_model {
        body["model"] = json!(model);
    }

    let response = client
        .post(&config.api_url)
        .bearer_auth(&config.api_key)
        .json(&body)
        .send()
        .await
        .context("Failed to send request to LLM API")?;

    let status = response.status();
    let text = response
        .text()
        .await
        .context("Failed to read LLM API response body")?;

    if !status.is_success() {
        bail!("LLM API returned {status}: {text}");
    }

    let parsed: Value =
        serde_json::from_str(&text).context("Failed to parse LLM API response as JSON")?;

    let content = parsed["choices"][0]["message"]["content"]
        .as_str()
        .context("LLM API response is missing choices[0].message.content")?;

    Ok(content.trim().to_string())
}
