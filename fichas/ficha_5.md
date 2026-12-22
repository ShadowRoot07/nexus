# Ficha 5: HTTP 404/403/401, Firmas en Rust y Secretos en `.env` (Nexus)

## 1. Diagnóstico rápido de respuestas HTTP en APIs
- **404 Not Found (`model_not_found`):** El endpoint responde, pero el ID del modelo no existe o no está habilitado. En Nexus el fallback en `src/config.rs` seguía apuntando a `llama-3.3-70b-versatile` en lugar de `openai/gpt-oss-120b`.
- **403 Forbidden (`Access denied`):** Puede venir de red/VPN/WAF o de cabeceras/autenticación. Validar primero con `curl` a `/models` ayuda a separar si el bloqueo es del nodo o de la petición.
- **401 Unauthorized (`Invalid API Key`):** La clave no coincide con el proveedor (por ejemplo, confundir **Groq** `api.groq.com` / `gsk_` con **Grok/xAI** `api.x.ai` / `xai-`), está revocada o llegó vacía al shell.

## 2. Ajustes de código en Rust (`src/main.rs` y `src/config.rs`)
- **Alinear constructores y métodos:** `Config::load()` en lugar de un `from_env()` inexistente, y `LlmClient::new(cfg)` + `client.complete(system_prompt, user_prompt)` en lugar de una función libre `llm::complete`.
- **Conectar `--out` con `fs_writer`:** Parsear argumentos en `src/main.rs`, imprimir la respuesta y llamar a `fs_writer::write_project_file` manteniendo `*.bak` para respaldos al sobrescribir.
- **Quitar fallbacks obsoletos:** Actualizar el valor por defecto del modelo en `src/config.rs` a `openai/gpt-oss-120b` para no depender solo de que `.env` esté exportado.

## 3. Manejo seguro de variables de entorno en Zsh
- **Cargar `.env` en la sesión:** `set -a && source .env && set +a` (y limpiar `^M` con `sed -i 's/\r$//' .env` si hay CRLF).
- **Leer secretos sin historial ni echo:** En **Zsh**, usar `read -rs "VAR?Prompt: "` (evitar `read -p`, que falla en Zsh con `no coprocess`).
- **Inspección sin fugas:** Verificar longitud y prefijo/sufijo (`${#VAR}`, `${VAR:0:4}`, `${VAR: -4}`) o enmascarar en `grep`, nunca imprimir la clave completa.
- **Regla de oro:** `.env` fuera de Git y commit atómico tras verificar con `git status -s`.

