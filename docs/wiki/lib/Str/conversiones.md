# Conversiones y memoria de `Str`

[⬅️](./README.md "Volver al índice de Lib::Str")

> Resumen: `Str` tiene variantes para cadenas, enteros, flotantes y booleanos;
> no todas las variantes producen memoria con la misma propiedad.

## Firmas

| Firma | Representación |
|---|---|
| `Str(value: string) -> string` | Devuelve la misma cadena, sin copiarla. |
| `Str(value: i32) -> string` | Decimal con signo. |
| `Str(value: i64) -> string` | Decimal con signo. |
| `Str(value: u32) -> string` | Decimal sin signo. |
| `Str(value: u64) -> string` | Decimal sin signo. |
| `Str(value: float) -> string` | Formato C `%g`. |
| `Str(value: bool) -> string` | Literal `"true"` o `"false"`. |

```noa
import Lib::Str;
import Lib::free;
import Lib::print;

fn main() {
    var texto: string = Str(123);
    print("valor=", texto, "\n");
    free(texto);
}
```

Las variantes numéricas reservan un búfer con `malloc` y lo rellenan con
`snprintf`; libera esos resultados con `Lib::free` cuando ya no se necesiten.
`Str(string)` solo devuelve el argumento recibido y `Str(bool)` devuelve
literales estáticos: no liberes esos dos resultados como si fueran búferes
recién asignados.

El formato `%g` puede elegir notación exponencial y omitir ceros decimales
finales. La conversión es adecuada para mostrar valores, no para serialización
decimal con precisión contractual.

## Límites y advertencias

- No existe conversión automática de `struct` o `enum`.
- El resultado de una conversión numérica es una cadena C terminada en NUL.
- La responsabilidad de liberar los búferes numéricos queda en el llamador.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`Str.noa`](../../../../lib/Str.noa#L1), [`Str_i64.noa`](../../../../lib/Str_i64.noa#L3), [`Str_float.noa`](../../../../lib/Str_float.noa#L3), [`Str_bool.noa`](../../../../lib/Str_bool.noa#L1)
- Liberación: [Lib::free](../free/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
