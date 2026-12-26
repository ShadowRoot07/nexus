use std::env;
use std::fs;
use std::path::Path;
use std::process;

mod config;
mod fs_writer;
mod llm;

struct CliArgs {
    prompt: String,
    out: Option<String>,
    create_backup: bool,
    context: Option<String>,
    save_context: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = env::args().skip(1);
    let mut out: Option<String> = None;
    let mut create_backup = true;
    let mut context: Option<String> = None;
    let mut save_context = false;
    let mut prompt_parts: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-backup" => create_backup = false,
            "--save-context" => save_context = true,
            "--context" | "--ctx" => {
                let path = args
                    .next()
                    .ok_or_else(|| "Falta la ruta despues de --context.".to_string())?;
                context = Some(path);
            }
            "--out" => {
                let path = args
                    .next()
                    .ok_or_else(|| "Falta la ruta despues de --out.".to_string())?;
                out = Some(path);
            }
            _ => prompt_parts.push(arg),
        }
    }

    let prompt = prompt_parts.join(" ").trim().to_string();
    if prompt.is_empty() {
        return Err(
            "Uso: nexus [--context ruta.md] [--save-context] [--out ruta/archivo.md] [--no-backup] \"tu prompt\""
                .to_string(),
        );
    }

    Ok(CliArgs {
        prompt,
        out,
        create_backup,
        context,
        save_context,
    })
}

fn resolve_context_path(manual: &Option<String>) -> Option<String> {
    if let Some(p) = manual {
        return Some(p.clone());
    }
    for candidate in ["NEXUS_CONTEXT.md", "context.md", "notes/lore.md"] {
        if Path::new(candidate).exists() {
            return Some(candidate.to_string());
        }
    }
    None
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
        eprintln!("Error de configuracion: {e}");
        process::exit(1);
    });

    let client = llm::LlmClient::new(cfg).unwrap_or_else(|e| {
        eprintln!("Error inicializando el cliente LLM: {e}");
        process::exit(1);
    });

    let base_system =
        "Eres Nexus, un asistente creativo y tecnico para el desarrollo de diferentes proyectos de software y videojuegos.";
    let resolved_ctx = resolve_context_path(&cli.context);

    let system_prompt = if let Some(ref ctx_path) = resolved_ctx {
        match fs::read_to_string(ctx_path) {
            Ok(content) => {
                println!("[contexto cargado: {}]", ctx_path);
                format!("{base_system}\n\n## Contexto del proyecto ({ctx_path})\n{content}")
            }
            Err(e) => {
                eprintln!("Aviso: no se pudo leer '{}': {e}", ctx_path);
                base_system.to_string()
            }
        }
    } else {
        base_system.to_string()
    };

    let response = client
        .complete(&system_prompt, &cli.prompt)
        .unwrap_or_else(|e| {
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

    if cli.save_context {
        let target_ctx = resolved_ctx.unwrap_or_else(|| "NEXUS_CONTEXT.md".to_string());
        let summary_sys = "Resume unicamente los hechos tecnicos, decisiones o avances concretos en 3 a 5 vinetas cortas en Markdown. Sin saludos ni relleno.";
        let summary_input = format!(
            "Prompt del usuario:\n{}\n\nRespuesta:\n{}",
            cli.prompt, response
        );

        match client.complete(summary_sys, &summary_input) {
            Ok(summary) => {
                match fs_writer::append_context_entry(Path::new("."), &target_ctx, &summary) {
                    Ok(p) => println!("[contexto actualizado: {}]", p.display()),
                    Err(e) => eprintln!("Error actualizando contexto: {e}"),
                }
            }
            Err(e) => eprintln!("No se pudo generar el resumen de contexto: {e}"),
        }
    }
}
