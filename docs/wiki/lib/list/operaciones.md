# Operaciones con listas

[⬅️](./README.md "Volver al índice de Lib::list")

> Resumen: `Lib::list` ofrece una colección dinámica de punteros a cadenas,
> con lectura prestada y modificación controlada mediante `bmut`.

## API

| Función | Firma | Uso |
|---|---|---|
| Operación | Firma | Uso |
|---|---|---|
| Crear | `new() -> string` (`list_new() -> string`) | Crea la lista y devuelve el handle opaco. |
| Añadir | `push(bmut list: string, item: string)` (`list_push(...)`) | Añade un elemento al final. |
| Leer | `get(borrow list: string, index: i64) -> string` (`list_get(...)`) | Obtiene el elemento por índice. |
| Reemplazar | `set(bmut list: string, index: i64, item: string)` (`list_set(...)`) | Sustituye un elemento existente. |
| Contar | `size(borrow list: string) -> i64` (`list_size(...)`) | Devuelve la cantidad de elementos. |
| Destruir | `destroy(own list: string)` (`list_destroy(...)`) | Consume el handle y libera la estructura. |

```noa
import Lib::list;
import Lib::print;

fn main() {
    var mut values: string = list_new();
    list_push(values, "uno");
    list_push(values, "dos");
    print(list_get(values, 1), " (", list_size(values), ")\n");
    list_destroy(values);
}
```

Los índices empiezan en cero. La capacidad interna crece dinámicamente. El
handle es una cadena opaca: no es el contenido textual de la lista. La fachada
`mod.noa` ofrece los nombres cortos y los archivos `list_*.noa` ofrecen las
funciones con prefijo usadas en el ejemplo.

## Propiedad de elementos

La implementación C conserva los punteros `item`, no crea copias ni libera los
elementos al destruir la lista. Cada cadena guardada debe seguir siendo válida
mientras se use. Destruir la lista libera su vector interno y el handle, pero
no sus valores.

`get` devuelve el puntero almacenado. Un índice fuera de rango produce un
puntero nulo; `set` con índice fuera de rango no modifica la lista. El
llamador debe validar índices antes de usarlos como cadenas.

## Límites y advertencias

- La colección solo guarda `string`; no es genérica por tipo.
- No tiene inserción o borrado en posiciones intermedias.
- Después de `destroy`, no vuelvas a usar el handle.
- El C interno no valida un handle nulo o inválido.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`mod.noa`](../../../../lib/list/mod.noa#L8), [`_list.c`](../../../../lib/list/_list.c#L1)
- Diccionario: [Lib::dict](../dict/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
