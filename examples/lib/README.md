# Ejemplos de bibliotecas

Cada `main.noa` se puede ejecutar desde la raíz del repositorio con
`./target/debug/noac run <ruta>`.

| Biblioteca | Ejemplo | Uso mostrado |
|---|---|---|
| Funciones raíz (`Bool`, `Float`, `Int`, `Str`, `abs`, `free`, `len`, `max`, `min`, `print`) | [core](core/main.noa) | Conversiones, utilidades y liberación de una cadena dinámica |
| `Lib::str` | [str](str/main.noa) | Transformar, concatenar y buscar texto |
| `Lib::math` y `Lib::math::trig` | [math](math/main.noa) | Raíz, potencia, constantes y trigonometría |
| `Lib::list` | [list](list/main.noa) | Crear, añadir, leer y destruir una lista |
| `Lib::dict` | [dict](dict/main.noa) | Crear, consultar y destruir un diccionario |
| `Lib::random` | [random](random/main.noa) | Semilla, entero aleatorio y real |
| `Lib::json` | [json](json/main.noa) | Parsear, leer un campo y liberar un árbol |
| `Lib::crypto` | [crypto](crypto/main.noa) | SHA-256 y comparación de digest |
| `Lib::env` | [env](env/main.noa) | Parsear configuración `CLAVE=VALOR` |
| `Lib::io` | [io](io/main.noa) | Leer una línea con prompt |
| `Lib::url` | [url](url/main.noa) | Ruta, query string y decodificación |
| `Lib::net` | [net](net/main.noa) | Conectar a un puerto local y consultar errores |
| `Lib::http` | [http](http/main.noa) | Analizar una petición y formar una respuesta |
| `Lib::sys` | [sys](sys/main.noa) | Consultar cwd, SO y PID |
| `Lib::time` | [time](time/main.noa) | Medir una espera en milisegundos |
| `Lib::ncgame` | [ncgame](ncgame/main.noa) | Ventana SDL2, dibujo y presentación |
| `Lib::zgx` | [zgx](zgx/main.noa) | Ventana SDL2, etiqueta y renderizado |

Los ejemplos `io` y `zgx` interactúan con la persona que los ejecuta. `net`
solo intenta conectar a `127.0.0.1:8080`. `ncgame` y `zgx` necesitan una
sesión gráfica; sus dependencias nativas se describen en
[GUIAS.md](../../docs/GUIAS.md).
