# Comparación con `min`

[⬅️](./README.md "Volver al índice de Lib::min")

> Resumen: `min` tiene variantes para dos `i64` o dos `float`.

## Firmas

- `min(left: i64, right: i64) -> i64`
- `min(left: float, right: float) -> float`

Si `left` es estrictamente menor, se devuelve `left`; en caso contrario se
devuelve `right`. En igualdad se elige el segundo argumento.

```noa
import Lib::min;
import Lib::print;

fn main() {
    print(min(5, 9), " ", min(1.5, 1.25), "\n");
}
```

## Límites y advertencias

- Los operandos deben ser del mismo tipo y no hay variantes directas `i32`,
  `u32` ni `u64`.
- Con `NaN`, la comparación estricta da falso y se devuelve `right`.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`min.noa`](../../../../lib/min.noa#L1), [`min_float.noa`](../../../../lib/min_float.noa#L1)
- Máximo: [Lib::max](../max/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
