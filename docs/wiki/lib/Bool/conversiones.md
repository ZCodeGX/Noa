# Conversiones a booleano

[⬅️](./README.md "Volver al índice de Lib::Bool")

> Resumen: `Bool` ofrece una sobrecarga por cada tipo de entrada admitido y no
> realiza una conversión textual flexible.

## Firmas y comportamiento

| Firma | Comportamiento |
|---|---|
| `Bool(value: string) -> bool` | Solo la cadena exacta `"true"` produce `true`; cualquier otra cadena produce `false`. |
| `Bool(value: i64) -> bool` | Devuelve `true` si el entero no es cero. |
| `Bool(value: float) -> bool` | Devuelve `true` si el flotante no es `0.0`. |

```noa
import Lib::Bool;
import Lib::print;

fn main() {
    print(Bool("true"), " ", Bool("TRUE"), " ", Bool(0), " ", Bool(2.5), "\n");
}
```

La comparación de texto distingue mayúsculas y minúsculas y no recorta
espacios: `"TRUE"` y `" true "` producen `false`. La variante numérica no
interpreta umbrales: cualquier valor distinto de cero se considera verdadero.

## Implementación

La variante de texto usa `strcmp`; la de entero compara con cero y la de
flotante compara con `0.0`. El import `Lib::Bool` carga la familia
`Bool.noa`, `Bool_i64.noa` y `Bool_float.noa`.

## Límites y advertencias

- No hay una señal de error para una cadena que no sea `"true"`; el resultado
  será `false`, igual que para `"false"`.
- Esta familia acepta `string`, `i64` y `float`, no `i32`, `u32` ni `u64`.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`Bool.noa`](../../../../lib/Bool.noa#L2), [`Bool_i64.noa`](../../../../lib/Bool_i64.noa#L1), [`Bool_float.noa`](../../../../lib/Bool_float.noa#L1)
- Otras conversiones: [Int](../Int/README.md), [Float](../Float/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
