# Propiedad y liberación de memoria

[⬅️](./README.md "Volver al índice de Lib::free")

> Resumen: `free(ptr: string)` es la puerta de Noa a `free(3)`; solo debe
> recibir memoria compatible y que el programa sea responsable de liberar.

## Firma y ciclo de vida

`free(ptr: string)` no devuelve un valor. En la implementación, la cadena se
pasa a `noa_free`, que llama a `free` de la biblioteca C.

```noa
import Lib::Str;
import Lib::free;

fn main() {
    var texto: string = Str(123);
    free(texto);
}
```

Los resultados numéricos de `Str` y los textos asignados por rutinas como
`Lib::io::read_line` son ejemplos de búferes dinámicos. Consulta el contrato
concreto de la función que produjo el puntero.

## Qué no liberar

- No pases literales, cadenas estáticas ni punteros que no sean de heap.
- `Str(string)` devuelve el mismo argumento; no crea una copia.
- `Str(bool)` devuelve `"true"` o `"false"` estáticos.
- No uses este `free` para destruir un árbol JSON: usa `Lib::json::free`.
- No destruyas con `free` los handles de lista o diccionario; usa
  `list::destroy` o `dict::destroy`.
- Liberar dos veces el mismo puntero o usarlo después de liberarlo es inválido.

La función no comprueba si el puntero es nulo, está vivo o fue asignado por una
familia compatible; la disciplina de propiedad recae en el llamador.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`free.noa`](../../../../lib/free.noa#L2), [`_alloc.c`](../../../../lib/_alloc.c#L3)
- Cadenas: [Lib::Str](../Str/README.md), [Lib::io](../io/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
