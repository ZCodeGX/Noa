# Valor absoluto

[⬅️](./README.md "Volver al índice de Lib::abs")

> Resumen: `abs` selecciona entre una variante `i64` y una variante `float`.

## Firmas

- `abs(value: i64) -> i64`
- `abs(value: float) -> float`

La función devuelve el argumento sin signo negativo: si es menor que cero,
devuelve su negación; de lo contrario, devuelve el mismo valor.

```noa
import Lib::abs;
import Lib::print;

fn main() {
    print(abs(-12), " ", abs(-2.5), "\n");
}
```

## Límites y advertencias

- El menor `i64` no tiene un valor absoluto representable en `i64`. La negación
  puede activar la comprobación de overflow del compilador.
- La familia no incluye variantes `i32`, `u32` ni `u64`.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`abs.noa`](../../../../lib/abs.noa#L1), [`abs_float.noa`](../../../../lib/abs_float.noa#L1)
- Paquete matemático: [Lib::math](../math/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
