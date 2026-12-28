# Instalación con Cargo y biblioteca estándar embebida

- **Fecha:** 2026-12-28
- **Tipo:** revisión de parche
- **Área:** build, resolución de `Lib::` e instalación de los binarios
- **Relacionado:** `docs/plan/PLAN_INSTALACION_CARGO.md`

## Resumen

Se añadió el empaquetado de `lib/` dentro de los ejecutables y la extracción
del bundle al directorio de datos del usuario cuando no hay una biblioteca
junto al binario. `cargo install --path .` instala `noa` y `noac`; el binario
instalado compiló un programa con `Lib::print` desde un directorio externo al
checkout, sin configurar `NOA_LIB`.

## Hallazgos

- `build.rs` genera un array `include_bytes!` y un `BUNDLE_ID` de los contenidos;
  los cambios en `lib/` vuelven a ejecutar el build script.
- `src/bundle.rs` resuelve `NOA_LIB`, rutas adyacentes al ejecutable, bundle
  embebido en `$XDG_DATA_HOME/noa/lib/<BUNDLE_ID>` o
  `~/.local/share/noa/lib/<BUNDLE_ID>`, y el checkout como fallback.
- Los programas sin `import Lib::` no activan la resolución ni la extracción
  del bundle.
- La extracción conserva directorios por identificador para no reemplazar
  archivos que una instancia de otra versión todavía pueda usar.
- `src/commands/common.rs` usa `crate::bundle::lib_root()` para imports y
  recursos de enlace como `ncgame/driver`.
- La ayuda CLI, README y guías describen la instalación y la ubicación del
  bundle. La versión se sincronizó a `0.9.0` en `Cargo.toml`, `Cargo.lock` y
  `CLAUDE.md`.

## Verificación

- `cargo build` — correcto.
- `cargo test --lib` — 54 tests correctos.
- `cargo test --test diagnostics` — 4 tests correctos.
- `python3 tests/security_memory.py` — 0 fallos.
- `cargo install --locked --path . --root /tmp/noa-cargo-install-smoke-20261228`
  — instaló ambos bins. `noac run smoke.noa`, desde fuera del checkout, produjo
  `bundle-ok` y extrajo `lib/` usando el fallback de `HOME`.
- `rustfmt --edition 2021 --check --config skip_children=true build.rs
  src/bundle.rs src/commands/mod.rs src/commands/common.rs` — correcto.
- `cargo test` completo no compila por el problema preexistente en
  `tests/language.rs`: faltan `noa/src/lexer.noa`, `parser.noa` y
  `lexer_dump.noa` para sus `include_str!`. El fallo no está relacionado con
  este parche.

## Recomendaciones

- Cuando se incorporen o cambien archivos en `lib/`, recompilar el crate para
  que se incluyan en el bundle.
- Si se añade distribución de paquetes precompilados, verificar que el
  proceso de empaquetado incluya `lib/` y `build.rs`.
