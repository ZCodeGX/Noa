# Resolución de f-strings en módulos locales

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Área:** resolución de imports de biblioteca estándar
- **Relacionado:** [bitácora del bug](../log/2026-12-28-bug-fstrings-modulos-locales.md)

## Resumen

Los f-strings se bajan a llamadas internas `utils.stringify` y
`core.str_concat`, que el resolvedor interpretaba como funciones cualificadas
que el usuario debía importar. El compilador ahora las traduce a `Str` y
`str::concat` de la biblioteca estándar, importando solo los helpers
necesarios. El proyecto reportado ya compila y ejecuta correctamente.

## Hallazgos

- El parser genera las llamadas internas en `src/parser/parser.rs:1104` y
  `src/parser/parser.rs:1120`.
- `src/commands/common.rs:1572` las reescribe antes de resolver los imports
  estándar e incluye automáticamente `Lib::Str` y `Lib::str::concat`.
- `tests/manifest.rs:121` añade una regresión que compila y ejecuta un
  f-string dentro de un módulo local.
- La referencia del lenguaje aclara que los helpers de f-strings no requieren
  imports explícitos.

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 pruebas correctas.
- `cargo test --test manifest` — 3 pruebas correctas.
- `cargo test --test version` — 1 prueba correcta.
- `python3 tests/security_memory.py` — 0 fallos.
- `rustfmt --check --edition 2021 src/commands/common.rs tests/manifest.rs` — correcto.
- Proyecto reportado: `cd test && ../target/debug/noa build && ../target/debug/noa run` — correcto; imprime el saludo.
- `cargo test` completo no llega a compilar `tests/language.rs`: faltan los
  archivos `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.
  Es el bloqueo preexistente documentado para esa suite.
- `cargo fmt --all -- --check` detecta diferencias de formato en
  `src/nc/ir.rs`, `src/nc/parse.rs`, `src/verifier/math_verifier.rs` y otros
  archivos ya modificados del árbol de trabajo; no señala los archivos de
  código de este arreglo.

## Recomendaciones

No se requiere ninguna acción del usuario para f-strings simples: no debe
añadir imports manuales de `Str` ni de `str::concat`.
