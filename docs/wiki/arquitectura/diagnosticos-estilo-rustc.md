# Diagnósticos estilo rustc: Location, render y notas

> Cómo el compilador localiza y presenta un error: dónde se captura la
> posición, cómo se renderiza el snippet con caret y de dónde salen las
> notas `= nota: …`.

## Contenido

Cuando `noa build` falla, el error se imprime así:

```text
error[ErrorType]: Variable 'x': tipo declarado I64 no coincide con inicializador String
  --> src/main.noa:2:5
  |
2 |     var x: i64 = "hola";
  |     ^
  |
  = nota: convierte el valor con Int(...), Float(...) o Str(...) según el tipo esperado; p. ej. Int("hola") para i64
```

Hay tres piezas independientes:

1. **`Location` + `notes` en `CliError`** (`src/errors.rs:61`,
   `src/errors.rs:92`): `Location { file, line, col, len, snippet }` guarda
   la ubicación y el texto de la línea; `notes` guarda los consejos.
   Se añaden con `with_location` (`src/errors.rs:110`), `with_note:116` y
   `with_suggestions:123`.

2. **Render** (`CliError::render_with`, `src/errors.rs:176`): dibuja
   cabecera `error[Kind]: …`, flecha `--> archivo:l:c`, gutter, snippet,
   caret `^` alineado a `col` y notas. `render()` usa `colors_enabled`
   (`src/errors.rs:240`), que respeta `NO_COLOR`. Sin `location` el
   resultado es una sola línea (test `render_without_location_is_single_line`).

3. **Notas automáticas** (`suggest`, `src/errors.rs:249`): según el
   `ErrorKind` y el texto del mensaje devuelve el consejo (conversión
   `Int/Float/Str`, `mut`, import, firma, `;`/`}`, `own/borrow`…).
   `with_suggestions()` lo adjunta en la frontera.

### De dónde sale la posición

- **Lexer** (`src/lexer/lexer.rs:3`): tracking `line/column`;
  `token_position()` (`src/lexer/lexer.rs:34`) devuelve la posición del
  último token emitido.
- **Parser** (`src/parser/parser.rs:27`): `current_line/col` y
  `peek_line/col` siguen a los tokens; `current_position()` (`:64`) los
  expone. Cada construcción de AST guarda la posición del token que abre
  la declaración/sentencia (`VarDecl`, `FunctionDecl`, `IfStmt`,
  `Statement::Assignment`…, todos con `line/col` en
  `src/parser/ast.rs`). `parse_program` (`src/parser/parser.rs:82`)
  devuelve `ParseError { message, line, col }`.
- **Checkers**: `SemanticAnalyzer`, `NaodoChecker` y `MathVerifier`
  guardan `current_pos` al entrar a cada sentencia/declaración
  (patrón save/restore: `verify_statement` → `verify_statement_inner`
  en `src/semantic/semantic.rs:265`, `check_statement:122` en
  `src/naodo/naodo.rs`, `simulate_block:110` en
  `src/verifier/math_verifier.rs`, que usa `Cell` para no cambiar
  firmas `&self`). Se lee con `current_position()`.

### Frontera: String → CliError con Location

Las cuatro fronteras del pipeline en `src/commands/common.rs` (`build`,
líneas ~286 parse, ~311 semántica, ~330 noaDO, ~349 verificación) son el
único sitio donde el error gana ubicación:

```rust
let mut error = CliError::ty(e);
if let Some((line, col)) = analyzer.current_position() {
    error = error.with_location(location_from_source(&opts.input, line, col, &source));
}
return Err(error.with_suggestions());
```

`location_from_source` (`src/commands/common.rs:260`) extrae el snippet de
la línea del `source` ya leído en memoria. Los `Err(String)` internos de
cada etapa no se tocan: solo la frontera los convierte.

### Tests

- Unitarios en `src/errors.rs` (`mod tests`, 5 tests de render/sugerencias).
- E2E en `tests/diagnostics.rs` (4 tests): compilan un `.noa` inválido con
  el binario real y verifican cabecera, `--> l:c`, alineación del caret y
  presencia de `= nota:`.

## Límites y advertencias

- Alcance **nivel sentencia**: las expresiones (256 sitios `Expression::`)
  y las sentencias tupla (`Expression`, `Return`, `Break`, `Continue`,
  `Assert`, `Panic`) no tienen posición propia; heredan la de la
  función/sentencia contenedora. Por eso `x = 2;` (que se parsea como
  `Statement::Expression(Expression::Assign)`) reporta la línea de
  `fn main`, no la suya.
- Los errores de las etapas de imports (`resolve_local_imports`) llevan la
  ruta en el mensaje pero no `Location`.
- `--force` imprime el error ignorado con `print_force` (una línea), sin
  snippet: es una decisión de UX, no un fallo.
- Ver `../../LIMITACIONES.md` para limitaciones generales del lenguaje.

## Relacionado

- Manual: [`docs/README.md`](../../README.md)
- Informe: [`../../reports/2026-12-28-diagnosticos-estilo-rustc.md`](../../reports/2026-12-28-diagnosticos-estilo-rustc.md)
- Código: `src/errors.rs`, `src/commands/common.rs:260`
- Otros artículos de esta wiki: `arquitectura/nc-directo.md`,
  `arquitectura/pipeline-de-compilacion.md` (pendiente)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-28
