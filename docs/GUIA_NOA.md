# Noa: la guía completa

Noa es un lenguaje compilado, de tipado estático, pensado para que se vea qué hace tu programa: nada se importa solo, las variables son inmutables salvo que digas lo contrario y el compilador comprueba tipos, propiedad y bucles antes de generar el ejecutable.

Esta guía te lleva desde la instalación hasta el funcionamiento interno del compilador. Puedes leerla en orden o ir a la sección que necesites.

1. [Qué es Noa y qué no es](#1-qué-es-noa-y-qué-no-es)
2. [Por qué probar Noa](#2-por-qué-probar-noa)
3. [Instalación](#3-instalación)
4. [Tu primer programa](#4-tu-primer-programa)
5. [Tipos, variables y operadores](#5-tipos-variables-y-operadores)
6. [Control de flujo y bucles](#6-control-de-flujo-y-bucles)
7. [Funciones y contratos](#7-funciones-y-contratos)
8. [Datos propios: struct, enum y match](#8-datos-propios-struct-enum-y-match)
9. [Gestión de memoria](#9-gestión-de-memoria)
10. [Errores en ejecución](#10-errores-en-ejecución)
11. [Módulos e imports](#11-módulos-e-imports)
12. [Biblioteca estándar](#12-biblioteca-estándar)
13. [Usar código C](#13-usar-código-c)
14. [El compilador](#14-el-compilador)
15. [Proyectos y noa.toml](#15-proyectos-y-noatoml)
16. [Solución de problemas](#16-solución-de-problemas)
17. [Limitaciones conocidas](#17-limitaciones-conocidas)
18. [Noa escrito en Noa](#18-noa-escrito-en-noa)
19. [Glosario](#19-glosario)

## 1. Qué es Noa y qué no es

**Noa es:**

- Un lenguaje que se compila a un ejecutable nativo, a través de LLVM y Clang.
- De tipado estático: cada valor tiene un tipo conocido al compilar.
- Un proyecto experimental, con el compilador escrito en Rust y la biblioteca en Noa y C.
- Un buen sitio para aprender cómo se construye un lenguaje: todas las fases se pueden inspeccionar.

**Noa no es:**

- Un lenguaje listo para producción.
- Un lenguaje con memoria automática: no hay recolector de basura.
- Un lenguaje con seguridad de memoria garantizada. `noaDO` detecta algunos errores, no todos.
- Un demostrador matemático. El verificador de bucles usa reglas sencillas.
- Un lenguaje orientado a objetos. No hay clases, métodos propios ni herencia.
- Un lenguaje con genéricos, hilos o gestor de paquetes.

## 2. Por qué probar Noa

- **Lo que se usa, se importa.** Ni siquiera `print` existe sin `import Lib::print;`.
- **Inmutable por defecto.** `var` no cambia; `var mut` sí. Al leer el código sabes qué puede variar.
- **Fallos con mensaje.** El desbordamiento en sumas, restas, multiplicaciones y negaciones de enteros, y la división por cero, detienen el programa en lugar de dar un número falso.
- **Bucles vigilados.** El compilador rechaza un `while` cuyo contador no avanza como espera.
- **Puedes ver el proceso.** Con `--emit-nc` y `--emit-ll` miras cada representación intermedia.
- **Interopera con C** mediante `extern "C"`.
- **En español**: documentación y diagnósticos.

**Cuándo elegir otro lenguaje:** si necesitas fiabilidad en producción, un ecosistema de bibliotecas, concurrencia o seguridad de memoria estricta, hoy te conviene Rust, Go, C o Python. Noa es para experimentar, aprender y ayudar a darle forma.

## 3. Instalación

Necesitas:

| Requisito | Para qué |
|---|---|
| Rust y Cargo estables y recientes | Compilar el compilador (`Cargo.lock` usa la versión 4) |
| Clang | Generar el ejecutable final |
| SDL2 y SDL2_ttf (desarrollo) | Solo para `Lib::zgx` (ventanas); las pruebas completas también los usan |

Desde la raíz del repositorio:

```sh
cargo build
./target/debug/noac help
```

`noac` es el comando principal; `noa` es un alias. Para comprobar la instalación:

```sh
cargo test
python3 tests/security_memory.py
```

La biblioteca estándar vive en `lib/`.

## 4. Tu primer programa

Crea `hola.noa`:

```noa
import Lib::print;

fn main() {
    print("Hola, Noa!\n");
}
```

Compila y ejecuta:

```sh
./target/debug/noac run hola.noa
```

- `import Lib::print;` carga la función `print`.
- `fn main()` es el punto de entrada.
- Cada sentencia termina en `;`. Los bloques van entre `{ }`.
- Comentarios: `// una línea` y `/* varias */`.

## 5. Tipos, variables y operadores

| Tipo | Contenido |
|---|---|
| `i64` (e `int`) | Entero con signo de 64 bits; es el de los literales por defecto |
| `i32` | Entero con signo de 32 bits |
| `u32`, `u64` | Enteros sin signo |
| `float` | Número con decimales |
| `bool` | `true` o `false` |
| `string` | Texto; también se usa como manejador de listas, diccionarios y JSON |

```noa
import Lib::print;
import Lib::Str;

fn main() {
    var nombre: string = "Ada";
    var edad = 37;
    var mut puntos: i64 = 0;
    puntos = puntos + 10;
    var pequeno: i32 = 5;
    var grande: i64 = pequeno as i64;

    print(nombre, ": ");
    print(Str(edad), " años, ");
    print(Str(puntos), " puntos, ");
    print(Str(grande), "\n");
}
```

`print` acepta cualquier cantidad de `string`, enteros, `float` y `bool`; los
concatena sin añadir separadores ni salto de línea. Usa `Str` cuando necesites
guardar o reutilizar la representación textual de un valor.

**Operadores:**

- Aritméticos: `+ - * / %`, con operandos del mismo tipo.
- Comparación: `== != < <= > >=`. En textos, `==` compara el contenido.
- Lógicos: `and`, `or`, `not`. `and` y `or` hacen cortocircuito: el lado derecho solo se evalúa si hace falta.
- Conversión: `valor as tipo`. Puede perder información al reducir el tamaño.

## 6. Control de flujo y bucles

```noa
import Lib::print;
import Lib::Str;

fn main() {
    var nota: i64 = 7;
    if nota >= 9 {
        print("sobresaliente\n");
    } elif nota >= 5 {
        print("aprobado\n");
    } else {
        print("suspenso\n");
    }

    // De 0 a 4: el final no se incluye
    for i in 0..5 {
        if i == 1 { continue; }
        if i == 4 { break; }
        print(Str(i));
    }
    print("\n");

    var mut n: i64 = 3;
    while n > 0 {
        print(Str(n));
        n = n - 1;
    }
    print("\n");
}
```

### Reglas del verificador de bucles

Un `while` se acepta si tiene esta forma:

- La condición compara un contador con una variable o un número: `<`, `<=`, `>` o `>=`.
- El cuerpo actualiza el contador **una sola vez**, con `+ 1` si sube o `- 1` si baja.
- El límite no cambia dentro del bucle.
- No hay un `continue` antes de la actualización.

Si necesitas otra forma de recorrido, usa `for` con un límite y sal con `break`:

```noa
import Lib::print;
import Lib::Str;

fn main() {
    var mut x: i64 = 40;
    for paso in 0..100 {
        if x == 1 { break; }
        if x % 2 == 0 {
            x = x / 2;
        } else {
            x = x * 3 + 1;
        }
    }
    print(Str(x), "\n");
}
```

`for` solo recorre rangos de enteros; no recorre listas directamente.

## 7. Funciones y contratos

```noa
import Lib::print;
import Lib::Str;

fn dividir(a: i64, b: i64) -> i64
    req b != 0;
{
    return a / b;
}

fn main() {
    print(Str(dividir(20, 4)), "\n");
}
```

- Los parámetros llevan tipo. El retorno se indica con `-> tipo`.
- `req condición;` es una precondición. Se comprueba **al ejecutar**; si no se cumple, el programa se detiene con `req failed`.
- `post` se reconoce en la sintaxis, pero todavía no genera código y el compilador lo rechaza.
- `assert condición;` detiene el programa si la condición es falsa (hoy el mensaje dice también `req failed`).
- `panic "motivo";` muestra el motivo y detiene el programa.

## 8. Datos propios: struct, enum y match

### struct

```noa
import Lib::print;
import Lib::Str;

struct Punto {
    x: i64,
    y: i64
}

fn suma(p: Punto) -> i64 {
    return p.x + p.y;
}

fn main() {
    var mut p: Punto = Punto { x: 3, y: 4 };
    p.x = 10;
    print(Str(suma(p)), "\n");
}
```

Para cambiar un campo, la variable debe ser `mut`. Un `struct` no puede contenerse a sí mismo: para árboles, guarda los nodos en una lista y enlázalos por índice.

### enum y match

```noa
import Lib::print;
import Lib::Str;

enum Token {
    Numero(i64),
    Nombre(string),
    Fin
}

fn mostrar(t: Token) {
    match t {
        Token::Numero(n) => print("numero ", Str(n)),
        Token::Nombre(s) => print("nombre ", s),
        Token::Fin => print("fin")
    }
    print("\n");
}

fn main() {
    mostrar(Token::Numero(42));
    mostrar(Token::Nombre("noa"));
    mostrar(Token::Fin);
}
```

`match` debe cubrir todas las variantes o incluir `_`. Cada rama es **una expresión**; si necesitas varios pasos, llama a una función.

## 9. Gestión de memoria

Noa no tiene recolector de basura. Tú liberas lo que reservas.

### Qué hay que liberar

| Origen | Cómo se libera |
|---|---|
| Textos escritos en el código (`"hola"`) | **No se liberan** |
| `Str` de un número, `concat`, `substr` y otras funciones que crean texto | `free(texto)` |
| `Lib::list` | `list_destroy(lista)` |
| `Lib::dict` | `dict_destroy(dic)` |
| `Lib::json` | `json_free(raiz)` |

```noa
import Lib::print;
import Lib::free;
import Lib::str;

fn main() {
    var saludo: string = concat("Hola, ", "mundo");
    print(saludo, "\n");
    free(saludo);
}
```

### Propiedad: own, borrow y bmut

Los parámetros pueden declarar qué hace la función con el valor:

| Modificador | Significado |
|---|---|
| `own` | La función se queda con el valor; no puedes volver a usarlo |
| `borrow` | Solo lo lee |
| `bmut` | Puede modificarlo |

```noa
import Lib::print;

fn mirar(borrow texto: string) {
    print(texto, "\n");
}

fn consumir(own texto: string) {
    print(texto, "\n");
}

fn main() {
    var dato: string = "Noa";
    mirar(dato);
    mirar(dato);
    consumir(dato);
    // consumir(dato);  <- error: 'dato' ya fue movida
}
```

`noaDO` es el comprobador de estas reglas. Detecta reutilizar un valor movido, usar o liberar de nuevo una variable tras `free`, y combinaciones de préstamo conflictivas en una llamada.

### Reglas que debes cumplir tú

El compilador **no** detecta estos casos:

1. **Guardar un texto no lo copia.** Un `struct`, un `enum`, una lista o un diccionario guardan una referencia. No hagas `free` del original mientras se use.
2. **Las listas y diccionarios no liberan su contenido.** Libera antes cada texto dinámico y después el contenedor.
3. **Pedir algo que no existe** (`list_get` fuera de rango, `dict_get` de una clave ausente) devuelve un puntero nulo. Comprueba antes con `list_size` o `dict_has`.
4. **Los hijos de un JSON** dejan de ser válidos al liberar la raíz.

## 10. Errores en ejecución

| Situación | Resultado |
|---|---|
| Desbordamiento al sumar, restar, multiplicar o negar enteros | `integer overflow` y parada |
| División o módulo por cero | `division by zero` y parada |
| `req` o `assert` incumplido | `req failed` y parada |
| `panic "motivo"` | El motivo y parada |
| Recursión demasiado profunda | El sistema cierra el programa (*segmentation fault*) |

El mensaje sale por la salida de error. Noa no tiene excepciones: para errores recuperables, devuelve un valor que los describa, por ejemplo un `struct` con un campo `error`.

```noa
import Lib::print;

struct Resultado {
    valor: i64,
    error: string
}

fn dividir(a: i64, b: i64) -> Resultado {
    if b == 0 {
        return Resultado { valor: 0, error: "no se puede dividir por cero" };
    }
    return Resultado { valor: a / b, error: "" };
}

fn main() {
    var r: Resultado = dividir(1, 0);
    var fallo: string = r.error;
    if fallo != "" {
        print(fallo, "\n");
    }
}
```

## 11. Módulos e imports

### Biblioteca

`import Lib::nombre;` carga un archivo o paquete de `lib/`. Los nombres importados se usan directamente (`upper(...)`) o calificados (`str.upper(...))`.

### Tus propios archivos

`import ruta::modulo;` carga `ruta/modulo.noa`, relativo al archivo que hace el import. También admite un solo segmento: `import util;` carga `util.noa` al lado. Los ciclos se rechazan y las rutas no pueden salir del proyecto.

```text
proyecto/
├── main.noa
└── util.noa
```

`util.noa`:

```noa-modulo
fn doble(x: i64) -> i64 {
    return x * 2;
}
```

`main.noa`:

```noa-principal
import util;
import Lib::print;
import Lib::Str;

fn main() {
    print(Str(doble(21)), "\n");
}
```

Las declaraciones de todos los módulos comparten un mismo espacio de nombres.

## 12. Biblioteca estándar

### Funciones básicas

| Import | Firmas |
|---|---|
| `Lib::print` | `print(...)`: cualquier cantidad de `string`, enteros, `float` y `bool` |
| `Lib::Str` | `Str(x) -> string`, con `x` de tipo `string`, `i32`, `i64`, `u32`, `u64`, `float` o `bool` |
| `Lib::Int` | `Int(x) -> i64`, desde `string`, `float` o `bool` |
| `Lib::Float` | `Float(x) -> float`, desde `string`, `i64` o `bool` |
| `Lib::Bool` | `Bool(x) -> bool`, desde `string`, `i64` o `float` |
| `Lib::len` | `len(string) -> i64`, en bytes |
| `Lib::abs` | `abs(i64)`, `abs(float)` |
| `Lib::min`, `Lib::max` | dos `i64` o dos `float` |
| `Lib::free` | `free(string)` |

`print` concatena los argumentos sin separadores ni salto de línea
automático. Admite valores primitivos; no admite structs ni enums.

```noa
print("edad=", 28, ", activo=", true, "\n");
```

### Lib::str

`trim(t)`, `upper(t)`, `lower(t)`, `reverse(t)`, `concat(a, b)`, `substr(t, inicio, cantidad)`, `repeat(t, veces)`, `replace(t, buscar, nuevo)`, `contains(t, parte)`, `starts_with(t, prefijo)`, `ends_with(t, sufijo)`, `index_of(t, parte)`, `ord(t, i)`. Las posiciones cuentan bytes, así que `ñ` o `á` ocupan dos.

```noa
import Lib::print;
import Lib::str;

fn main() {
    print(upper("noa"), "\n");
    print(replace("a-b-c", "-", "+"), "\n");
}
```

### Lib::math

`sqrt`, `pow(base, exp)`, `floor`, `ceil`, `round`, `clamp(v, min, max)`, `pi()`, `e()`, `sin`, `cos`, `tan`.

```noa
import Lib::print;
import Lib::Str;
import Lib::math;

fn main() {
    print(Str(sqrt(16.0)), "\n");
    print(Str(pow(2.0, 10.0)), "\n");
}
```

### Lib::list

Lista dinámica de textos: `list_new()`, `list_push(l, t)`, `list_get(l, i)`, `list_set(l, i, t)`, `list_size(l)`, `list_destroy(l)`. También: `new`, `push`, `get`, `set`, `size`, `destroy`.

```noa
import Lib::print;
import Lib::list;

fn main() {
    var frutas: string = list_new();
    list_push(frutas, "pera");
    list_push(frutas, "uva");
    var total: i64 = list_size(frutas);
    for i in 0..total {
        var f: string = list_get(frutas, i);
        print(f, "\n");
    }
    list_destroy(frutas);
}
```

### Lib::dict

Claves y valores de texto: `dict_new()`, `dict_set(d, k, v)`, `dict_get(d, k)`, `dict_has(d, k)`, `dict_remove(d, k)`, `dict_size(d)`, `dict_destroy(d)`. La búsqueda es lineal.

```noa
import Lib::print;
import Lib::dict;

fn main() {
    var capitales: string = dict_new();
    dict_set(capitales, "España", "Madrid");
    if dict_has(capitales, "España") {
        var c: string = dict_get(capitales, "España");
        print(c, "\n");
    }
    dict_destroy(capitales);
}
```

### Lib::json

`json_parse(texto)`, `json_type(n)`, `json_size(n)`, `json_at(n, i)`, `json_field(n, clave)`, `json_number(n)`, `json_bool(n)`, `json_string(n)`, `json_stringify(n)`, `json_free(raiz)`.

```noa
import Lib::print;
import Lib::Str;
import Lib::json;

fn main() {
    var doc: string = json_parse("{\"version\": 1}");
    var campo: string = json_field(doc, "version");
    print(Str(json_number(campo)), "\n");
    json_free(doc);
}
```

### Lib::io

`read_line()`, `input(mensaje)`, `read_text(ruta)`, `write_text(ruta, contenido)`.

```noa
import Lib::print;
import Lib::io;

fn main() {
    write_text("nota.txt", "guardado desde Noa");
    var contenido: string = read_text("nota.txt");
    print(contenido, "\n");
}
```

### Lib::sys

- Argumentos y proceso: `argc()`, `arg(i)`, `exit(codigo)`, `pid()`.
- Entorno: `getenv`, `setenv`, `unsetenv`, `os()`, `hostname()`.
- Archivos: `exists`, `is_dir`, `mkdir`, `rm`, `cwd`, `chdir`.
- Comandos: `cmd(texto)`. Ejecuta en la terminal del sistema: **nunca le pases texto de un usuario sin validar**.

```noa
import Lib::print;
import Lib::sys;

fn main() {
    print("Sistema: ", os());
    print("\n");
}
```

### Lib::time

`NowSeconds()`, `NowMs()`, `Sleep(milisegundos)`.

```noa
import Lib::time;

fn main() {
    var inicio: i64 = NowMs();
    Sleep(10);
    var fin: i64 = NowMs();
}
```

### Lib::zgx (ventanas)

Requiere SDL2 y SDL2_ttf. Funciones: `window`, `label`, `label_sized`, `set_label`, `button`, `hourglass`, `set_hourglass`, `poll`, `render`, `is_open`, `set_title`, `close`, `last_error`, `version`.

`poll` devuelve `0` si no pasó nada, `-1` al cerrar y el identificador del botón pulsado. Un bucle de eventos no cumple las reglas del verificador, así que hoy estos programas se compilan con `--no-verify`.

## 13. Usar código C

`suma.c`:

```c
long long suma_c(long long a, long long b) { return a + b; }
```

`main.noa`:

```noa-ffi
import Lib::print;
import Lib::Str;

extern "C" fn suma_c(a: i64, b: i64) -> i64;

fn main() {
    print(Str(suma_c(2, 3)), "\n");
}
```

```sh
noac build main.noa --link suma.c -o programa
```

Para bibliotecas del sistema usa `-l nombre` y `-L ruta`. El compilador no puede comprobar que tu declaración coincida con el código C: revisa los tipos con cuidado.

## 14. El compilador

### Las fases

```text
archivo.noa
   │  1. Lexer        separa el texto en tokens
   │  2. Parser       construye el árbol del programa (AST)
   │  3. Imports      reúne tus módulos y la biblioteca
   │  4. Semántica    comprueba nombres y tipos
   │  5. noaDO        comprueba propiedad y préstamos
   │  6. Verificador  revisa bucles
   │  7. NC           genera Noa Core, representación intermedia
   │  8. LLVM IR      genera el código de bajo nivel
   ▼  9. Clang        optimiza, enlaza y crea el ejecutable
ejecutable nativo
```

### Comandos

```text
noac run archivo.noa [opciones] [-- argumentos]
noac build archivo.noa [opciones]
noac nc archivo.nc [opciones]
noac help
```

| Opción | Efecto |
|---|---|
| `-o RUTA` | Nombre del ejecutable |
| `-O0` a `-O3` | Nivel de optimización |
| `--emit-nc RUTA`, `--emit-ll RUTA` | Guarda las representaciones intermedias |
| `--keep-temps` | Conserva los intermedios |
| `--ll-only` | Solo escribe el `.ll`, sin enlazar (solo `.nc`) |
| `--config RUTA` | Usa un `noa.toml` concreto |
| `--link`, `-l`, `-L` | Enlaza código o bibliotecas |
| `--no-verify`, `--no-naodo`, `--no-sema` | Desactiva comprobaciones |
| `--force` | Continúa aunque falle una verificación |

Las opciones que desactivan comprobaciones sirven para investigar. Un programa compilado con ellas puede fallar de formas que el compilador habría evitado.

Los archivos `.nc` (la IR textual de Noa Core) se compilan directamente
sin pasar por las fases 1–6: `noac nc prog.nc` o `noac prog.nc`. El
formato se describe en [`wiki/arquitectura/nc-directo.md`](wiki/arquitectura/nc-directo.md).

## 15. Proyectos y noa.toml

El compilador busca `noa.toml` desde la carpeta del archivo hacia arriba.

```toml
[build]
target_dir = "target"
output = "bin/aplicacion"
opt = 2

[dependencies.libm]
name = "libm"
version = "*"
link = "m"
```

`version` es informativo: Noa no descarga dependencias. Sin manifiesto, la salida va a `./target`. En `[build]` también admiten `emit_nc`, `emit_ll`, `keep_temps` y `ll_only` (equivale a `--ll-only`); los flags de la CLI mandan sobre el manifiesto.

## 16. Solución de problemas

| Síntoma | Qué revisar |
|---|---|
| `Función '...' no definida` | ¿Falta el `import`? |
| `Variable inmutable` | Declárala con `var mut` |
| `Asignación incompatible` | Los dos lados deben tener el mismo tipo; usa `as` |
| `ya fue movida/liberada` | Se usó tras pasarla como `own` o tras `free` |
| `No se pudo demostrar ... la terminación` | Ajusta el bucle a las reglas o usa `for` |
| `no se pueden inferir tipos` | Guarda el resultado en una variable con tipo explícito |
| No encuentra `clang` | Instálalo y añádelo al `PATH` |
| `failed to parse lock file` | Actualiza Rust y Cargo |

## 17. Limitaciones conocidas

- La memoria es manual y el análisis de propiedad es parcial (sección 9).
- Listas, diccionarios y JSON se declaran como `string`; el compilador no distingue unos de otros.
- Sin genéricos, clases, métodos propios, cierres ni concurrencia.
- Los elementos de listas y diccionarios son solo texto.
- `match` admite una expresión por rama.
- Los `post` no están implementados.
- El verificador de bucles solo admite contadores simples.
- No hay tipos recursivos.
- La recursión profunda agota la pila.

## 18. Noa escrito en Noa

En `noa/src/` hay un primer lexer y un parser de expresiones escritos en Noa (números, textos, identificadores, booleanos, paréntesis y `+ - * / %`). Una prueba compara los tokens de ese lexer con los del lexer en Rust sobre sus propios archivos.

Es el primer paso, no *self-hosting*: faltan las sentencias, la comprobación de tipos y la generación de código. El compilador real sigue siendo el de Rust.

## 19. Glosario

| Término | Significado |
|---|---|
| AST | Árbol que representa la estructura del programa |
| Token | Unidad mínima del texto: una palabra, un número, un símbolo |
| NC | *Noa Core*, la representación intermedia de Noa |
| LLVM IR | Código intermedio que Clang convierte en código máquina |
| noaDO | Comprobador de propiedad y préstamos |
| FFI | Llamar desde un lenguaje a funciones de otro |
| Self-hosting | Que el compilador de un lenguaje esté escrito en ese lenguaje |

---

¿Encontraste un fallo? Reduce el programa al mínimo que lo reproduce y anota el comando, el mensaje y lo que esperabas. Ese informe es la mejor contribución que puedes hacer hoy.
