# Consola y archivos de texto

[⬅️](./README.md "Volver al índice de Lib::io")

> Resumen: `Lib::io` ofrece una lectura de línea, lectura/escritura de archivo
> completo y una función de prompt que combina impresión con lectura.

## API

| Firma | Comportamiento |
|---|---|
| `input(prompt: string) -> string` | Imprime `prompt` y lee una línea. |
| `read_line() -> string` | Lee stdin hasta el final de línea. |
| `read_text(path: string) -> string` | Lee el contenido completo del archivo. |
| `write_text(path: string, content: string)` | Sobrescribe el archivo con el contenido. |

```noa
import Lib::io;
import Lib::print;
import Lib::free;

fn main() {
    var answer: string = io.input("Nombre: ");
    print("Hola, ", answer, "\n");
    free(answer);
}
```

El prompt no añade salto de línea; incluye `\n` si lo necesitas. `read_line`
quita los bytes finales CR/LF. Los textos leídos se asignan dinámicamente y
deben liberarse con `Lib::free` cuando ya no se utilicen.

Los caminos de archivo se interpretan con respecto al directorio de trabajo
del proceso. `read_text` abre en modo binario y añade terminador NUL a la
memoria devuelta. `write_text` abre en modo binario, trunca un archivo previo
y escribe el texto hasta su NUL.

## Límites y advertencias

- EOF devuelve una cadena vacía; no hay una función separada para distinguirlo
  de una línea vacía.
- Si no se puede abrir el archivo de lectura, `read_text` también devuelve
  cadena vacía; no diferencia error y archivo vacío.
- `write_text` no devuelve estado ni error si falla la apertura/escritura.
- La API trata los datos como cadenas C terminadas en NUL; no es una API de
  bytes arbitrarios.

## Relacionado

- Manual: [`GUIAS.md`](../../../GUIAS.md)
- Código: [`input.noa`](../../../../lib/io/input.noa#L3), [`_io.c`](../../../../lib/io/_io.c#L8)
- Liberación de resultados: [Lib::free](../free/README.md)
- Sistema de archivos: [Lib::sys](../sys/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
