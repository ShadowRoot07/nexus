use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

#[derive(Debug)]
pub struct WriteReport {
    pub path: PathBuf,
    pub backup_path: Option<PathBuf>,
    pub bytes_written: usize,
}

pub fn write_project_file(
    base_dir: &Path,
    relative_path: &str,
    content: &str,
    overwrite: bool,
    create_backup: bool,
) -> Result<WriteReport, String> {
    let base_canonical = fs::canonicalize(base_dir)
        .map_err(|e| format!("No se pudo resolver el directorio base: {e}"))?;

    let rel = Path::new(relative_path);
    if rel.is_absolute() {
        return Err("No se permiten rutas absolutas en write_project_file.".to_string());
    }

    for comp in rel.components() {
        if matches!(comp, Component::ParentDir) {
            return Err("Ruta invalida: no se permite salir del proyecto con '..'.".to_string());
        }
    }

    let target_path = base_canonical.join(rel);

    if target_path.exists() && !overwrite {
        return Err(format!(
            "El archivo '{}' ya existe y overwrite=false.",
            target_path.display()
        ));
    }

    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Error creando carpetas para '{}': {e}", parent.display()))?;
    }

    let mut backup_path = None;
    if target_path.exists() && create_backup {
        let mut bak = target_path.as_os_str().to_os_string();
        bak.push(".bak");
        let bak_path = PathBuf::from(bak);

        fs::copy(&target_path, &bak_path)
            .map_err(|e| format!("Error creando respaldo '{}': {e}", bak_path.display()))?;

        backup_path = Some(bak_path);
    }

    fs::write(&target_path, content.as_bytes())
        .map_err(|e| format!("Error escribiendo '{}': {e}", target_path.display()))?;

    Ok(WriteReport {
        path: target_path,
        backup_path,
        bytes_written: content.len(),
    })
}

pub fn append_context_entry(
    base_dir: &Path,
    relative_path: &str,
    entry: &str,
) -> Result<PathBuf, String> {
    let base_canonical = fs::canonicalize(base_dir)
        .map_err(|e| format!("No se pudo resolver el directorio base: {e}"))?;

    let rel = Path::new(relative_path);
    if rel.is_absolute() || rel.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Ruta de contexto invalida.".to_string());
    }

    let target_path = base_canonical.join(rel);
    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Error creando carpetas para '{}': {e}", parent.display()))?;
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&target_path)
        .map_err(|e| format!("Error abriendo '{}': {e}", target_path.display()))?;

    writeln!(file, "\n---\n{entry}\n")
        .map_err(|e| format!("Error escribiendo en '{}': {e}", target_path.display()))?;

    Ok(target_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;

    #[test]
    fn rejects_parent_dir_escape() {
        let base = temp_dir().join("nexus_fs_escape_test");
        let _ = fs::create_dir_all(&base);

        let err = write_project_file(&base, "../escape.txt", "x", true, false).unwrap_err();
        assert!(err.contains(".."));
    }

    #[test]
    fn creates_bak_when_overwriting() {
        let base = temp_dir().join("nexus_fs_bak_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let first = write_project_file(&base, "docs/lore.md", "v1", true, true).unwrap();
        assert!(first.backup_path.is_none());

        let second = write_project_file(&base, "docs/lore.md", "v2-nueva", true, true).unwrap();
        let bak = second.backup_path.expect("deberia existir .bak");
        assert!(bak.exists());
        assert_eq!(fs::read_to_string(&bak).unwrap(), "v1");
        assert_eq!(fs::read_to_string(&second.path).unwrap(), "v2-nueva");
        assert_eq!(second.bytes_written, 8);

        let _ = fs::remove_dir_all(&base);
    }
}
