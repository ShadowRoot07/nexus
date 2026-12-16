FICHA 01 - CLI Y PARSEO DE ARGUMENTOS EN NEXUS
Modulo: src/main.rs
Objetivo: Leer lo que se escribe en la terminal y convertirlo en un comando claro sin fallar si faltan datos.

Conceptos clave de Rust:
- enum Command: agrupa los comandos validos (Init, Status, Help) en un solo tipo.
- Option<T>: representa ausencia o presencia de un valor (Some(x) o None), sin usar null.
- match: obliga a revisar todos los casos posibles antes de compilar.
- Result<T, E> y ?: si hay error en un paso, devuelve Err y corta el flujo limpio.

Patron clave:
match args.get(1).map(|s| s.as_str()) {
    Some("init") => { ... }
    Some("status") => Ok(Command::Status),
    Some("help") | Some("--help") | Some("-h") | None => Ok(Command::Help),
    Some(other) => Err(format!("Comando desconocido: {}", other)),
}

Trampa comun:
Indexar un vector directo con args[1] sin revisar longitud; si el usuario no pasa argumentos, provoca panic! y tumba el programa.

Reto mental:
Si alguien ejecuta "nexus init" sin nombre de proyecto, que devuelve args.get(2) y como lo atrapa ok_or_else?
