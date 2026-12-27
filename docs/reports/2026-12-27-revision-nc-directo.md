# Revisión: compilación directa de `.nc`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** nc/parse, nc/ir, commands, CLI
- **Relacionado:** `docs/wiki/arquitectura/nc-directo.md`,
  `docs/log/2026-12-27-nc-formato-trampas.md`

## Resumen

Se añadió la capacidad de compilar archivos `.nc` (la IR textual de Noa
Core escrita a mano) sin pasar por el frontend Noa: parser nuevo
`src/nc/parse.rs`, `NCProgram::to_text` hecho lossless, subcomando
`noac nc`, detección por extensión y flag `--ll-only` (también clave
`[build].ll_only` en `noa.toml`). La ruta `.noa` queda intacta.

## Hallazgos

- `src/nc/parse.rs:39` `parse_nc_text` reconstruye `NCProgram` desde
  texto; errores como `noa.nc:<línea>: <msg>` vía `NcParseError`.
- `src/nc/ir.rs:1086` `to_text` ahora es lossless (structs/enums antes de
  funciones, cabecera con `extern ["abi"]`/variadic, tipos en `call`,
  `field`, `enum_payload`, `set_field`, `struct`, `enum`, constantes con
  comillas y escapes, `return` sin cola fija): el roundtrip
  texto→IR→LLVM coincide con la ruta `.noa`
  (test `nc_text_roundtrip_preserves_llvm_output`).
- `src/commands/common.rs:477` `build_from_nc` orquesta la ruta NC;
  `src/commands/common.rs:409` `link_binary` (extraído de `build`) devuelve
  `None` con `--ll-only`.
- `src/commands/mod.rs` dispatch: extensión `.nc` en el atajo de archivo
  y subcomando `nc` (rechaza `.noa`); `run` rechaza `--ll-only`
  (`src/commands/run.rs`).
- `--nc-O*` y `--no-sema/--no-verify/--no-naodo` no aplican a entrada
  `.nc` (etapas solo `.noa`); documentado en la wiki y en `GUIAS.md`.
- Trampas de formato detectadas durante el desarrollo (ver log): orden de
  operandos de `cast`/`enum_tag`, `call` sin destino ⇒ `void`.

## Verificación

- `cargo build` — OK
- `cargo test` — OK (38 lib + 36 e2e; incluye 6 tests de `nc::parse` y
  2 e2E en `tests/language.rs`: binario por extensión con exit 42 y
  `--ll-only` que escribe `.ll` sin binario)
- `python3 tests/security_memory.py` — `Security regression failures: 0`

## Recomendaciones

- Opcional: verificador de `.nc` real (hoy `--no-verify-nc` es
  placeholder; registros inválidos pueden silenciarse en el backend).
- Opcional: autocompletado/sintaxis del `.nc` en `editors/vscode`.
