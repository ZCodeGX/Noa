# Guías de Noa

Guías prácticas paso a paso. La sintaxis está en
[REFERENCIA.md](REFERENCIA.md); los límites, en
[LIMITACIONES.md](LIMITACIONES.md).

## 1. Requisitos e instalación

- **Rust y Cargo** (toolchain estable) para compilar el compilador.
- **clang** accesible desde `PATH` para generar ejecutables.
- **SDL2 y SDL2_image** de desarrollo si usas `Lib::ncgame` (juegos 2D).
- **SDL2 y SDL2_ttf** de desarrollo si usas `Lib::zgx` (ventanas).
- POSIX/libm según los paquetes de `lib/` que uses (`math` enlaza `-lm`).

En Debian/Ubuntu, instala las dependencias de desarrollo gráficas con:

```sh
sudo apt install libsdl2-dev libsdl2-image-dev libsdl2-ttf-dev
```

Desde la raíz del repositorio:

```sh
cargo build --bin noac
./target/debug/noac help
```

Para instalar los dos ejecutables (`noa` y `noac`) en el directorio de Cargo
del usuario y poder ejecutarlos desde cualquier carpeta:

```sh
cargo install --path .
noac help
```

Comprueba que `~/.cargo/bin` esté en `PATH`. La biblioteca estándar se embebe
en los ejecutables y se extrae al directorio de datos del usuario en el primer
uso; no hace falta configurar `NOA_LIB`. Si modificas `lib/`, recompila el
compilador para actualizar el bundle.

Binarios: `noac` (principal) y `noa` (alias compatible); ambos comparten
la misma interfaz.

## 2. Primer programa

En una carpeta vacía, `noa new` crea `noa.toml` y `src/main.noa` en esa misma
ruta; no crea una carpeta de proyecto adicional. El archivo generado importa
`Lib::print` y muestra «Hola, mundo». Ejecútalo con:

```sh
noa new
noa run
```

El comando no sobrescribe un `noa.toml` o `src/main.noa` existente. El
manifiesto generado declara el paquete y el binario `hola`; la salida queda
en `target/bin/hola`.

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
noac new
noac --version
noac build [opciones]               (proyecto del noa.toml actual)
noac build archivo.noa [opciones]
noac run [--bin nombre] [-- args...] (proyecto del noa.toml actual)
noac run archivo.noa [opciones] [-- argumentos...]
noac archivo.noa [opciones]        (atajo de build)
noac nc archivo.nc [opciones]      (compila un .nc escrito a mano)
noac archivo.nc [opciones]         (atajo: la extensión .nc activa la ruta NC)
```

### Opciones

| Opción | Descripción |
|---|---|
| `-o RUTA` | Ruta del ejecutable (por omisión `<target_dir>/<nombre>`). |
| `--bin NOMBRE` | Selecciona un bin del manifiesto; `build` sin selector compila todos. |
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
| `--version`, `-v` | Muestra la versión del lenguaje Noa. |
| `-h`, `--help` | Ayuda. |

En `noac run`, los argumentos del programa van después de `--`:

```sh
noac run app.noa -- uno dos
```

### Manifiesto `noa.toml`

Sin archivo de entrada, `noa build` y `noa run` usan el manifiesto `noa.toml`
de la carpeta actual o de una carpeta superior. Sus rutas relativas se
resuelven desde la carpeta del manifiesto. `target_dir` y su alias
`output_dir` indican la carpeta de artefactos:

```toml
[package]
name = "aplicacion"
version = "0.1.0"

[build]
output_dir = "target"
opt = 2
nc_opt = 1

[[bin]]
name = "aplicacion"
path = "src/main.noa"

[lib]
name = "milib"
path = "src/lib.noa"
output = "target/lib/libmilib"

[dependencies.libm]
name = "libm"
version = "*"
link = "m"
```

`[package]` requiere `name` y `version`. Se puede declarar más de un
`[[bin]]`; cada ruta puede terminar en `.noa` o `.nc`. `noa build` compila
todos los bins declarados y, si existe `[lib]`, también genera
`lib<name>.a` y `lib<name>.so` en Linux. Ambos formatos se producen; los
bins enlazan automáticamente la biblioteca estática del mismo manifiesto.
`noa run` usa el único bin o requiere `--bin nombre` si hay varios.

En cada `[[bin]]` se pueden sobrescribir opciones de `[build]` como `opt`,
`nc_opt` y `output` solo para ese bin. `output` indica la ruta del
ejecutable. En `[lib]`, `output` es el prefijo de salida (sin extensión, o
con `.a`/`.so`); las rutas por omisión son `target/lib/lib<name>.a` y
`target/lib/lib<name>.so`.

Las funciones exportadas por `[lib]` se definen como
`pub extern "C" fn nombre(...) { ... }`. Un bin las declara mediante la
interfaz FFI `extern "C" fn nombre(...);`; la biblioteca del proyecto se
enlaza automáticamente. Las funciones internas no se exportan.

`[dependencies.ID]` acepta `name`, `version`, `link` y opcionalmente
`search`: son datos de enlace; el manifiesto no descarga dependencias.
En `[build]` también valen `emit_nc`, `emit_ll`, `keep_temps` y `ll_only`;
un flag de la CLI tiene prioridad. Las opciones de compilación directa con
un archivo de entrada siguen disponibles.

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
| `Lib::url` | `path_only`, `query_string`, `query_get`, `join_path`, `decode` |
| `Lib::crypto` | `random_hex`, `sha256_hex`, `hmac_sha256_hex`, `ct_eq`, `hex_encode`, `verify_sig`, `aes256_gcm_encrypt`, `aes256_gcm_decrypt`, `last_error` |
| `Lib::env` | `strip_quotes`, `parse_line`, `load_text`, `load_file`, `get_or` |
| `Lib::io` | `input`, `read_line`, `read_text`, `write_text` |
| `Lib::math` | `ceil`, `clamp`, `e`, `floor`, `pi`, `pow`, `round`, `sqrt`, `trig::{sin,cos,tan}` |
| `Lib::net` | `listen`, `accept`, `read`, `write`, `close`, `connect`, `last_error` |
| `Lib::http` | `parse_request`, `method`, `path`, `header`, `body`, `response`, `status_text`, `ok_text`, `ok_json`, `not_found`, `bad_request`, `last_error` |
| `Lib::json` | `parse`, `type_of`, `size` (+ `json_*` en archivos sueltos) |
| `Lib::random` | `random`, `seed`, `randint`, `randrange`, `uniform`, `getrandbits` |
| `Lib::sys` | `arg`, `argc`, `chdir`, `clear`, `cmd`, `cwd`, `exists`, `exit`, `getenv`, `hostname`, `is_dir`, `mkdir`, `os`, `pid`, `rm`, `setenv`, `unsetenv` |
| `Lib::time` | `NowSeconds`, `NowMs`, `Sleep` |
| `Lib::zgx` | `version`, `window`, `label`, `label_sized`, `set_label`, `hourglass`, `set_hourglass`, `button`, `poll`, `render`, `is_open`, `set_title`, `close`, `last_error` |
| `Lib::ncgame` | `display.{init,quit,clear,flip,set_title,last_error}`, `event.{poll,quit_requested,key_down,key_pressed,key_released,mouse_x,mouse_y,mouse_down}`, `key.K_*`, `draw.{rect,line,border}`, `surface.{load,blit,blit_clip,free}`, `time.{ticks,delay,clock_new,clock_tick}` |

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
