# Conversiones a `float`

[⬅️](./README.md "Volver al índice de Lib::Float")

> Resumen: `Float` despacha por tipo y convierte a coma flotante de doble
> precisión.

## Firmas y comportamiento

| Firma | Comportamiento |
|---|---|
| `Float(value: string) -> float` | Llama a `strtod` en base decimal. |
| `Float(value: i64) -> float` | Convierte el entero mediante un cast. |
| `Float(value: bool) -> float` | `true` da `1.0`; `false` da `0.0`. |

```noa
import Lib::Float;
import Lib::print;

fn main() {
    print(Float("3.25"), " ", Float(4), " ", Float(true), "\n");
}
```

La variante de texto no comprueba el puntero final que `strtod` puede devolver.
Por tanto, el resultado no informa si se consumió toda la cadena: `"3.5rest"`
puede producir `3.5`, y un texto sin prefijo numérico produce el valor
predeterminado de `strtod`.

Al convertir enteros grandes puede perderse precisión, porque `float` usa doble
precisión y no puede representar exactamente todos los `i64`.

## Límites y advertencias

- Solo se ofrecen las entradas `string`, `i64` y `bool`; otras anchuras enteras
  requieren una conversión previa.
- La conversión de texto no devuelve un estado de éxito/error.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`Float.noa`](../../../../lib/Float.noa#L2), [`Float_i64.noa`](../../../../lib/Float_i64.noa#L1), [`Float_bool.noa`](../../../../lib/Float_bool.noa#L1)
- Otras conversiones: [Int](../Int/README.md), [Bool](../Bool/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
