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
        let api_key = env::var("NEXUS_API_KEY")
            .or_else(|_| env::var("GROQ_API_KEY"))
            .or_else(|_| env::var("OPENAI_API_KEY"))
            .or_else(|_| Self::read_key_from_env_file())
            .map_err(|_| {
                "No se encontró ninguna API key. Define NEXUS_API_KEY, GROQ_API_KEY o OPENAI_API_KEY."
                    .to_string()
            })?;

        let model = env::var("NEXUS_MODEL")
            .unwrap_or_else(|_| "openai/gpt-oss-120b".to_string());

        let api_url = env::var("NEXUS_API_URL")
            .unwrap_or_else(|_| "https://api.groq.com/openai/v1/chat/completions".to_string());

        Ok(Self {
            api_key,
            model,
            api_url,
        })
    }

    /// Intenta leer la clave desde un archivo `.env` en el directorio actual
    fn read_key_from_env_file() -> Result<String, ()> {
        let path = PathBuf::from(".env");
        let content = fs::read_to_string(path).map_err(|_| ())?;

        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim().trim_matches('"').trim_matches('\'');
                if matches!(key, "NEXUS_API_KEY" | "GROQ_API_KEY" | "OPENAI_API_KEY")
                    && !val.is_empty()
                {
                    return Ok(val.to_string());
                }                
            }
        }
        Err(())
    }
}

