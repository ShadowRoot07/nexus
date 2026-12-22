mod config;
mod llm;
mod fs_writer;

use config::Config;
use llm::LlmClient;

fn main() {
    let prompt = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .join(" ");

    if prompt.trim().is_empty() {
        eprintln!("Uso: nexus \"tu instrucción\"");
        std::process::exit(1);
    }

    let cfg = match Config::load() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Error de configuración: {err}");
            std::process::exit(1);
        }
    };

    let client = match LlmClient::new(cfg) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let system_prompt = "Eres Nexus, un asistente técnico conciso y directo.";
    match client.complete(system_prompt, &prompt) {
        Ok(respuesta) => println!("{respuesta}"),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

