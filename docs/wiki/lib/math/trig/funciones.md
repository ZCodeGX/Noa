# Seno, coseno y tangente

[⬅️](./README.md "Volver al índice trigonométrico")

> Resumen: las tres funciones reciben `float` en radianes y delegan en las
> funciones homónimas de `libm`.

## Firmas

- `sin(x: float) -> float`
- `cos(x: float) -> float`
- `tan(x: float) -> float`

```noa
import Lib::math::trig;
import Lib::print;

fn main() {
    print(trig.sin(0.0), " ", trig.cos(0.0), "\n");
}
```

La unidad de entrada es el radián, no el grado. Convierte grados a radianes
antes de llamar, por ejemplo `grados * pi() / 180.0`. `tan` tiene
singularidades periódicas; las funciones no comprueban el dominio ni devuelven
un error separado.

La biblioteca C puede devolver `NaN` o infinitos según el argumento y la
plataforma. El paquete matemático enlaza `libm` durante la compilación.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../../REFERENCIA.md)
- Código: [`sin.noa`](../../../../../lib/math/trig/sin.noa#L1), [`_math.c`](../../../../../lib/math/_math.c#L4)
- Funciones escalares: [Lib::math](../README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
