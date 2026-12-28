# CLAUDE.md — Reglas para trabajar en Noa

Proyecto: compilador del lenguaje **Noa** (Rust) → NC → LLVM IR → clang.
Documentación de usuario en español (`docs/`). Este archivo es obligatorio
para toda IA que toque el repositorio.

## 0. Estructura de documentación (obligatoria)

```
docs/              manual de usuario: GUIA_NOA (entrada) + README + REFERENCIA
                   + GUIAS + LIMITACIONES
docs/wiki/         wiki colectiva: conceptos, guías y arquitectura en profundidad
                   (NO duplica el manual; ver docs/wiki/README.md y docs/wiki/plantilla.md)
docs/log/          bitácora: un .md por sesión o por bug detectado
                   (docs/log/AAAA-MM-DD-<titulo>.md o ...-bug-<titulo>.md)
docs/reports/      informes formales de IA: revisión de parche, diagnóstico de
                   bug, informe de estado (plantilla en docs/reports/README.md)
```

Flujos al terminar trabajo:
- **Parche no trivial** → informe en `docs/reports/` + actualiza `map.txt` si
  cambiaron líneas; si hubo problemas durante la sesión, entrada en `docs/log/`.
- **Bug** → entrada en `docs/log/`; al resolverlo, informe con verificación
  en `docs/reports/` y marcar el log como resuelto.
- **Conocimiento nuevo** (regla, límite, trampa del diseño) → artículo en
  `docs/wiki/` (copiar `docs/wiki/plantilla.md`) y registrarlo en la tabla del
  `docs/wiki/README.md` de su sección.
- `docs/` solo cambia si cambia el comportamiento observable del usuario;
  mantener `GUIA_NOA`, `README`, `REFERENCIA`, `GUIAS` y `LIMITACIONES`
  coherentes y sin enlaces rotos (verificar con un grep de `](…)`).

## 1. Navegación (ahorro de tokens)

1. **Primero `map.txt`**: contiene el mapa de archivos, funciones y números
   de línea. Úsalo para localizar el código; no escanees el repo entero.
2. **Búsqueda dirigida**: `grep -n "patron" archivo` o Glob antes que
   leer archivos completos. Los archivos grandes (`common.rs` 2429,
   `ir_generator.rs` 2371, `ir.rs` 1242, `parser.rs` 1011) NUNCA se leen
   enteros: lee solo el rango necesario (Read con offset/limit).
3. **No releer** lo ya leído en la misma sesión; usa el mapa o notas.
4. **No leer** `target/`, `.git/`, `noa.zip`, ni dependencias.
5. Docs: leer solo el capítulo de `docs/` relevante a la duda.

## 2. Cómo se analiza el proyecto

La cadena de compilación es fija (detalle en `map.txt`; orquestador:
`src/commands/common.rs:254` `build`). Si tu cambio afecta el flujo,
recorre las etapas en este orden y comprueba qué paso consume lo que
modificaste:

```
Lexer → Parser → imports locales → imports Lib:: → validate_supported
→ SemanticAnalyzer → NaodoChecker → MathVerifier → NCLowerer
→ optimize_nc → LLVMGenerator::generate_nc → clang
```

- AST y tipos centrales: `src/parser/ast.rs` (si cambias un nodo,
  revisa parser, semantic, naodo, nc/ir, llvm).
- Errores: siempre vía `CliError` + `ErrorKind` (`src/errors.rs`), con
  constructor apropiado (`syntax`, `ty`, `module`, `ownership`, `verify`,
  `backend`, `link`, `config`, `io`, `cli`). Nunca códigos numéricos.

## 3. Cómo se hace un parche

1. **Localizar** en `map.txt` el archivo/función objetivo.
2. **Leer** el mínimo contexto alrededor de la función (±30 líneas) y sus
   llamadores (grep del nombre).
3. **Decidir la etapa**: ¿el cambio es de frontend (lexer/parser),
   semántica, ownership, verifier, NC, LLVM o lib/? Coloca el cambio en
   la etapa más temprana que pueda detectarlo (los errores tempranos
   evitan corromper etapas posteriores).
4. **Editar de forma quirúrgica** con Edit (oldString/newString). No
   reescribas archivos completos; no renombres masivamente sin necesidad.
5. **Convención de tests**: si el cambio altera comportamiento observable,
   añade un test unitario en el `mod tests` del propio archivo (si existe)
   o en `tests/language.rs` (test E2E con `TestProject::compile`).
   Nombres de test descriptivos en snake_case, p. ej.
   `while_termination_checks_break_nested_loops_and_self_bounds`.
