# Acceso y ciclo de vida de diccionarios

[⬅️](./README.md "Volver al índice de Lib::dict")

> Resumen: `Lib::dict` asocia claves de texto con valores de texto y compara
> las claves por contenido.

## API

| Operación | Firma | Uso |
|---|---|---|
| Crear | `new() -> string` (`dict_new() -> string`) | Crea un diccionario vacío. |
| Insertar | `set(dict: string, key: string, value: string)` (`dict_set(...)`) | Inserta o reemplaza el valor de una clave. |
| Leer | `get(dict: string, key: string) -> string` (`dict_get(...)`) | Devuelve el valor o nulo si falta. |
| Consultar | `has(dict: string, key: string) -> bool` (`dict_has(...)`) | Comprueba si existe la clave. |
| Quitar | `remove(dict: string, key: string)` (`dict_remove(...)`) | Quita la clave si estaba presente. |
| Contar | `size(dict: string) -> i64` (`dict_size(...)`) | Cuenta las entradas. |
| Destruir | `destroy(dict: string)` (`dict_destroy(...)`) | Libera el handle y sus arreglos internos. |

```noa
import Lib::dict;
import Lib::print;

fn main() {
    var mut config: string = dict_new();
    dict_set(config, "modo", "seguro");
    if dict_has(config, "modo") {
        print(dict_get(config, "modo"), "\n");
    }
    dict_destroy(config);
}
```

    La fachada proporciona nombres cortos y los módulos `dict_*.noa` conservan
    los nombres con prefijo para compatibilidad con el API original.

La búsqueda usa `strcmp` y recorre las entradas en orden; el tamaño crece
dinámicamente. Al insertar una clave que ya existe, se reemplaza su puntero de
valor. `remove` compacta los arreglos, y quitar una clave inexistente no hace
nada.

## Propiedad de claves y valores

El diccionario almacena los punteros recibidos, sin duplicar ni liberar las
cadenas clave/valor. Deben seguir vivas mientras el diccionario las use.
`destroy` libera el handle y los arreglos `keys`/`vals`, pero no las cadenas
apuntadas por ellos. `get` devuelve un puntero almacenado; si la clave falta,
devuelve nulo.

## Límites y advertencias

- Las claves y los valores son `string`; no hay claves tipadas ni valores
  arbitrarios.
- Las operaciones no devuelven un estado de error para un handle inválido.
- No uses el handle después de `destroy`.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`mod.noa`](../../../../lib/dict/mod.noa#L9), [`_dict.c`](../../../../lib/dict/_dict.c#L1)
- Lista: [Lib::list](../list/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
