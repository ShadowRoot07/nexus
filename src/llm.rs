use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::config::Config;

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    temperature: f32,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

pub struct LlmClient {
    http: Client,
    config: Config,
}

impl LlmClient {
    pub fn new(config: Config) -> Result<Self, String> {
        let http = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| format!("Error creando cliente HTTP: {e}"))?;

        Ok(Self { http, config })
    }

    pub fn complete(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        let payload = ChatRequest {
            model: &self.config.model,
            messages: vec![
                Message {
                    role: "system",
                    content: system_prompt,
                },
                Message {
                    role: "user",
                    content: user_prompt,
                },
            ],
            temperature: 0.2,
        };

        let response = self
            .http
            .post(&self.config.api_url)
            .bearer_auth(&self.config.api_key)
            .json(&payload)
            .send()
            .map_err(|e| format!("Fallo de red al consultar el LLM: {e}"))?;

        let status = response.status();
        let body = response
            .text()
            .map_err(|e| format!("No se pudo leer la respuesta HTTP: {e}"))?;

        if !status.is_success() {
            return Err(format!("Error API ({status}): {body}"));
        }

        let parsed: ChatResponse = serde_json::from_str(&body)
            .map_err(|e| format!("Error parseando JSON del LLM: {e} | Body: {body}"))?;

        parsed
            .choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .ok_or_else(|| "La respuesta del LLM no incluyó choices".to_string())
    }
}

