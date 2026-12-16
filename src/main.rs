mod config;
mod fs_writer;
mod llm;

use std::env;
use std::path::Path;

enum Command {
    Init { project_name: String },
    Status,
    Help,
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.get(1).map(|s| s.as_str()) {
        Some("init") => {
            let name = args
                .get(2)
                .ok_or_else(|| "Falta el nombre del proyecto. Uso: nexus init <nombre>".to_string())?;
            Ok(Command::Init {
                project_name: name.clone(),
            })
        }
        Some("status") => Ok(Command::Status),
        Some("help") | Some("--help") | Some("-h") | None => Ok(Command::Help),
        Some(other) => Err(format!("Comando desconocido: '{}'. Usa 'nexus help'.", other)),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match parse_args(&args) {
        Ok(Command::Init { project_name }) => {
            let base = Path::new("generated_projects");
            match fs_writer::init_project_dir(base, &project_name) {
                Ok(created_path) => {
                    println!("[NEXUS] Proyecto creado en: {}", created_path.display());
                }
                Err(err) => {
                    eprintln!("[ERROR] {}", err);
                    std::process::exit(1);
                }
            }
        }
        Ok(Command::Status) => {
            println!("[NEXUS] Núcleo operativo. Módulos listos para ensamblaje.");
        }
        Ok(Command::Help) => {
            println!("Uso: nexus <comando>\n  init <nombre>  Prepara un nuevo proyecto\n  status         Muestra el estado del núcleo");
        }
        Err(err) => {
            eprintln!("[ERROR] {}", err);
            std::process::exit(1);
        }
    }
}
