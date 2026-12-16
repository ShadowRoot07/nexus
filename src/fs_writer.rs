use std::fs;
use std::path::{Component, Path, PathBuf};

/// Valida que `rel_path` sea una ruta relativa limpia y segura dentro de `base_dir`.
pub fn resolve_safe_path(base_dir: &Path, rel_path: &str) -> Result<PathBuf, String> {
    if rel_path.trim().is_empty() {
        return Err("La ruta no puede estar vacía.".to_string());
    }

    let candidate = Path::new(rel_path);

    for component in candidate.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir => {}
            Component::ParentDir => {
                return Err("Ruta rechazada: no se permiten segmentos '..'.".to_string());
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("Ruta rechazada: solo se permiten rutas relativas.".to_string());
            }
        }
    }

    let full_path = base_dir.join(candidate);

    if !full_path.starts_with(base_dir) {
        return Err("Ruta rechazada: la ruta final queda fuera del directorio base.".to_string());
    }

    Ok(full_path)
}

/// Crea el directorio del proyecto de forma segura y devuelve su ruta final.
pub fn init_project_dir(base_dir: &Path, project_name: &str) -> Result<PathBuf, String> {
    let target_dir = resolve_safe_path(base_dir, project_name)?;

    if target_dir.exists() {
        return Err(format!(
            "El destino '{}' ya existe.",
            target_dir.display()
        ));
    }

    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("No se pudo crear la carpeta '{}': {}", target_dir.display(), e))?;

    Ok(target_dir)
}
