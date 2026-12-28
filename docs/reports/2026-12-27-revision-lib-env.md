# Revisión de Lib::env

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** lib::env
- **Relacionado:** [bitácora de Lib::env](../log/2026-12-27-lib-env.md)

## Resumen

Se agregó `Lib::env` completamente en Noa, compuesto sobre `Lib::io`,
`Lib::str` y `Lib::dict`. El parser maneja líneas LF/CRLF, comillas
envolventes, valores con `=` adicionales y la política de última asignación
para claves repetidas.

## Hallazgos

- [`load_text:8`](../../lib/env/load_text.noa#L8) recorre el texto en un rango
  acotado y procesa también la última línea sin salto final.
- [`parse_line:10`](../../lib/env/parse_line.noa#L10) ignora comentarios,
  líneas vacías y asignaciones sin clave; los valores conservan los `=`
  posteriores al primero.
- [`get_or:5`](../../lib/env/get_or.noa#L5) devuelve una copia dinámica del
  valor o fallback, para que el llamador pueda liberarla sin invalidar el
  mapa.
- [`load_file:5`](../../lib/env/load_file.noa#L5) delega lectura en
  `Lib::io::read_text`; esa función no distingue archivo vacío de error de
  lectura.
- `Lib::dict` conserva punteros de claves/valores y su `destroy` actual no
  libera esas cadenas. Se mantuvo el requisito de no tocar C; esta limitación
  y sus consecuencias están descritas en
  [la wiki de Lib::env](../wiki/lib/env/formato-y-limites.md).
- Las pruebas E2E están en [`tests/env.rs:48`](../../tests/env.rs#L48) y
  [`tests/env.rs:89`](../../tests/env.rs#L89).

## Verificación

- `cargo build`: correcto.
- `cargo test --test env --test crypto --test url --test http --test net --test random`:
  15 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto, cero fallos.
- Enlaces relativos de la documentación modificada y `git diff --check`:
  correctos.
- `cargo test` completo queda bloqueado por los fuentes autoalojados ausentes
  `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.

## Recomendaciones

No usar `load_file` para inferir por sí solo que un archivo existe o se leyó
correctamente. Si el requisito de no tocar C cambia, la corrección del
ownership de `Lib::dict` permitiría liberar entradas al destruir el mapa y
evitar fugas al sobrescribir claves.
