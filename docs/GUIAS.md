# Guías de Noa

Guías prácticas paso a paso. La sintaxis está en
[REFERENCIA.md](REFERENCIA.md); los límites, en
[LIMITACIONES.md](LIMITACIONES.md).

## 1. Requisitos e instalación

- **Rust y Cargo** (toolchain estable) para compilar el compilador.
- **clang** accesible desde `PATH` para generar ejecutables.
- **SDL2 y SDL2_ttf** de desarrollo solo si usas `Lib::zgx` (ventanas).
- POSIX/libm según los paquetes de `lib/` que uses (`math` enlaza `-lm`).

Desde la raíz del repositorio:

```sh
cargo build --bin noac
./target/debug/noac help
```

Binarios: `noac` (principal) y `noa` (alias compatible); ambos comparten
la misma interfaz.

## 2. Primer programa

Crea `hola.noa`:

```noa
import Lib::print;

fn main() {
    print("Hola, Noa!\n");
}
```

Ejecuta o compila:

```sh
./target/debug/noac run hola.noa
./target/debug/noac build hola.noa -o hola && ./hola
```

Consejos: conserva ejemplos pequeños al investigar un error; vuelve a
activar todas las comprobaciones para la compilación final.

## 3. CLI y configuración

```text
noac help
noac build archivo.noa [opciones]
noac run archivo.noa [opciones] [-- argumentos...]
noac archivo.noa [opciones]        (atajo de build)
noac nc archivo.nc [opciones]      (compila un .nc escrito a mano)
noac archivo.nc [opciones]         (atajo: la extensión .nc activa la ruta NC)
```

### Opciones

| Opción | Descripción |
|---|---|
| `-o RUTA` | Ruta del ejecutable (por omisión `<target_dir>/<nombre>`). |
| `-O0` … `-O3` | Optimización de `clang` (por omisión `-O0`). |
| `--nc-O0` … `--nc-O3` | Optimización de la salida textual `.nc`. |
| `--emit-nc RUTA` | Escribe NC en una ruta explícita. |
| `--emit-ll RUTA` | Escribe LLVM IR en una ruta explícita. |
| `--no-nc` | No escribe el artefacto NC (NC se usa internamente igual). |
| `--keep-temps` | Conserva `.nc`/`.ll` temporales. |
| `--ll-only` | Solo escribe el `.ll`; no enlaza con `clang` (solo `.nc`). |
| `--no-verify` | Omite el verificador matemático. |
| `--no-naodo` | Omite el análisis noaDO. |
| `--no-sema` | Omite el análisis semántico. |
| `--no-verify-nc` | Omite la comprobación NC (placeholder). |
| `--force` | Continúa ante ciertos fallos; solo diagnóstico. |
| `--link RUTA` | Añade archivo fuente u objeto al enlace. |
| `--link-lib NOMBRE`, `-l` | Enlaza una biblioteca. |
| `--link-search RUTA`, `-L` | Ruta de búsqueda de bibliotecas. |
| `--config RUTA` | Manifiesto alternativo a `noa.toml`. |
| `-h`, `--help` | Ayuda. |

En `noac run`, los argumentos del programa van después de `--`:

```sh
noac run app.noa -- uno dos
```

### Manifiesto `noa.toml`

Si no se pasa `--config`, el compilador busca `noa.toml` desde el
directorio del `.noa` hacia arriba. Las rutas relativas se resuelven
desde el directorio del manifiesto (por omisión `./target`):

```toml
[build]
target_dir = "target"
output = "bin/aplicacion"
opt = 2
nc_opt = 1
keep_temps = true
ll_only = false

[dependencies.libm]
name = "libm"
version = "*"
link = "m"
```

`[dependencies.ID]` acepta `name`, `version`, `link` y opcionalmente
`search`: son datos de enlace; el manifiesto no descarga dependencias.
En `[build]` también valen `emit_nc`, `emit_ll` y `ll_only` (equivalente
a `--ll-only`); un flag de la CLI tiene prioridad sobre el manifiesto.

### Compilar un `.nc` directamente

Además de `.noa`, el compilador acepta archivos con la IR textual de
Noa Core (`.nc`), ya sea por extensión o con el subcomando `nc`:

```sh
noac nc programa.nc -o programa     # genera binario
noac programa.nc --emit-ll out.ll --ll-only   # solo LLVM IR, sin enlazar
```

La sintaxis del `.nc`, sus límites y un ejemplo completo están en la
wiki: [`wiki/arquitectura/nc-directo.md`](wiki/arquitectura/nc-directo.md).
`--no-sema`, `--no-verify`, `--no-naodo` y `--nc-O*` no aplican en esta
ruta: esas etapas solo existen para `.noa`.

