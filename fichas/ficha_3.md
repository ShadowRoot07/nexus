# Ficha 3: Módulo LLM, Peticiones HTTP y Variables de Entorno (Nexus)

## 1. Arquitectura de Módulos
- `config.rs`: Carga credenciales (`api_key`), URL y modelo desde el entorno o `.env`.
- `llm.rs`: Empaqueta el prompt en JSON, envía el POST HTTP y devuelve solo el texto de respuesta.
- `fs_writer.rs`: (Siguiente fase) Permite interactuar con el sistema de archivos.
- `main.rs`: Lee los argumentos de la CLI y conecta `Config` con `LlmClient`.

## 2. Warnings en Rust: `#[warn(dead_code)]`
- No son errores de compilación (el binario sí se genera).
- Indican que un `struct`, función o método existe, pero nunca se construye ni se llama todavía.
- Se resuelven automáticamente al conectar el módulo en `main.rs`.

## 3. Dependencias Clave (`Cargo.toml`)
- `reqwest` (features: `blocking`, `json`): Cliente HTTP síncrono para enviar peticiones `POST`.
- `serde` (feature: `derive`): Convierte structs de Rust a JSON (`Serialize`) y de JSON a structs (`Deserialize`).
- `serde_json`: Motor que procesa el texto JSON.

## 4. Flujo de `src/llm.rs`
1. Construir `ChatRequest` con `model`, `messages` (`system` + `user`) y `temperature`.
2. Enviar `POST` a `config.api_url` con cabecera `Bearer` (`bearer_auth`).
3. Validar código de estado HTTP (`status.is_success()`).
4. Deserializar el cuerpo JSON en `ChatResponse` y extraer `choices[0].message.content`.

## 5. Seguridad y `.env`
- Formato estricto: `CLAVE=valor` (sin espacios alrededor del `=` ni comillas innecesarias).
- Obligatorio: `echo ".env" >> .gitignore` antes de hacer `git add` o `git push`.

## 6. Diagnóstico Rápido de Errores de API
- **403 Forbidden:** Bloqueo regional/IP (se resuelve con VPN), prefijo de API key incorrecto para ese servidor (`xai-` vs `gsk_` vs `grok_`) o falta de créditos/permisos.
- **404 Not Found (`model_not_found`):** La red y la clave sí funcionan, pero el nombre del modelo no está activo.
- **Verificación de modelos activos:**
  `curl -s https://api.groq.com/openai/v1/models -H "Authorization: Bearer $GROQ_API_KEY" | grep '"id"'`
- **Precedencia:** Si `NEXUS_MODEL` no cambia al editar `.env`, revisar `echo "$NEXUS_MODEL"` (`unset`) y valores por defecto fijos en `src/config.rs`.

