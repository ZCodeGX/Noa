# Plan de desarrollo — Diagnósticos estilo rustc

**Fecha:** 2026-12-28
**Estado:** en curso (Fases A–D completadas; Fase E parcial)
**Alcance acordado:** nivel sentencia — posiciones exactas en declaraciones,
asignaciones y control de flujo; las expresiones y las sentencias tupla
(`Expression`, `Return`, `Break`, `Continue`, `Assert`, `Panic`) no se tocan
y heredan la posición de la función/sentencia contenedora.

## Objetivo

Cuando el compilador falla, mostrar un diagnóstico completo estilo rustc:

```
error[ErrorType]: Variable 'x': tipo declarado I64 no coincide con inicializador String
  --> src/main.noa:2:5
  |
2 |     var x: i64 = "hola";
  |     ^
  |
  = nota: convierte el valor con Int(...), Float(...) o Str(...) según el tipo esperado
```

Requisitos: cabecera `error[ErrorKind]: mensaje`, ubicación `--> archivo:l:c`,
snippet de la línea exacta con caret `^` alineado, y notas `= nota: …` de
arreglo. Sin códigos numéricos de error; todo vía `CliError` + `ErrorKind`.

## Diseño

- `Location { file, line, col, len, snippet }` y `notes: Vec<String>` viven en
  `CliError` (`src/errors.rs`).
- El render (`CliError::render_with(color)`) dibuja cabecera, `-->`, gutter,
  snippet, caret y notas; respeta color/`NO_COLOR`.
- `suggest(kind, message)` genera la nota según el tipo y el texto del error
  (conversión de tipo, `mut`, import, firma, `;`/`}`, ownership, rutas).
- El parser captura posiciones de token (`Lexer::line/column`) y las guarda en
  los AST de declaración/sentencia; `ParseError { message, line, col }` solo lo
  devuelve `parse_program`.
- Los checkers (semantic, noaDO, verifier) guardan `current_pos` al entrar a
  cada sentencia/declaración (save/restore) y lo exponen con
  `current_position()`; la frontera en `common.rs` lo convierte en `Location`
  con el snippet del `source` en memoria.
- Los `Err(String)` internos de cada etapa NO se tocan; la conversión a
  `CliError` con posición ocurre únicamente en la frontera de `common.rs`.

## Fases y estado

| Fase | Contenido | Estado |
|------|-----------|--------|
| A | Infraestructura de diagnóstico en `src/errors.rs` (`Location`, `notes`, `render_with`, `suggest`) + 5 tests unitarios | ✅ completada |
| B | Posiciones en lexer (`line/column/token_position`), parser (`current_line/col`, `ParseError`) y AST (`line/col` en `VarDecl`, `ConstantDecl`, `FunctionDecl`, `StructDecl`, `EnumDecl`, `IfStmt`, `WhileStmt`, `ForStmt`, `MatchStmt`, `Statement::Assignment` + `position()`) | ✅ completada |
| C | `current_pos` en los tres checkers (save/restore) y fronteras en `common.rs` con `location_from_source` + `with_suggestions` | ✅ completada |
| D | Tests E2E del formato de error en `tests/diagnostics.rs` (4 tests) | ✅ completada |
| E | Informe en `docs/reports/`, `map.txt` actualizado, artículo wiki, log si hubo tropiezos | ✅ completada |

## Archivos tocados

- `src/errors.rs` — `Location`, `CliError::{with_location,with_note,with_suggestions}`, `render_with`, `suggest`.
- `src/lexer/lexer.rs` — tracking `line/column`, `token_position()`.
- `src/parser/ast.rs` — campos `line/col`, `Statement::position()`, `Declaration::position()`.
- `src/parser/parser.rs` — `ParseError`, posiciones de token, captura de posición en cada construcción.
- `src/nc/parse.rs` — `StructDecl`/`EnumDecl` con `line` (col 1).
- `src/semantic/semantic.rs`, `src/naodo/naodo.rs`, `src/verifier/math_verifier.rs` — `current_pos` + `current_position()` (verifier usa `Cell` para no cambiar firmas `&self`).
- `src/commands/common.rs` — `location_from_source` y las cuatro fronteras (parse, semántica, noaDO, verificación).
- `tests/diagnostics.rs` — tests E2E del formato (nuevo).
- `map.txt` — actualizado con líneas nuevas.

## Verificación

```sh
cargo build                    # verde
cargo test --lib               # 44 passed
cargo test --test diagnostics  # 4 passed
python3 tests/security_memory.py  # 0 fallos
```

Nota: `cargo test` completo falla en `tests/language.rs` por un problema
**preexistente** (`include_str!("../noa/src/*.noa")` — esos archivos no están
en el repo). No está relacionado con este cambio.

## Estado final (2026-12-28)

1. ✅ **Informe formal** en `docs/reports/2026-12-28-diagnosticos-estilo-rustc.md`.
2. ✅ **Artículo wiki** en `docs/wiki/arquitectura/diagnosticos-estilo-rustc.md`,
   registrado en la tabla de `docs/wiki/arquitectura/README.md`.
3. ⏭️ **Log** en `docs/log/` — no hubo tropiezos graves; omitido.
4. ✅ **Versión** `0.7.9` → `0.8.9` (alcance Z: cambio mediano observable)
   en `Cargo.toml`, `Cargo.lock` y `CLAUDE.md`.

### Pendiente / futuro

- Posiciones en sentencias tupla (`Expression`, `Return`, …) para que la
  asignación `x = 2;` apunte a su línea en vez de a la función.
- Posiciones en expresiones (256 sitios `Expression::`) — alcance grande.
- Notas de contexto en imports (`resolve_local_imports` ya lleva la ruta
  en el mensaje).
- Arreglar `tests/language.rs` (falta `noa/src/*.noa` en el repo).