## 4. Diagnosticar una compilación

Guarda los artefactos intermedios:

```sh
noac build app.noa --emit-nc target/app.nc --emit-ll target/app.ll --keep-temps
```

- `.nc` — qué instrucciones produjo la bajada.
- `.ll` — lo que recibirá `clang`.

Si algo falla, reduce el programa a un caso mínimo, conserva ambas
salidas y el comando exacto; los errores llevan `ErrorKind` con nombre
(sin códigos numéricos). Los flags `--no-*` desactivan etapas para
aislar el fallo; no los uses para ocultar errores en la compilación real.

## 5. Usar la biblioteca `Lib::`

```noa
import Lib::print;
import Lib::Str;
import Lib::list;
import Lib::math::sqrt;
```

- Raíz de `lib/` (`print.noa`, `abs.noa`, `Str_i64.noa`, …): se importa
  por nombre de archivo, p. ej. `import Lib::print;`.
- Paquetes (`lib/<paquete>/`): `import Lib::<paquete>;` carga su
  `mod.noa` (fachada) con re-exports, o a un archivo concreto con
  `import Lib::<paquete>::<archivo>;`.
- Nada se inyecta implícitamente.

### Inventario

| Paquete | Funciones (fachada) |
|---|---|
| raíz | `print`, `len`, `free`, `abs`, `max`, `min`, `Str`, `Int`, `Float`, `Bool` |
| `Lib::list` | `new`, `push`, `get`, `set`, `size`, `destroy` |
| `Lib::dict` | `new`, `set`, `get`, `has`, `remove`, `size`, `destroy` |
| `Lib::str` | `concat`, `contains`, `ends_with`, `index_of`, `lower`, `ord`, `repeat`, `replace`, `reverse`, `starts_with`, `substr`, `trim`, `upper` |
| `Lib::io` | `input`, `read_line`, `read_text`, `write_text` |
| `Lib::math` | `ceil`, `clamp`, `e`, `floor`, `pi`, `pow`, `round`, `sqrt`, `trig::{sin,cos,tan}` |
| `Lib::json` | `parse`, `type_of`, `size` (+ `json_*` en archivos sueltos) |
| `Lib::sys` | `arg`, `argc`, `chdir`, `cmd`, `cwd`, `exists`, `exit`, `getenv`, `hostname`, `is_dir`, `mkdir`, `os`, `pid`, `rm`, `setenv`, `unsetenv` |
| `Lib::time` | `NowSeconds`, `NowMs`, `Sleep` |
| `Lib::zgx` | `version`, `window`, `label`, `label_sized`, `set_label`, `hourglass`, `set_hourglass`, `button`, `poll`, `render`, `is_open`, `set_title`, `close`, `last_error` |

Los errores típicos de imports (`módulo no encontrado`, `import ambiguo`,
`no hay variante única`, `función privada`) están catalogados en
[LIMITACIONES.md](LIMITACIONES.md).

### Memoria de los recursos

```noa
var l: string = list::new();
list::push(l, "uno");
// ...
list::destroy(l);            // list y dict
// json: json_free solo en la raíz
free(texto_de_Str);          // cadenas de Str/concat/json_string
```

Libera cada recurso una vez; no reutilices manejadores tras `destroy`.

## 6. Enlazar código C propio

Declara la firma y pasa la implementación al enlace:

```noa
extern "C" fn mi_funcion(valor: i64) -> i64;
```

```sh
noac build main.noa --link ruta/implementacion.c -o programa
noac build main.noa --link-lib m
```

- Firmas, convención de llamada y tipos deben coincidir; una discrepancia
  falla fuera del control del sistema de tipos de Noa.
- Los paquetes de `lib/` enlazan solos sus `.c`/`.cpp` y `math` añade
  `-lm`; no requieren `--link`.
- C++: exporta los símbolos con ABI C (`extern "C"`) y enlaza su
  biblioteca estándar si hace falta (`--link-lib stdc++`).
- También se declaran en `noa.toml` bajo `[dependencies.ID]`.

## 7. Escribir una prueba

- Unitarias: `mod tests` dentro del archivo Rust afectado.
- E2E: `tests/language.rs` con `TestProject::compile("fn main() { ... }")`;
  nombres en `snake_case` descriptivos.

```sh
cargo test                        # toda la suite
cargo test --test language <filtro>
python3 tests/security_memory.py  # sondas de memoria (requiere cargo build --bin noa)
```

La CI (`.github/workflows/ci.yml`) ejecuta ambos.
