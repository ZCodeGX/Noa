# Revisión de Lib::url

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** lib::url
- **Relacionado:** [bitácora de Lib::url](../log/2026-12-27-lib-url.md)

## Resumen

Se agregó `Lib::url` con extracción de ruta y query, lectura de valores por
clave, unión de segmentos y decodificación URL parcial. Se añadieron pruebas
E2E para claves exactas, parámetros vacíos, escapes comunes y ownership de
las cadenas devueltas.

## Hallazgos

- [`query_get:9`](../../lib/url/query_get.noa#L9) devuelve el primer valor de una
  clave exacta delimitada por `&` y `=`, y devuelve cadena vacía para clave
  vacía o ausente.
- [`decode:4`](../../lib/url/decode.noa#L4) decodifica los escapes documentados;
  no pretende implementar todo el formato `%HH`.
- Las pruebas E2E están en [`tests/url.rs:48`](../../tests/url.rs#L48) y
  [`tests/url.rs:88`](../../tests/url.rs#L88).

## Verificación

- `cargo build`: correcto.
- `cargo test --test url`: 2 pruebas correctas.
- `cargo test --test http`: 3 pruebas correctas.
- `cargo test --test net`: 2 pruebas correctas.
- `cargo test --test random`: 4 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto, cero fallos.
- `cargo test`: no compila por fuentes autoalojados ausentes
  (`noa/src/lexer.noa`, `noa/src/parser.noa`, `noa/src/lexer_dump.noa`).
- `git diff --check`: correcto. La comprobación de enlaces relativos encontró
  un destino `…` en el informe previo de la guía; no se modificó ese archivo
  ajeno al alcance.

## Recomendaciones

La decodificación completa `%HH`, nombres de claves codificados, fragmentos
URL y normalización de rutas quedan fuera de esta API inicial; sus límites se
describen en [la wiki de Lib::url](../wiki/lib/url/rutas-y-consultas.md).
