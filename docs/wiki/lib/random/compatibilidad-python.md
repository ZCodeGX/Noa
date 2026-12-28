# Compatibilidad de `Lib::random` con Python

[⬅️](./README.md "Volver al índice de Lib::random")

> Resumen: explica el MT19937, el sembrado entero y qué operaciones de Python
> reproducen las funciones de Noa.

## Secuencias reproducibles

```noa
import Lib::random;

fn main() {
    seed(42);
    var valor: float = random();
}
```

`Lib::random` implementa MT19937. `seed(i64)` usa el algoritmo de sembrado
por arreglo de palabras de CPython; el valor absoluto del entero se divide en
palabras de 32 bits de menor a mayor. Por ello, un entero con signo de Noa
produce la misma secuencia que `random.Random(seed)` para el mismo entero y
el mismo orden de llamadas.

`random()` construye el `float` de 53 bits igual que Python. `randrange` usa
muestreo por rechazo con `getrandbits`, `randint(a, b)` es inclusivo y
`uniform(a, b)` aplica la misma fórmula que Python. Si no se llama a `seed`,
el estado inicial se obtiene de `/dev/urandom`; no se promete que coincida
con otra ejecución o con una instancia de Python no sembrada explícitamente.

El estado es global al proceso: todos los métodos avanzan el mismo generador.
Para reproducir una salida hay que sembrar antes y mantener idéntico el orden
de llamadas, incluidos los rechazos internos de `randrange` y `randint`.

## API y límites

| Función | Comportamiento |
|---|---|
| `seed(seed: i64)` | Reinicia el generador con un entero con signo de 64 bits. |
| `random() -> float` | Devuelve un valor en `[0, 1)`. |
| `randrange(start: i64, stop: i64) -> i64` | Devuelve un entero en `[start, stop)`. |
| `randint(a: i64, b: i64) -> i64` | Devuelve un entero en `[a, b]`. |
| `uniform(a: float, b: float) -> float` | Devuelve `a + (b - a) * random()`. |
| `getrandbits(k: i64) -> u64` | Devuelve `k` bits; Noa limita `k` a `0..=64`. |

Como Noa no tiene excepciones de biblioteca equivalentes a `ValueError`,
rangos vacíos o un `k` fuera de `0..=64` informan el error en stderr y
terminan el proceso. La API solo cubre estas seis operaciones; no incluye
`choice`, `shuffle`, `sample` ni distribuciones adicionales.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`mod.noa`](../../../../lib/random/mod.noa),
  [`_random.c`](../../../../lib/random/_random.c)
- Pruebas: [`random.rs`](../../../../tests/random.rs)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
