# Impresión de varios valores

[⬅️](./README.md "Volver al índice de Lib::print")

> Resumen: `print(...)` admite cualquier cantidad de argumentos primitivos y
> escribe cada uno consecutivamente en stdout.

## Uso y formato

```noa
import Lib::print;

fn main() {
    var edad: i64 = 28;
    print("edad=", edad, ", activo=", true, "\n");
}
```

No se insertan separadores, espacios ni saltos de línea: cada separador debe
formar parte de un argumento. Se admiten `string`, `i32`, `i64`, `u32`, `u64`,
`float` y `bool`. Los valores `struct` y `enum` no tienen formato de impresión
genérico.

La función está implementada como una entrada especial del compilador: la
bajada evalúa los argumentos en orden y emite llamadas tipadas a `printf`.
`bool` se promociona a `i32` por las reglas de argumentos variádicos de C. El
archivo base declara también la función C variádica, mientras que el compilador
reconoce el símbolo de biblioteca tras resolverlo.

## Compatibilidad con la sobrecarga fija

`print_string.noa` conserva la firma histórica `print(string, string, string)`.
Una llamada de exactamente tres cadenas puede seleccionar esa variante; las
demás combinaciones utilizan la entrada variádica. Se puede usar una sola
llamada con tipos mezclados, en lugar de convertir explícitamente cada número
con `Str`.

## Límites y advertencias

- `print` escribe en stdout; para un prompt sin salto de línea, incluye solo el
  texto deseado y después lee la entrada con `Lib::io::read_line`.
- `print` no devuelve una cadena ni permite capturar errores de escritura.
- Al imprimir números flotantes, el backend usa el formato C `%g`.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md), [referencia](../../../REFERENCIA.md)
- Código: [`print.noa`](../../../../lib/print.noa#L1), [`print_string.noa`](../../../../lib/print_string.noa#L1), [`bajada especial en NC`](../../../../src/nc/ir.rs#L777)
- Conversión textual: [Lib::Str](../Str/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
