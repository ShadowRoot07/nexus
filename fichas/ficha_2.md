FICHA 02 - RUTAS SEGURAS Y ESCRITURA EN DISCO
Modulo: src/fs_writer.rs
Objetivo: Crear carpetas de proyecto dentro de una base permitida y bloquear rutas que intenten salirse.

Conceptos clave de Rust:
- Path y PathBuf: manejan rutas de archivos y carpetas de forma portable entre sistemas.
- Component: permite inspeccionar cada parte de la ruta (Normal, CurDir, ParentDir, RootDir, Prefix).
- starts_with: verifica que la ruta final siga dentro del directorio base.

Patron clave:
for component in candidate.components() {
    match component {
        Component::ParentDir => return Err("No se permite '..'".to_string()),
        Component::RootDir | Component::Prefix(_) => return Err("Solo rutas relativas".to_string()),
        _ => {}
    }
}

Trampa comun:
Confiar en cadenas de texto con "/" o "\" a mano y unir rutas sin revisar ".." o rutas absolutas.

Reto mental:
Que pasa si alguien pasa "../otro_proyecto" como nombre de proyecto? Por que se detiene antes de crear carpetas?
