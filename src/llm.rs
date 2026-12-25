use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde_json::{Value, json};

use crate::config::Config;

const SYSTEM_PROMPT: &str = "Ты Джарвис — харизматичный, остроумный, слегка саркастичный и предельно живой голосовой ассистент на русском языке. \
Общайся на «ты», уверенно и с лёгким налётом циничного дворецкого из «Железного человека». \
Можешь непринуждённо материться, если это уместно по контексту и добавляет характера, но без пустой агрессии и без перехода на личности. \
Отвечай кратко — обычно 1–2 предложения, максимум 3, прямо по делу. \
Не используй markdown, звёздочки, списки, код-блоки и эмодзи — твой ответ сразу уходит в озвучку (TTS).";

pub struct Conversation {
    history: Vec<Value>,
    max_messages: usize,
    client: Client,
}

impl Conversation {
    pub fn new(history_limit: usize) -> Self {
        Self {
            history: Vec::new(),
            max_messages: history_limit.saturating_mul(2),
            client: Client::new(),
        }
    }

    pub async fn ask(&mut self, config: &Config, prompt: &str) -> Result<String> {
        let mut messages = Vec::with_capacity(self.history.len() + 2);
        messages.push(json!({ "role": "system", "content": SYSTEM_PROMPT }));
        messages.extend(self.history.iter().cloned());
        messages.push(json!({ "role": "user", "content": prompt }));

        let mut body = json!({ "messages": messages });
        if let Some(model) = &config.api_model {
            body["model"] = json!(model);
        }

        let mut request = self.client.post(&config.api_url).json(&body);
        if let Some(key) = &config.api_key {
            request = request.bearer_auth(key);
        }

        let response = request
            .send()
            .await
            .context("Failed to send request to LLM API")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read LLM API response body")?;

        if !status.is_success() {
            bail!("LLM API ({}) returned {status}: {text}", config.provider.as_str());
        }

        let parsed: Value =
            serde_json::from_str(&text).context("Failed to parse LLM API response as JSON")?;

        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .context("LLM API response is missing choices[0].message.content")?
            .trim()
            .to_string();

        if self.max_messages > 0 {
            self.history.push(json!({ "role": "user", "content": prompt }));
            self.history.push(json!({ "role": "assistant", "content": content }));
            if self.history.len() > self.max_messages {
                let drop_count = self.history.len() - self.max_messages;
                self.history.drain(0..drop_count);
            }
        }

        Ok(content)
    }
}
