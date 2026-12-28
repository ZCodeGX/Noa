# Informe de implementación de `Lib::random`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** biblioteca estándar `Lib::random`
- **Relacionado:** [bitácora](../log/2026-12-27-lib-random.md)

## Resumen

Se añadió `Lib::random` con MT19937 y sembrado entero compatible con CPython.
Las funciones cubiertas son `seed`, `random`, `randint`, `randrange`, `uniform`
y `getrandbits`; se documentaron compatibilidad, límites y errores.

## Hallazgos

- `lib/random/_random.c:21` implementa el sembrado por arreglo de palabras;
  `lib/random/_random.c:150` genera el `float` de 53 bits de Python.
- `lib/random/_random.c:156` y `lib/random/_random.c:163` hacen muestreo por
  rechazo y soportan incluso el rango completo de `i64`.
- `tests/random.rs:49` coteja secuencias sembradas con referencias generadas
  por `random.Random`; también cubre semillas de 64 bits, cero bits y el
  rango entero completo.
- `getrandbits` devuelve `u64` y limita `k` a `0..=64`. Los errores de rango
  inválido se informan por stderr y terminan el proceso, ya que Noa no ofrece
  excepciones de biblioteca.

## Verificación

- `cargo build`: correcto.
- `cargo test --test random`: 4 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto.
- `cargo test`: bloqueado al compilar `tests/language.rs`, porque faltan los
  archivos preexistentes `noa/src/lexer.noa`, `noa/src/parser.noa` y
  `noa/src/lexer_dump.noa`.
- `rustfmt --check tests/random.rs`, `git diff --check` y verificación de
  enlaces relativos de la documentación modificada: correctos.
- `cargo fmt -- --check`: detecta diferencias de formato preexistentes en
  archivos Rust ajenos a este cambio; el nuevo `tests/random.rs` quedó
  formateado y pasó su comprobación individual.

## Recomendaciones

Restaurar los tres fuentes autoalojados faltantes para poder ejecutar la suite
completa. La API puede ampliarse después con otras funciones de Python, como
`choice` o `shuffle`, si se solicitan.
