# Conversiones a `i64`

[⬅️](./README.md "Volver al índice de Lib::Int")

> Resumen: la familia `Int` acepta cadenas decimales, booleanos y flotantes.

## Firmas y comportamiento

| Firma | Comportamiento |
|---|---|
| `Int(value: string) -> i64` | Usa `strtoll(value, 0, 10)`. |
| `Int(value: bool) -> i64` | `true` da `1`; `false` da `0`. |
| `Int(value: float) -> i64` | Convierte mediante cast; la parte fraccionaria se descarta hacia cero. |

```noa
import Lib::Int;
import Lib::print;

fn main() {
    print(Int("42"), " ", Int(false), " ", Int(3.9), "\n");
}
```

La variante de texto no valida cuántos caracteres consumió `strtoll` ni expone
`errno`. Un prefijo numérico válido puede ser aceptado aunque queden caracteres
al final; una cadena sin número produce el valor predeterminado de la rutina C.
Para datos externos, valida el formato por separado antes de confiar en el
resultado.

## Límites y advertencias

- No hay sobrecargas directas para `i32`, `u32` o `u64`.
- Casts fuera del rango de `i64` dependen de la conversión numérica del backend;
  no se debe usar esta función como validador de rango.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`Int.noa`](../../../../lib/Int.noa#L2), [`Int_bool.noa`](../../../../lib/Int_bool.noa#L1), [`Int_float.noa`](../../../../lib/Int_float.noa#L1)
- Otras conversiones: [Float](../Float/README.md), [Bool](../Bool/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
