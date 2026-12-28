# Comando `noa new`

- **Fecha:** 2026-12-28
- **Tipo:** revisión de parche
- **Área:** CLI y creación de proyectos
- **Relacionado:** `src/commands/new.rs`, `tests/new.rs`

## Resumen

Se añadió `noa new`, que crea `noa.toml` y `src/main.noa` en el directorio
actual, sin crear una carpeta de proyecto adicional. El manifiesto usa los
valores de configuración de `app/noa.toml`; el código generado importa
`Lib::print` y saluda «Hola, mundo». El comando rechaza colisiones y no
sobrescribe archivos existentes.

## Hallazgos

- `src/commands/mod.rs` despacha `new` y lo incluye en la ayuda CLI.
- `src/commands/new.rs:21` obtiene el directorio actual; `create_project:34`
  prepara `src/` y crea los dos archivos sin reemplazar entradas existentes.
- `tests/new.rs` prueba el scaffold, la ejecución real del ejemplo y los casos
  de archivos ya existentes.
- La versión del paquete se actualizó a `0.10.0` en `Cargo.toml`, `Cargo.lock`
  y `CLAUDE.md` (cambio mediano según la norma X.Z.Y).

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 tests correctos.
- `cargo test --test new` — 3 tests correctos; el ejemplo generado compila y
  ejecuta «Hola, mundo».
- `cargo test --test diagnostics` — 4 tests correctos.
- `python3 tests/security_memory.py` — 0 fallos.
- `rustfmt --edition 2021 --check --config skip_children=true
  src/commands/mod.rs src/commands/new.rs tests/new.rs` — correcto.
- Enlaces relativos de la documentación de usuario actualizada — correctos.
- `cargo test` completo queda bloqueado por los `include_str!` de
  `tests/language.rs:119` que requieren `noa/src/lexer.noa`, `parser.noa` y
  `lexer_dump.noa`, ausentes previamente del repositorio.

## Recomendaciones

- Ejecutar `noa new` desde la carpeta donde se quiera inicializar el proyecto.
- Añadir metadatos de proyecto al manifiesto solo cuando el compilador los
  soporte; el `noa.toml` actual configura opciones de build.
