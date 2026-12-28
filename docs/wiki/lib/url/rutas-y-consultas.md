# Rutas, consultas y decodificación URL

[⬅️](./README.md "Volver al índice de Lib::url")

> Resumen: referencia para extraer componentes habituales de una URL y
> combinarlos en código Noa.

## Funciones

| Función | Comportamiento |
|---|---|
| `path_only(url)` | Devuelve la URL hasta el primer `?`. |
| `query_string(url)` | Devuelve lo que sigue a `?`, sin `?`; si falta, una cadena vacía. |
| `query_get(url, key)` | Devuelve el primer valor de la clave exacta o cadena vacía. |
| `join_path(base, segment)` | Une segmentos con una sola barra en el límite. |
| `decode(text)` | Convierte `+` a espacio y decodifica escapes comunes seleccionados. |

```noa
import Lib::url;
import Lib::free;

fn main() {
    var raw: string = "/buscar?q=hola%20noa&page=2";
    var route: string = url.path_only(raw);
    var query: string = url.query_get(raw, "q");
    free(route);
    free(query);
}
```

Todos los resultados son copias dinámicas, incluso si el resultado está
vacío; libera cada uno con `Lib::free`. Los argumentos se toman prestados.
`query_get` busca claves exactas delimitadas por `&` y `=`; devuelve el primer
valor si una clave se repite. Decodifica el valor después de separar los
pares, para que un `%26` codificado dentro del valor no divida el query.

## Límites

- `decode` no es un decoder completo `%HH`: soporta `+`, `%20`, `%2B`,
  `%2F`, `%3A`, `%3F`, `%26`, `%3D` y `%25`, con variantes hexadecimales
  minúsculas donde corresponde. Los demás escapes se conservan literalmente.
- No se decodifican nombres de claves, ni se parsean fragmentos `#`, URLs
  absolutas, normalización de `.`/`..` o rutas con reglas específicas del SO.
- `join_path` solo evita la doble barra en el punto de unión; no resuelve
  segmentos ni colapsa barras repetidas ya existentes.
- `Lib::url` no usa `Lib::dict`: las operaciones actuales no necesitan un
  mapa, y el query puede contener claves repetidas que se resuelven por orden.

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
