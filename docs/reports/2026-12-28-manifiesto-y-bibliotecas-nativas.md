# Manifiesto de proyecto y bibliotecas nativas

- **Fecha:** 2026-12-28
- **Tipo:** revisión
- **Área:** CLI, manifiesto, parser y backend LLVM
- **Relacionado:** [bug de enlace duplicado](../log/2026-12-28-bug-enlace-biblioteca-nativa.md)

## Resumen

Se amplió `noa.toml` con `[package]`, `[[bin]]` y `[lib]`. Los comandos
`noa build` y `noa run` ahora pueden operar sin ruta fuente: build compila
todos los bins, run elige el único o requiere `--bin`. Los targets `[lib]`
generan `.a` y `.so` en Linux; sus definiciones exportadas usan
`pub extern "C" fn` y los bins enlazan automáticamente la biblioteca estática.

## Hallazgos

- `common.rs:401` coordina selección y compilación de targets; las opciones
  se resuelven desde la raíz del manifiesto y cada bin usa un directorio de
  intermedios propio.
- `common.rs:2785` interpreta el subconjunto TOML admitido sin dependencia
  nueva: paquete, binarios, biblioteca, opciones de build y dependencias.
- `parser.rs:175` distingue declaraciones `extern "C"` de definiciones
  exportadas `pub extern "C" fn`.
- `common.rs:663` compila la biblioteca en objeto PIC, crea el archivo `.a`
  con `ar` y la variante `.so` con `clang`. `ir_generator.rs:290` conserva
  internas las funciones no exportadas en modo biblioteca.
- `tests/manifest.rs:45` verifica la llamada FFI, los artefactos y los
  símbolos visibles; `tests/manifest.rs:121` cubre bins `.noa`/`.nc`,
  compilación múltiple, selección y overrides.
- La versión del compilador se sincronizó a `0.11.0` en `Cargo.toml`,
  `Cargo.lock` y `CLAUDE.md`.

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 pruebas correctas.
- `cargo test --test manifest` — 2 pruebas correctas.
- `cargo test --test new` — 3 pruebas correctas.
- `cargo test --test diagnostics` — 4 pruebas correctas.
- `cargo test --test version` — 1 prueba correcta.
- `python3 tests/security_memory.py` — 0 fallos.
- `cargo test` — bloqueado al compilar `tests/language.rs`, que usa
  `include_str!` hacia `noa/src/lexer.noa`, `parser.noa` y `lexer_dump.noa`
  ausentes en el árbol versionado; es el fallo preexistente.

## Recomendaciones

- El target `[lib]` y sus artefactos nativos solo se generan en Linux.
- Los consumidores deben repetir manualmente la firma `extern "C"`; no se
  genera un header ni una interfaz Noa automáticamente.
