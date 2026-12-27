# Compilar .nc directamente

> Cómo el compilador acepta archivos `.nc` escritos a mano y los baja a
> LLVM/clang sin pasar por el frontend Noa, y cuál es su formato textual.

## Contenido

`noac` puede compilar dos cosas:

- **`.noa`** — la ruta normal: Lexer → Parser → semántica → noaDO →
  verificador → `NCLowerer` → `.nc` → LLVM → clang.
- **`.nc`** — la IR textual de Noa Core ya escrita: se parsea de vuelta a
  `NCProgram` (`src/nc/parse.rs:39`) y se continua desde ahí con
  `generate_nc` → clang (`src/commands/common.rs:477` `build_from_nc`).

Se detecta por extensión en `build()` (`src/commands/common.rs:259`) o por
el subcomando explícito:

```sh
noac archivo.nc -o programa          # por extensión
noac nc archivo.nc -o programa       # subcomando
noac nc archivo.nc --emit-ll salida.ll --ll-only   # solo LLVM IR
```

El manifiesto `noa.toml` aplica igual (`target_dir`, `output`, `opt`,
`link` de `[dependencies.*]`…), incluida la clave `ll_only = true`
equivalente a `--ll-only`.

### Formato `.nc`

El texto lo emite `NCProgram::to_text` (`src/nc/ir.rs:1086`) y lo consume
`parse_nc_text`. Es *lossless*: parsear el `.nc` de un programa `.noa`
produce el mismo LLVM IR que la ruta normal (test
`nc_text_roundtrip_preserves_llvm_output` en `src/nc/parse.rs:939`).

```text
; comentarios con ';' fuera de comillas
struct Punto { x: i64, y: i64 }
enum Valor { Numero(i64), Vacio }

func suma(a: i64, b: i64) -> i64
  r0:i64 = Add a, b
  return r0
end
extern "C" fn putchar(c: i32) -> i32
func main() -> i32
  local p: Punto
  r0:i64 = const 2
  r1:i64 = call suma(r0:i64, r0:i64)
  r2:Punto = struct Punto {0:r0:i64, 1:r1:i64}
  store p, r2
  r3:i32 = const 42
  return r3
end
```

Reglas clave:

- **Cabecera**: `func nombre(params) -> tipo [extern ["abi"]]`; `...` en
  los parámetros marca variadic; el cuerpo va entre cabecera y `end`
  (sin llaves). `local nombre: tipo` declara slots.
- **Instrucciones con destino**: `<reg>:<tipo> = ...` — `const`, `load`,
  `call`, `cast`, `field`, `enum_payload`, binarios (`Add`, `Lt`, `Eq`…)
  y unarios (`Not`, `Neg`).
- **`cast`**: el tipo del lhs **es** el tipo destino; después va solo el
  origen: `r1:i32 = cast i64 r0`.
- **`call`**: los argumentos llevan tipo (`r1:i64`); si hay destino con
  tipo el retorno es ese tipo, sin destino es `void`:
  `r0:i64 = call doble(r1:i64)` / `call imprimir(r1:string)`.
- **Sin tipo en el lhs** (el tipo vive en otro campo): `r0 = struct …`,
  `r0 = enum Color::1 {…}`, `r0 = enum_tag Color r1`.
- **`enum_tag`** imprime primero el enum: `r0 = enum_tag Color r1`.
- **`set_field`**: `set_field var Tipo {Dueño:índice:tipo, …} registro`.
- **Literales** según el tipo: `42` (numérico), `true`/`false`, `"texto"`
  con escapes de Rust (`\n`, `\"`, `\u{…}`).
- Identificadores: letras, dígitos, `_` y `.` (p. ej. `x.local3`).

## Límites y advertencias

- `--no-sema`, `--no-verify`, `--no-naodo` y `--nc-O*` **no aplican** al
  compilar `.nc`: esas etapas solo existen en la ruta `.noa`.
- No hay verificador de `.nc` (`--no-verify-nc` sigue siendo placeholder):
  registros mal escritos pueden silenciarse en el backend y fallar más
  adelante en `clang`.
- Las funciones nativas (`print`, `utils_*`, …) no se auto-enlazan: si el
  `.nc` las usa, hay que pasar `--link`/`--link-lib` o declararlas con
  `extern` y enlazar a mano.
- `--ll-only` es incompatible con `noac run`.

## Relacionado

- Manual: [`docs/GUIAS.md`](../../GUIAS.md) (CLI y manifiesto),
  [`docs/GUIA_NOA.md`](../../GUIA_NOA.md) §14–15
- Código: `src/nc/parse.rs`, `src/nc/ir.rs:1086` (`to_text`),
  `src/commands/common.rs:477` (`build_from_nc`)
- Otros artículos de esta wiki: `arquitectura/pipeline-de-compilacion.md`
  (pendiente), `arquitectura/nc-optimizador.md` (pendiente)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
