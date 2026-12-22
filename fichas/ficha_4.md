# Ficha 4: `src/fs_writer.rs`, Respaldos `.bak` y Limpieza de Historial en Git (Nexus)

## 1. ¿Qué hace `src/fs_writer.rs`?
Le da "manos en el disco" a **Nexus** para guardar o actualizar archivos reales dentro de la carpeta del proyecto sin poner en riesgo el sistema:
- **Validación de rutas (seguridad):** Resuelve el directorio base con `canonicalize`, rechaza rutas absolutas y bloquea cualquier componente `..` (`Component::ParentDir`) que intente escapar del proyecto.
- **Control de sobrescritura:** Respeta el flag `overwrite` para no pisar archivos existentes por accidente.
- **Creación automática de carpetas:** Crea directorios intermedios con `fs::create_dir_all` antes de escribir.
- **Respaldo `.bak`:** Si el archivo ya existe y `create_backup` está activo, copia el contenido previo a `<archivo>.bak` antes de sobrescribirlo.
- **Reporte de escritura (`WriteReport`):** Devuelve `path`, `backup_path` (`Option<PathBuf>`) y `bytes_written` para confirmar qué se guardó.
- **Pruebas unitarias (`#[cfg(test)]`):** Verifica rechazo de escape con `..` y creación correcta del `.bak` al sobrescribir.

## 2. Qué es un respaldo `.bak` y por qué ignorarlo
- Es una copia de seguridad del estado anterior de un archivo justo antes de ser sobrescrito.
- Sirve para recuperar fichas o código si una salida del modelo rompe algo.
- Se agrega `*.bak` a `.gitignore` para no ensuciar el repositorio con copias temporales.

## 3. Comandos de Git utilizados y qué hace cada uno
- `grep -qxF '.env' .gitignore || echo '.env' >> .gitignore`  
  Comprueba si `.env` ya está en `.gitignore`; si no existe, lo agrega al final sin duplicarlo.
- `git rm --cached .env`  
  Deja de rastrear `.env` en el índice de Git, pero **conserva** el archivo local en el disco.
- `git remote set-url origin https://github.com/ShadowRoot07/nexus.git`  
  Limpia la URL del remoto para quitar tokens incrustados en la dirección.
- `git add .gitignore && git commit -m "..."`  
  Deja limpio el árbol de trabajo y el índice antes de reescribir el historial.
- `FILTER_SQUELCH_WARNING=1 git filter-branch --force --index-filter "git rm --cached --ignore-unmatch .env" --prune-empty --tag-name-filter cat -- --all`  
  Reescribe el historial de todas las ramas para eliminar `.env` de commits pasados (alternativa cuando no tienes `git-filter-repo`).
- `rm -rf .git/refs/original/`  
  Elimina las referencias de respaldo que crea `filter-branch` tras reescribir el historial.
- `git reflog expire --expire=now --all`  
  Caduca las entradas antiguas del reflog para que dejen de retener commits viejos.
- `git gc --prune=now --aggressive`  
  Compacta el repositorio y purga objetos huérfanos de forma agresiva.
- `git log --all --full-history -- .env`  
  Verifica si `.env` sigue apareciendo en algún commit del historial.
- `git fetch origin`  
  Descarga las referencias actuales del remoto para evitar falsos rechazos por estado desactualizado (`stale info`).
- `git push --force-with-lease origin main`  
  Sube la rama reescrita comprobando primero que nadie más haya movido `origin/main` desde tu última lectura.
- `git push --force origin main`  
  Fuerza la actualización de `origin/main` con tu historial limpio (usar solo tras confirmar que el secreto ya no está y, si estuvo expuesto, rotar la API key).

