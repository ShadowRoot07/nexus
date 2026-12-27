use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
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
    content: Option<String>,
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
        let api_key = self.config.api_key.trim();
        if api_key.is_empty() {
            return Err(
                "API key vacía. Revisa NEXUS_API_KEY, GROQ_API_KEY o OPENAI_API_KEY en el entorno o .env."
                    .to_string(),
            );
        }

        let api_url = self.config.api_url.trim();
        if api_url.is_empty() {
            return Err("NEXUS_API_URL está vacía.".to_string());
        }

        let model = self.config.model.trim();
        if model.is_empty() {
            return Err("NEXUS_MODEL está vacío.".to_string());
        }

        let auth_value = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|e| format!("API key inválida para cabecera Authorization (revisa saltos de línea o caracteres no ASCII): {e}"))?;

        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, auth_value);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(USER_AGENT, HeaderValue::from_static("nexus-cli/0.1"));

        if api_url.contains("openrouter.ai") {
            headers.insert(
                "HTTP-Referer",
                HeaderValue::from_static("https://github.com/ShadowRoot07/nexus"),
            );
            headers.insert("X-Title", HeaderValue::from_static("Nexus CLI"));
        }

        let payload = ChatRequest {
            model,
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
            .post(api_url)
            .headers(headers)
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
            .and_then(|c| c.message.content)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "La respuesta del LLM no incluyó contenido en choices".to_string())
    }
}
