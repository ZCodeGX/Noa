# Ejemplos de bibliotecas estándar y FFI

- **Fecha:** 2026-12-28
- **Tipo:** revisión
- **Área:** ejemplos de usuario, biblioteca estándar y LLVM
- **Relacionado:** [bitácora de la declaración duplicada de `strcmp`](../log/2026-12-28-bug-declaracion-strcmp.md)

## Resumen

Se añadió `examples/` con un programa por cada módulo de biblioteca estándar
documentado, más ejemplos de funciones raíz y dos direcciones de FFI: Noa
llamando a C y una biblioteca Noa exportando ABI C. Al validar el ejemplo de
conversiones se encontró y corrigió una declaración duplicada de `strcmp` en
el backend.

## Hallazgos

- `examples/lib/README.md` cataloga 17 programas y relaciona cada módulo con
  su ejemplo.
- `examples/ffi/README.md` explica la compilación de ambos ejemplos FFI.
- `src/llvm/ir_generator.rs:14` comprueba si la declaración externa coincide
  con el `strcmp` del preludio; ambos caminos de generación evitan emitirla
  dos veces.
- `tests/manifest.rs:162` comprueba que `Lib::Bool` se enlace y ejecute sin
  redefinir `strcmp`.
- `README.md` enlaza el nuevo índice de ejemplos. `map.txt` registra los
  archivos y actualiza las líneas del backend.

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 pruebas correctas.
- `cargo test --test manifest` — 4 pruebas correctas.
- `python3 tests/security_memory.py` — 0 fallos.
- Los 17 archivos `examples/lib/*/main.noa` compilan individualmente.
- FFI C: compila y ejecuta, imprime `suma C=42`.
- FFI de biblioteca Noa: compila y ejecuta, imprime `suma Noa exportada=42`.
- `rustfmt --check --edition 2021 src/llvm/ir_generator.rs tests/manifest.rs`
  y `git diff --check` — correctos.
- `cargo test` completo continúa bloqueado al compilar
  `tests/language.rs`, porque faltan `noa/src/lexer.noa`,
  `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.

## Recomendaciones

Los ejemplos con consola, red o interfaz gráfica indican esos requisitos en
los índices. Las bibliotecas de implementación siguen en `lib/`; no se
duplican bajo `examples/`.
