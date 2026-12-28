# Referencia de Noa

Referencia completa de la sintaxis y las construcciones del lenguaje tal
como están implementadas hoy. Para instalación y uso, ve a
[GUIAS.md](GUIAS.md); para límites, a [LIMITACIONES.md](LIMITACIONES.md).

## Programa

Un archivo fuente lleva la extensión `.noa`. Contiene imports y
declaraciones. El punto de entrada convencional es `main`:

```noa
import Lib::print;

fn main() {
    print("Hola, Noa!\n");
}
```

Las sentencias terminan en `;`. Los bloques de `if`, `while`, `for`,
`match` y funciones cierran con `}` sin `;` final. Comentarios: `//` de
línea y `/* ... */` de bloque.

## Funciones

```noa
fn duplicar(valor: i64) -> i64 {
    return valor * 2;
}

pub fn visible(valor: i64) -> i64 {
    return valor;
}
```

- `fn` declara una función; `pub fn` la hace visible fuera del archivo
  (necesario en `lib/`).
- El tipo de retorno va tras `->`; si no hay `->`, la función no retorna
  valor. `return` es obligatorio en los caminos que producen valor.
- Las firmas se resuelven por tipos estáticos (sobrecarga por variantes,
  ver [Imports y familias](#imports-y-familias)).

### Parámetros y modificadores de memoria

```noa
fn consumir(own dato: i64) { }
fn consultar(borrow dato: i64) { }
fn actualizar(bmut dato: i64) { }
```

- `own` — el argumento expresa transferencia de propiedad.
- `borrow` — préstamo de solo lectura.
- `bmut` — préstamo mutable (el parámetro puede modificarse en el cuerpo).

El analizador noaDO vigila estos modificadores; su cobertura es parcial
(ver [LIMITACIONES.md](LIMITACIONES.md)).

## Tipos

| Tipo | Descripción |
|---|---|
| `i64` | Entero con signo de 64 bits (por omisión para literales enteros; `int` es un alias). |
| `i32` | Entero con signo de 32 bits. |
| `u32` | Entero sin signo de 32 bits. |
| `u64` | Entero sin signo de 64 bits. |
| `float` | Coma flotante (doble precisión). |
| `bool` | `true` / `false`. |
| `string` | Cadena de texto inmutable; también maneja opacos de la librería. |
| `struct` | Tipo compuesto con campos con nombre. |
| `enum` | Variante con nombre, con payload opcional posicional. |
| personalizado | Nombres declarados por el usuario (`struct`/`enum`). |

```noa
struct Punto { x: i64, y: i64 }

enum Resultado { Valor(i64), Codigo(i32), Vacio }

fn usar() {
    var p: Punto = Punto { x: 1, y: 2 };
    var r: Resultado = Resultado::Valor(10);
}
```

Los payloads de `enum` admiten tipos numéricos, `bool` y `string`;
payloads compuestos aún no. Los structs y enums funcionan en parámetros y
retornos de funciones Noa; la interoperabilidad con `extern "C"` de tipos
compuestos no está garantizada.

## Variables

```noa
var contador: i64 = 0;
var mut total: i64 = 0;
total = total + contador;
var texto = "sin anotar tipo";   // el tipo se infiere del inicializador
```

- `var` declara; `var mut` permite reasignar.
- El tipo puede omitirse si hay inicializador.
- Los nombres locales deben ser únicos dentro de la función; el sombreado
  de una variable exterior en un bloque anidado está limitado por noaDO.

Las constantes de módulo usan `const`, requieren tipo y un literal evaluable
en compilación:

```noa
pub const LIMITE: i64 = 100;
```

Las constantes importadas se sustituyen durante la compilación; no generan
variables globales en LLVM.

## Operadores

| Categoría | Operadores |
|---|---|
| Aritméticos | `+` `-` `*` `/` `%` |
| Comparación | `==` `!=` `<` `<=` `>` `>=` |
| Lógicos | `and` `or` `not` |
| Membresía | `in` (soporte práctico limitado) |

El orden de evaluación se fija con paréntesis. La división entera entre
cero y el desbordamiento de enteros disparan comprobaciones en ejecución.
`and`/`or` evaluación en cortocircuito.

### Conversiones

Dos formas:

- **Constructoras de la biblioteca** (`Str`, `Int`, `Float`, `Bool`):
  convierten entre tipos de distinto significado (número ↔ texto). Se
  importan como cualquier otra función:
```noa
import Lib::Str; import Lib::Int; import Lib::Float; import Lib::Bool;

var s: string = Str(42);        // i64 → string
var n: i64 = Int("42");         // string → i64
var f: float = Float(1);        // i64 → float
var b: bool = Bool(0);          // i64 → bool
```

La familia `Str` tiene variantes por tipo de argumento (`Str_i64.noa`,
`Str_float.noa`, …); la variante se elige por los tipos estáticos.
`Str(i64)` y `Str(float)` reservan memoria con `malloc`: libérala con
`free` cuando ya no haga falta (ver [Recursos](#recursos-y-manejo-opaco)).

- **Casteo con `as`**: `valor as tipo` reinterpreta el tamaño
  (`var grande: i64 = pequeno as i64;`); puede perder información al
  reducir el tipo.

## Control de flujo

### Condiciones

```noa
if condicion {
    // ...
} elif otra {
    // ...
} else {
    // ...
}
```

Las condiciones deben ser booleanas. `elif` prueba alternativas en orden.

### Bucles

```noa
var mut i: i64 = 0;
while i < 10 {
    i = i + 1;
    if i == 5 { continue; }
    if i == 8 { break; }
}

for indice in 0..10 {           // extremo superior exclusivo
    // ...
}
```

- `while` exige que el bucle sea terminante (el verificador analiza los
  contadores); `break`/`continue` se admiten.
- `for nombre in inicio..fin` recorre rangos enteros del mismo tipo.
  La iteración sobre colecciones no está implementada.

### match

```noa
fn mostrar(resultado: Resultado) {
    match resultado {
        Resultado::Valor(numero) => print(Str(numero)),
        Resultado::Codigo(codigo) => print(Str(codigo)),
        Resultado::Vacio => print("sin valor")
    }
}
```

`match` sobre un enum debe cubrir todas las variantes o incluir `any`. Las
variables del patrón quedan disponibles solo en su brazo. Los payloads
admiten tipos numéricos, `bool` y `string`. También se admiten patrones
literales `string`, `bool` y numéricos con signo; los rangos numéricos
incluyen el inicio y excluyen el final (`inicio..fin`). Para tipos no enum
se requiere un brazo final `any` o un binding identificador.

### Aserciones y fallo

```noa
assert contador >= 0;      // termina el programa si es false
panic "estado imposible";  // muestra el motivo (por stderr) y termina
```

## Contratos

```noa
fn dividir(a: i64, b: i64) -> i64
    req b != 0;
{
    return a / b;
}
```

- `req` declara una precondición booleana; se comprueba en ejecución y el
  programa se detiene si falla.
- `post` está en la gramática pero no está implementado: una función que
  lo use es rechazada. El verificador matemático no demuestra propiedades
  generales.

## Cadenas y f-strings

```noa
var nombre: string = "Noa";
var saludo: string = f"Hola {nombre}!\n";
```

Escapes soportados en cadenas: `\"`, `\\`, `\n`, `\r`, `\t`. Las f-strings
(`f"..."`) interpolan expresiones entre llaves y se componen con
concatenación. El compilador resuelve automáticamente las conversiones
mediante `Str` y la concatenación mediante `str.concat`; no hace falta
importar estos helpers.

## Imports y módulos

### Archivos locales

```noa
import ruta::modulo;     // resuelve ruta/modulo.noa relativo al importador
import util;             // un solo segmento: util.noa al lado del importador
```

Los imports locales se aplanan al programa; los ciclos y las rutas que
escapan del directorio del proyecto se rechazan.

### Biblioteca `Lib::`

```noa
import Lib::print;            // raíz: lib/print.noa
import Lib::list::list_push;  // paquete: lib/list/list_push.noa
import Lib::sys;              // paquete completo: lib/sys/mod.noa
```

- Solo se admiten imports completos (`import Lib::...;`); no hay imports
  selectivos.
- Un paquete es una carpeta de `lib/` con `mod.noa` de entrada; todo lo
  que el `mod.noa` importa queda re-exportado.
- Las llamadas importadas pueden calificar varios niveles de módulos, por
  ejemplo `ncgame.display.init(...)`; las constantes públicas también se
  consultan con rutas como `ncgame.key.K_UP`.
- Nada se inyecta implícitamente: si usas `print`, impórtalo.

### Familias (sobrecarga por tipos)

`Str.noa`, `Str_i64.noa`, `Str_float.noa`, … declaran todas
`pub fn Str(...)`; la variante se elige por los tipos estáticos de los
argumentos, incluso en llamadas anidadas. Las firmas duplicadas con
tipos idénticos entre unidades son un error.

### Visibilidad

Las `pub fn` son llamables desde el programa; los helpers privados de un
archivo de `lib/` no lo son (error: función privada de la librería).

## Recursos y manejo opaco

`list`, `dict` y `json` devuelven valores `string` que representan
recursos nativos:

```noa
import Lib::list; import Lib::free;

var l: string = list::new();
list::push(l, "uno");
print(list::get(l, 0));
list::destroy(l);          // libera el recurso
```

- `list_destroy`, `dict_destroy`, `json_free` liberan el recurso; en
  `json` libera solo la raíz.
- Las cadenas de `Str(...)`, `concat`, `json_string`, … ocupan memoria
  `malloc`; se liberan con `free`.
- No dupliques la liberación; el manejo de vida es específico de cada
  paquete y no equivale a tipos de propiedad de primera clase.

## FFI: funciones C

```noa
extern "C" fn cos(valor: float) -> float;

fn main() {
    var cero: float = cos(0.0);
}
```

La firma externa debe coincidir exactamente con la implementación. El
enlace se resuelve con `--link`, `--link-lib` o `noa.toml` (ver
[GUIAS.md](GUIAS.md)); los paquetes de `lib/` enlazan solos sus `.c`.

Para exportar una función desde un target `[lib]` del manifiesto, escribe su
definición con `pub extern "C" fn nombre(...) { ... }`. El consumidor Noa la
declara con `extern "C" fn nombre(...);`; `noa build` enlaza automáticamente
los bins del mismo proyecto contra la biblioteca generada. Actualmente se
generan `.a` y `.so` en Linux.
