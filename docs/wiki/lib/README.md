# Bibliotecas estándar de Noa

[⬅️](../README.md "Volver a la wiki")

Índice de la biblioteca estándar ubicada en `lib/`. Cada carpeta documenta un
módulo importable, sus funciones, ejemplos, representación interna y límites.
Los enlaces con nombres de función llevan a artículos temáticos; cada artículo
tiene una flecha emoji enlazada para regresar a su índice.

## Módulos individuales

| Biblioteca | Qué contiene |
|---|---|
| [Bool](Bool/README.md) | Conversión a booleano |
| [Float](Float/README.md) | Conversión a coma flotante |
| [Int](Int/README.md) | Conversión a entero con signo |
| [Str](Str/README.md) | Conversión de valores a texto |
| [abs](abs/README.md) | Valor absoluto para enteros y flotantes |
| [free](free/README.md) | Liberación de memoria compatible con C |
| [len](len/README.md) | Longitud de cadenas en bytes |
| [max](max/README.md) | Máximo de dos valores |
| [min](min/README.md) | Mínimo de dos valores |
| [print](print/README.md) | Impresión concatenada de primitivos |

## Paquetes

| Biblioteca | Qué contiene |
|---|---|
| [crypto](crypto/README.md) | Aleatoriedad, hashes, HMAC y cifrado autenticado con OpenSSL |
| [dict](dict/README.md) | Diccionario de claves y valores `string` |
| [env](env/README.md) | Parser sencillo de archivos de configuración `CLAVE=VALOR` |
| [http](http/README.md) | Analizador básico de solicitudes y constructor de respuestas HTTP |
| [io](io/README.md) | Entrada de consola y archivos de texto |
| [json](json/README.md) | Análisis, acceso y serialización JSON |
| [list](list/README.md) | Lista dinámica de valores `string` |
| [math](math/README.md) | Funciones matemáticas y constantes |
| [math::trig](math/trig/README.md) | Seno, coseno y tangente |
| [net](net/README.md) | Sockets TCP POSIX para clientes y servidores |
| [ncgame](ncgame/README.md) | Ventana, eventos, dibujo, texturas y reloj para juegos 2D con SDL2 |
| [random](random/README.md) | Generador pseudoaleatorio compatible con Python `random` |
| [str](str/README.md) | Transformación, búsqueda y corte de cadenas |
| [sys](sys/README.md) | Sistema operativo, entorno, archivos y procesos |
| [time](time/README.md) | Reloj de pared y espera |
| [url](url/README.md) | Extracción de rutas/consultas y helpers de URL |
| [zgx](zgx/README.md) | Ventanas y controles gráficos con SDL |

## Convenciones de navegación

- Cada `README.md` es el índice de una biblioteca y enlaza sus artículos.
- Cada artículo empieza con `[⬅️]` enlazado al índice de su biblioteca; es el
  botón emoji de retorno, no una etiqueta de texto separada.
- Los enlaces entre páginas son relativos y funcionan en la vista Markdown de
  GitHub y VS Code. El emoji vuelve al índice de la biblioteca, no ejecuta
  historial de navegador (Markdown no permite una acción JavaScript portable).
- Para la sintaxis básica y ejemplos introductorios, consulta el [manual de
  bibliotecas](../../GUIA_NOA.md).

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