6. **Verificar** (obligatorio antes de dar por terminado):
   ```sh
   cargo build
   cargo test
   python3 tests/security_memory.py
   ```
   Si tocas solo docs: no hace falta build, pero enlaza bien los archivos.
7. **Documentar** (sección 0): informe en `docs/reports/`, log en `docs/log/` si
   hubo tropiezos, wiki si hay conocimiento nuevo, `map.txt` actualizado.
8. **No commitear** salvo que el usuario lo pida explícitamente.

## 4. Convenciones de nombres (seguir al pie de la letra)

### Rust (`src/`)
- Funciones/métodos/variables: `snake_case` (`check_expression`,
  `lower_function`).
- Structs/enums/traits: `PascalCase` (`NaodoChecker`, `NCOp`,
  `FunctionDecl`).
- Módulos: en minúsculas sin guiones (`symbol_table`, `math_verifier`).
- Prefijos de etapa en nombres de fase: `parse_*` (parser),
  `verify_*`/`check_*` (análisis), `lower_*`/`generate_*` (bajada),
  `emit_*` (salida LLVM), `resolve_*` (imports), `rewrite_*`
  (transformaciones sobre AST).
- Comentarios y mensajes de error en **español**; doc-comments `///` o
  `//!` en español (ver `src/errors.rs`).
- Sin códigos de error numéricos; `ErrorKind` con nombre.

### Noa (`lib/`, `noa/`, tests `.noa`)
- Funciones: `snake_case` (`list_push`, `read_line`), públicas con `pub fn`.
- Constructores/conversores: `PascalCase` (`Str`, `Int`, `Float`, `Bool`,
  `list_new` en fachadas → `new`).
- Tipos: `i64 i32 u32 u64 float bool string` (minúsculas).
- Modificadores de memoria en parámetros: `own`, `borrow`, `bmut`
  (en ese espíritu; `bmut` = mutable).
- Un archivo por función en `lib/`: `lib/<paquete>/<fn>.noa`; fachada del
  paquete en `lib/<paquete>/mod.noa`. Excepción: raíz de `lib/` con
  funciones sueltas (`print.noa`, `len.noa`, `abs.noa`, …).
- Runtime C: `lib/<paquete>/_<paquete>.c`, funciones C con prefijo
  `noa_` (`noa_list_push`, `noa_sys_pid`). El `extern "C" fn` declarado en
  el `.noa` debe coincidir exactamente con la firma del `.c`.
- Imports de usuario: solo `import Lib::<segmentos>;` (full). Los imports
  locales del proyecto usan `import ruta::modulo;`.
- Sobrecarga por tipo en archivos familia: `Str_i64.noa`, `Str_float.noa`
  (mismo nombre `Str`, distinto tipo de argumento).

### Documentación (`docs/`)
- Español; entrada `GUIA_NOA.md` + estructura `README` + `REFERENCIA.md` +
  `GUIAS.md` + `LIMITACIONES.md`. Mantenerlos coherentes si cambia el
  comportamiento.

## 5. Reglas duras

- No rompas la cadena Lexer→…→clang: todo cambio de sintaxis/AST debe
  propagarse por todas las etapas que consumen ese nodo.
- No añadas dependencias nuevas sin pedirlo.
- Mantén `cargo build` y `cargo test` en verde; la CI
  (`.github/workflows/ci.yml`) también corre `tests/security_memory.py`.
- Flags CLI existentes no se renombran (`--no-sema`, `--no-naodo`,
  `--no-verify`, `--force`, `--keep-temps`, `--emit-nc`, `--emit-ll`, …).
- Si `map.txt` queda desactualizado tras tu parche (líneas nuevas o
  renombres), actualízalo en el mismo cambio.

## 6. Versionado del lenguaje

La versión actual de Noa es `0.12.0`. Mantén sincronizadas la versión de
`Cargo.toml` y la entrada del paquete `noa` en `Cargo.lock`.

Usa el formato `X.Z.Y` y modifica solo el componente correspondiente al
alcance del cambio:
- **X** para una actualización grande que cambie el lenguaje o sus funciones.
- **Z** para una actualización mediana.
- **Y** para un cambio pequeño, un parche o un ajuste de configuración.

Cada IA que realice cambios debe decidir su alcance con estos criterios y
actualizar la versión al terminar el cambio cuando corresponda.
