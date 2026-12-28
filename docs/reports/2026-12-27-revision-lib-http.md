# Informe de implementación de `Lib::http`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** biblioteca estándar `Lib::http`
- **Relacionado:** [bitácora](../log/2026-12-27-lib-http.md)

## Resumen

Se añadió parsing básico de solicitudes HTTP/1.x y construcción de respuestas
HTTP/1.1 en `Lib::http`, usando operaciones de cadenas de Noa y un helper C
acotado para crear una respuesta en una sola asignación.

## Hallazgos

- `lib/http/mod.noa:8` valida solicitudes y expone método, ruta sin query,
  primera cabecera coincidente (sin distinguir mayúsculas ASCII) y cuerpo.
- `lib/http/mod.noa:149` ofrece respuestas comunes y `last_error`; el runtime
  `lib/http/_http.c:14` calcula `Content-Length` en bytes y rechaza CR/LF en
  `Content-Type`.
- El cargador de biblioteca estándar `src/commands/common.rs:659` admite
  imports y funciones, no structs; por ello `parse_request` devuelve `bool`
  y los accesores reciben el texto raw en vez de un `Request`.
- `tests/http.rs:48` valida parsing, cabeceras, query string y longitud UTF-8;
  otras pruebas cubren requests inválidos y rechazo de inyección en headers.
- `lib/str/concat.noa`, `index_of.noa`, `substr.noa`, `lower.noa` y `trim.noa`
  marcan sus entradas como `borrow`, ya que solo las leen y no transfieren
  ownership al llamador.

## Verificación

- `cargo build`: correcto.
- `cargo test --test http`: 3 pruebas correctas.
- `cargo test --test net`: 2 pruebas correctas.
- `cargo test --test random`: 4 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto.
- Verificación de enlaces relativos y `git diff --check`: correctas.
- `cargo test`: bloqueado durante la compilación de pruebas existentes,
  porque faltan `noa/src/lexer.noa`, `noa/src/parser.noa` y
  `noa/src/lexer_dump.noa`.

## Recomendaciones

Acumular la solicitud completa antes de analizarla. La implementación no
valida `Content-Length`, no admite `Transfer-Encoding: chunked`, TLS ni
routing. Para devolver un struct `Request`, primero habría que ampliar el
cargador estándar para admitir tipos definidos en módulos de biblioteca.
