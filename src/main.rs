use std::env;
use std::path::Path;
use std::process;

mod config;
mod fs_writer;
mod llm;

struct CliArgs {
    prompt: String,
    out: Option<String>,
    create_backup: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = env::args().skip(1);
    let mut out: Option<String> = None;
    let mut create_backup = true;
    let mut prompt_parts: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-backup" => create_backup = false,
            "--out" => {
                let path = args
                    .next()
                    .ok_or_else(|| "Falta la ruta después de --out.".to_string())?;
                out = Some(path);
            }
            _ => prompt_parts.push(arg),
        }
    }

    let prompt = prompt_parts.join(" ").trim().to_string();
    if prompt.is_empty() {
        return Err(
            "Uso: nexus [--out ruta/archivo.md] [--no-backup] \"tu prompt\"".to_string(),
        );
    }

    Ok(CliArgs {
        prompt,
        out,
        create_backup,
    })
}

fn main() {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    };

    let cfg = config::Config::load().unwrap_or_else(|e| {
        eprintln!("Error de configuración: {e}");
        process::exit(1);
    });

    let client = llm::LlmClient::new(cfg).unwrap_or_else(|e| {
        eprintln!("Error inicializando el cliente LLM: {e}");
        process::exit(1);
    });

    let system_prompt =
        "Eres Nexus, un asistente creativo y técnico para el desarrollo del videojuego Ataraxia Soul.";

    let response = client.complete(system_prompt, &cli.prompt).unwrap_or_else(|e| {
        eprintln!("Error al consultar el LLM: {e}");
        process::exit(1);
    });

    println!("{response}");

    if let Some(out_path) = cli.out {
        let base_dir = Path::new(".");
        match fs_writer::write_project_file(
            base_dir,
            &out_path,
            &response,
            true,
            cli.create_backup,
        ) {
            Ok(report) => {
                println!(
                    "Guardado en {} ({} bytes)",
                    report.path.display(),
                    report.bytes_written
                );
                if let Some(bak) = report.backup_path {
                    println!("Respaldo creado en {}", bak.display());
                } else if !cli.create_backup {
                    println!("Respaldo omitido (--no-backup).");
                }
            }
            Err(err) => {
                eprintln!("No se pudo escribir el archivo: {err}");
                process::exit(1);
            }
        }
    }
}

