# Transformaciones de cadenas

[⬅️](./README.md "Volver al índice de Lib::str")

> Resumen: las transformaciones construyen un nuevo búfer, excepto cuando la
> API devuelve un booleano o una posición.

## Funciones

| Firma | Comportamiento |
|---|---|
| `concat(left: string, right: string) -> string` | Concatena ambos textos. |
| `trim(text: string) -> string` | Quita espacios ASCII, tabuladores, CR y LF en los extremos. |
| `upper(text: string) -> string` | Convierte letras ASCII `a`–`z` a mayúscula. |
| `lower(text: string) -> string` | Convierte letras ASCII `A`–`Z` a minúscula. |
| `reverse(text: string) -> string` | Invierte los bytes del texto. |
| `repeat(text: string, times: i64) -> string` | Repite el texto `times` veces; valores no positivos producen vacío. |
| `replace(text: string, find: string, rep: string) -> string` | Reemplaza coincidencias no solapadas de izquierda a derecha. |

```noa
import Lib::str;
import Lib::print;
import Lib::free;

fn main() {
    var upper: string = str.upper(str.trim("  noa \n"));
    var repeated: string = str.repeat("na", 2);
    print(upper, " ", repeated, "\n");
    free(upper);
    free(repeated);
}
```

`replace` devuelve una copia del texto original si `find` está vacío. El
resultado de `concat`, `trim`, `upper`, `lower`, `reverse`, `repeat` y
`replace` se reserva dinámicamente; libera cada búfer con `Lib::free` cuando
ya no lo uses. La biblioteca no libera las cadenas de entrada.
Las entradas de `concat`, `trim`, `upper`, `lower`, `replace`,
`starts_with`, `ends_with`, `index_of` y `substr` se toman prestadas; la
llamada no consume la propiedad de las variables de entrada.

## Límites y advertencias

- `upper` y `lower` solo cambian letras ASCII; no aplican reglas Unicode.
- `reverse` invierte bytes, por lo que puede romper caracteres UTF-8 de varios
  bytes.
- `trim` reconoce exactamente byte espacio, tabulador, LF y CR; no elimina
  todos los espacios Unicode.
- No hay comprobación de overflow para el tamaño calculado en `repeat` o
  `replace`.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`concat.noa`](../../../../lib/str/concat.noa#L5), [`trim.noa`](../../../../lib/str/trim.noa#L5), [`replace.noa`](../../../../lib/str/replace.noa#L5)
- Búsqueda y corte: [artículo relacionado](busqueda-y-corte.md)
- Liberación: [Lib::free](../free/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
