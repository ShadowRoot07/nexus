use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub model: String,
    pub api_url: String,
}

impl Config {
    /// Carga la configuración desde variables de entorno o un archivo local `.env`
    pub fn load() -> Result<Self, String> {
        let env_file = Self::read_env_file();

        let api_key = env::var("NEXUS_API_KEY")
            .or_else(|_| env::var("GROQ_API_KEY"))
            .or_else(|_| env::var("OPENAI_API_KEY"))
            .ok()
            .or_else(|| {
                env_file
                    .get("NEXUS_API_KEY")
                    .or_else(|| env_file.get("GROQ_API_KEY"))
                    .or_else(|| env_file.get("OPENAI_API_KEY"))
                    .cloned()
            })
            .ok_or_else(|| {
                "No se encontró ninguna API key. Define NEXUS_API_KEY, GROQ_API_KEY o OPENAI_API_KEY."
                    .to_string()
            })?;

        let model = env::var("NEXUS_MODEL")
            .ok()
            .or_else(|| env_file.get("NEXUS_MODEL").cloned())
            .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());

        let api_url = env::var("NEXUS_API_URL")
            .ok()
            .or_else(|| env_file.get("NEXUS_API_URL").cloned())
            .unwrap_or_else(|| "https://api.groq.com/openai/v1/chat/completions".to_string());

        Ok(Self {
            api_key,
            model,
            api_url,
        })
    }

    fn read_env_file() -> HashMap<String, String> {
        let mut map = HashMap::new();
        let path = PathBuf::from(".env");
        let Ok(content) = fs::read_to_string(path) else {
            return map;
        };

        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim().trim_matches('"').trim_matches('\'');
                if !key.is_empty() && !val.is_empty() {
                    map.insert(key.to_string(), val.to_string());
                }
            }
        }

        map
    }
}
