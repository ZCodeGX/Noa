# Comparación con `max`

[⬅️](./README.md "Volver al índice de Lib::max")

> Resumen: la familia ofrece una sobrecarga por anchura numérica y conserva el
> tipo de sus dos argumentos.

## Firmas

- `max(left: i64, right: i64) -> i64`
- `max(left: float, right: float) -> float`

Si `left` es estrictamente mayor, se devuelve `left`; en caso contrario se
devuelve `right`. Por tanto, en igualdad se devuelve el segundo argumento.

```noa
import Lib::max;
import Lib::print;

fn main() {
    print(max(5, 9), " ", max(1.5, 1.25), "\n");
}
```

## Límites y advertencias

- Ambos operandos deben tener el mismo tipo; no hay conversión mixta entre
  entero y `float`.
- No hay variantes directas `i32`, `u32` o `u64`.
- El comportamiento frente a valores `NaN` sigue la comparación flotante
  normal: como la comparación estricta da falso, se devuelve `right`.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`max.noa`](../../../../lib/max.noa#L1), [`max_float.noa`](../../../../lib/max_float.noa#L1)
- Mínimo: [Lib::min](../min/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
