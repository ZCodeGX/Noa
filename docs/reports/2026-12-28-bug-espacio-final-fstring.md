# Espacio extra tras un f-string

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Área:** salida de f-strings en el ejemplo local
- **Relacionado:** [bitácora del bug](../log/2026-12-28-bug-espacio-final-fstring.md)

## Resumen

El espacio no lo insertaba el compilador: el f-string del ejemplo tenía un
espacio literal tanto antes como después de `\n`. Se quitó el espacio y la
prueba ahora compara la salida completa para detectar espacios accidentales
en futuras modificaciones.

## Hallazgos

- `test/src/saludo.noa:4` ahora termina el f-string justo después del escape
  `\n`.
- `tests/manifest.rs:121` cubre el f-string en un módulo local; en la línea
  156 compara exactamente `Hola mundo 42\nHola, mundo!\n`, sin espacios de
  sobra.
- `map.txt:247` refleja que la prueba protege también el formato de la salida.

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 pruebas correctas.
- `cargo test --test manifest` — 3 pruebas correctas.
- `python3 tests/security_memory.py` — 0 fallos.
- Proyecto real: `cd test && ../target/debug/noa build && ../target/debug/noa run` — correcto; la salida del programa es `Hola mundo\nHola, mundo!\n`.
- `rustfmt --check --edition 2021 tests/manifest.rs` — correcto.
- `cargo test` completo continúa sin compilar por los fixtures ausentes
  `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa` de
  `tests/language.rs`; es un bloqueo preexistente.

## Recomendaciones

Para controlar el espacio impreso, escribe `\n` sin añadir espacios literales
después del escape.
