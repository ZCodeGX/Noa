# Búsqueda, posiciones y cortes

[⬅️](./README.md "Volver al índice de Lib::str")

> Resumen: las posiciones de `str` cuentan bytes UTF-8 y la búsqueda devuelve
> la primera coincidencia.

## Funciones

| Firma | Resultado |
|---|---|
| `contains(text: string, needle: string) -> bool` | Indica si `needle` aparece en `text`. |
| `index_of(text: string, needle: string) -> i64` | Posición de la primera coincidencia o `-1`. |
| `starts_with(text: string, prefix: string) -> bool` | Comprueba el prefijo. |
| `ends_with(text: string, suffix: string) -> bool` | Comprueba el sufijo. |
| `substr(text: string, start: i64, count: i64) -> string` | Copia hasta `count` bytes desde `start`. |
| `ord(text: string, index: i64) -> i64` | Devuelve el byte sin signo en `index`. |

```noa
import Lib::str;
import Lib::print;
import Lib::free;

fn main() {
    var position: i64 = str.index_of("casa", "sa");
    var part: string = str.substr("casa", 1, 2);
    print(position, " ", part, " ", str.starts_with("casa", "ca"), "\n");
    free(part);
}
```

`index_of` devuelve `0` cuando la aguja está vacía y `-1` cuando no la
encuentra. `contains` se define a partir de ese resultado. `substr` limita el
final a la longitud; un tamaño resultante negativo produce una cadena vacía.
`substr` reserva un búfer nuevo, mientras que las funciones de búsqueda
devuelven valores escalares.

## Límites y advertencias

- Los índices se miden en bytes, no en puntos de código Unicode.
- `ord` accede directamente al byte indicado y no comprueba que el índice esté
  dentro de los límites. Valida `0 <= index < len(text)` antes de llamarlo.
- `substr` devuelve memoria dinámica: libérala con `Lib::free`.
- No se normaliza Unicode ni se comparan grafemas.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`index_of.noa`](../../../../lib/str/index_of.noa#L3), [`substr.noa`](../../../../lib/str/substr.noa#L5), [`ord.noa`](../../../../lib/str/ord.noa#L2)
- Transformaciones: [artículo relacionado](transformaciones.md)
- Longitud en bytes: [Lib::len](../len/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
