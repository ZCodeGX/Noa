# Funciones y constantes matemáticas

[⬅️](./README.md "Volver al índice de Lib::math")

> Resumen: el paquete combina funciones C de `libm` con funciones pequeñas
> implementadas directamente en Noa.

## API

| Función | Firma |
|---|---|
| `sqrt` | `sqrt(x: float) -> float` |
| `pow` | `pow(base: float, exp: float) -> float` |
| `floor`, `ceil` | `(x: float) -> float` |
| `round` | `round(x: float) -> float` |
| `clamp` | `clamp(value: float, low: float, high: float) -> float` |
| `pi`, `e` | `() -> float` |
| `abs` | `abs(i64) -> i64` o `abs(float) -> float` |
| `min`, `max` | Dos `i64` o dos `float`, con retorno del mismo tipo. |

```noa
import Lib::math;
import Lib::print;

fn main() {
    print(math.sqrt(16.0), " ", math.clamp(9.0, 0.0, 5.0), "\n");
}
```

`sqrt`, `pow`, `floor` y `ceil` delegan en `libm`. `pi()` y `e()` devuelven
constantes de doble precisión. `clamp` devuelve `low` si `value < low`, `high`
si `value > high`, y el valor original en otro caso.

`round` está implementada como `floor(x + 0.5)`. En los empates negativos
puede diferir de una regla de redondeo simétrica: por ejemplo, `-1.5` produce
`-1.0`.

## Límites y advertencias

- `sqrt` de un valor negativo y operaciones fuera del dominio de `libm` pueden
  producir `NaN`; no hay resultado `Result` ni error separado.
- Para `clamp`, proporciona `low <= high`; el paquete no valida ese orden.
- `abs(i64::MIN)` no cabe en `i64` y puede causar overflow.
- `pi` y `e` son aproximaciones `float`, no valores exactos.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`mod.noa`](../../../../lib/math/mod.noa#L1), [`sqrt.noa`](../../../../lib/math/sqrt.noa#L2), [`clamp.noa`](../../../../lib/math/clamp.noa#L1)
- Trigonometría: [Lib::math::trig](trig/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
