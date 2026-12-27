# Parseo, lectura y propiedad de árboles JSON

[⬅️](./README.md "Volver al índice de Lib::json")

> Resumen: el parser produce un handle opaco; los accesores devuelven nodos del
> árbol y `json_free` libera recursivamente la raíz.

## API

| Operación | Firma corta / firma con prefijo | Resultado |
|---|---|---|
| Parsear | `parse(text: string)` / `json_parse(text: string)` -> `string` | Analiza JSON y devuelve la raíz opaca. |
| Tipo | `type_of(node: string)` / `json_type(node: string)` -> `i64` | Devuelve el código de tipo. |
| Tamaño | `size(node: string)` / `json_size(node: string)` -> `i64` | Cuenta elementos de array u objeto. |
| Índice | `at(node: string, index: i64)` / `json_at(...)` -> `string` | Accede a una posición de array. |
| Campo | `field(node: string, key: string)` / `json_field(...)` -> `string` | Busca una propiedad de objeto. |
| Número | `number(node: string)` / `json_number(...)` -> `float` | Lee el valor numérico. |
| Booleano | `as_bool(node: string)` / `json_bool(...)` -> `bool` | Lee el valor booleano. |
| Texto | `as_string(node: string)` / `json_string(...)` -> `string` | Lee el contenido de una cadena. |
| Serializar | `stringify(node: string)` / `json_stringify(...)` -> `string` | Crea una cadena JSON nueva. |
| Liberar árbol | `free(node: string)` / `json_free(...)` | Libera el árbol recursivamente. |

```noa
import Lib::json;
import Lib::print;
import Lib::free;

fn main() {
    var root: string = json_parse("{\"version\": 1}");
    var version: string = json_field(root, "version");
    print(json_number(version), "\n");
    json_free(root);
}
```

El código de tipo es `0` null, `1` booleano, `2` número, `3` cadena, `4` array
y `5` objeto. Un handle nulo produce `-1` en `json_type`. `json_size` solo
cuenta arrays y objetos; en otros tipos devuelve `-1`.

Los valores que devuelven `json_at` y `json_field` pertenecen al árbol raíz:
úsalos antes de liberar la raíz y no los liberes individualmente. `json_free`
recorre y destruye todos los nodos y cadenas descendientes.

## Errores y memoria

- JSON inválido produce un handle nulo; no hay mensaje ni código de error
  separado.
- Un índice fuera de rango o una propiedad ausente produce nulo.
- `json_number`, `json_bool` y `json_string` no notifican un tipo incorrecto:
  retornan `0.0`, `false` o nulo, respectivamente. Comprueba `json_type` antes.
- `json_stringify` crea un búfer independiente; libéralo con `Lib::free`.
  No pases ese búfer a `json_free`, que espera un handle de árbol.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`mod.noa`](../../../../lib/json/mod.noa#L12), [`_json.c`](../../../../lib/json/_json.c#L1)
- Memoria de C: [Lib::free](../free/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
