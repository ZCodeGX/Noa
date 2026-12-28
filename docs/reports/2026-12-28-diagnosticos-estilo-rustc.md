# Diagnósticos de error estilo rustc (ubicación, snippet y notas)

- **Fecha:** 2026-12-28
- **Tipo:** revisión
- **Área:** errors, lexer, parser, semantic, naodo, verifier, commands
- **Relacionado:** `docs/plan/PLAN_DESARROLLO.md`, `tests/diagnostics.rs`

## Resumen

Se rediseñó el sistema de errores del compilador para que, ante un fallo,
muestre la cabecera `error[ErrorKind]: mensaje`, la ubicación
`--> archivo:l:c`, el snippet de la línea exacta con el caret `^` alineado
y notas `= nota: …` con sugerencias de arreglo, al estilo de rustc. El
trabajo se hizo en cinco fases (infraestructura, posiciones en el frontend,
posiciones en los checkers, tests E2E y documentación), con alcance
acordado a **nivel sentencia**: las expresiones y las sentencias tupla
(`Expression`, `Return`, `Break`, `Continue`, `Assert`, `Panic`) no se
tocaron y heredan la posición de la función/sentencia contenedora.

## Hallazgos

- Infraestructura de diagnóstico en `src/errors.rs:61` (`Location` con
  `file/line/col/len/snippet`) y `src/errors.rs:92` (`CliError` con
  `notes` + `with_location:110`, `with_note:116`, `with_suggestions:123`).
- Render estilo rustc en `src/errors.rs:176` (`render_with(color)`), con
  soporte de `NO_COLOR` vía `colors_enabled:240`.
- Notas automáticas por tipo+mensaje en `src/errors.rs:249` (`suggest`):
  conversión `Int/Float/Str`, `mut` para inmutables, import para
  "no definida", firma para argumentos, `;`/`}` para sintaxis, `own/borrow`
  para ownership.
- El lexer pasó a tracking de posición `src/lexer/lexer.rs:3` (campos
  `line/column/token_line/token_column`) con `token_position:34`; antes no
  existía ningún line/col en el lexer.
- El parser captura la posición de cada declaración/sentencia en
  `src/parser/parser.rs` (`current_line/col` en `Parser:27`,
  `current_position:64`) y `parse_program:82` devuelve `ParseError
  { message, line, col }` (`src/parser/parser.rs:9`) en lugar de un
  `String` plano.
- El AST ganó campos `line/col` en `VarDecl`, `ConstantDecl`,
  `FunctionDecl`, `StructDecl`, `EnumDecl`, `IfStmt`, `WhileStmt`,
  `ForStmt`, `MatchStmt` y `Statement::Assignment`
  (`src/parser/ast.rs:150`), más los helpers `Statement::position:330` y
  `Declaration::position:345`.
- `src/nc/parse.rs` construye `StructDecl`/`EnumDecl` con `line` (col 1)
  para no romper el AST compartido.
- Los tres checkers exponen `current_position()` con save/restore por
  sentencia: `src/semantic/semantic.rs:25` (`verify_statement:265` →
  `verify_statement_inner:277`), `src/naodo/naodo.rs:37`
  (`check_statement:122` → `check_statement_inner:134`), y
  `src/verifier/math_verifier.rs:36` (usa `Cell` en `MathVerifier:22` para
  no cambiar las firmas `&self`; `simulate_block:110` →
  `simulate_statement:131`).
- Las cuatro fronteras de `src/commands/common.rs` (parse ~286, semántica
  ~311, noaDO ~330, verificación ~349) convierten el error a `CliError`
  con `location_from_source:260` (snippet desde el `source` en memoria) y
  `.with_suggestions()`.
- Errores internos `Err(String)` de cada etapa no se tocaron: la conversión
  con posición ocurre solo en la frontera, siguiendo la regla de colocar
  el cambio en la etapa más temprana que puede detectarlo.
- Límite conocido: `x = 2;` se parsea como
  `Statement::Expression(Expression::Assign)` (`src/parser/parser.rs:546`),
  sentencia sin posición → el error de inmutabilidad apunta a la línea de
  la función, no a la asignación. Es el fallback acordado a nivel
  sentencia; ver Recomendaciones.

## Verificación

```sh
cargo build                       # verde
cargo test --lib                  # 44 passed, 0 failed
cargo test --test diagnostics     # 4 passed, 0 failed
python3 tests/security_memory.py  # STATIC PASS x3, fallos: 0
```

Pruebas manuales del flujo completo (`noa build` sobre casos en
`/tmp/noa_errtest`):

- `var x: i64 = "hola";` → `error[ErrorType] … --> …:2:5` con snippet,
  caret alineado en `x` y `= nota: convierte el valor con Int(…)`.
- `let x = 5;` → `error[ErrorSyntax] … --> …:2:9` con
  `= nota: revisa la línea marcada: suele faltar ';' …`.
- `x = 2;` sobre variable inmutable → `error[ErrorType]` con
  `= nota: declara la variable con 'mut' …`.
- `var z: i64 = y + "x";` → `error[ErrorType]` en la línea 3 con nota de
  conversión.

Nota: `cargo test` completo sigue fallando en `tests/language.rs` por un
problema **preexistente** (`include_str!("../noa/src/*.noa")`: esos
archivos no están rastreados en git). No se relaciona con este cambio.

## Recomendaciones

- Posiciones en las sentencias tupla (`Expression`, `Return`, …) para que
  `x = 2;` apunte a su propia línea (cambio pequeño, ~18 sitios).
- Posiciones en expresiones (256 sitios `Expression::`) — alcance grande,
  pendiente de decisión.
- Notas de contexto en `resolve_local_imports` (`src/commands/common.rs:549`)
  usando la `Location` de `ParseError` del archivo importado.
- Arreglar `tests/language.rs` (falta `noa/src/*.noa` en el repo) para que
  `cargo test` completo vuelva a estar en verde.
