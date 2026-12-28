# Archivos y comandos externos

[⬅️](./README.md "Volver al índice de Lib::sys")

> Resumen: `sys` incluye consultas simples del sistema de archivos y una
> función para invocar un comando mediante el shell del sistema, además de
> limpiar la pantalla del terminal.

## API

| Función | Firma | Nota |
|---|---|---|
| `exists` | `exists(path: string) -> bool` | Comprueba si la ruta existe. |
| `is_dir` | `is_dir(path: string) -> bool` | Comprueba si la ruta es un directorio. |
| `mkdir` | `mkdir(path: string)` | Crea un directorio con permisos predeterminados del runtime. |
| `rm` | `rm(path: string)` | Elimina un archivo o directorio vacío. |
| `cmd` | `cmd(command: string) -> i64` | Ejecuta el texto como comando de shell y devuelve el estado. |
| `clear` | `clear()` | Emite secuencias ANSI para limpiar la pantalla y volver al inicio. |

```noa
import Lib::sys;
import Lib::print;

fn main() {
    if sys.exists("datos.txt") {
        print("existe\n");
    }
}
```

`cmd` invoca `system(3)`, vaciando stdout antes de la ejecución. Devuelve el
código de salida del proceso cuando termina normalmente, `128 + señal` si
termina por señal y `-1` si no se pudo iniciar el shell.
`clear` requiere que el terminal interprete secuencias ANSI.

## Advertencia de seguridad y errores

- No concatenes datos no confiables en `cmd`: el texto se interpreta como una
  línea de shell y puede ejecutar más de un programa.
- `mkdir` y `rm` no exponen el resultado de la operación; `chdir` tampoco
  informa si falló.
- Las rutas se interpretan desde el directorio de trabajo del proceso.
- `exists` e `is_dir` devuelven `false` tanto para una ruta ausente como para
  errores de consulta.

## Relacionado

- Manual: [`LIMITACIONES.md`](../../../LIMITACIONES.md)
- Código: [`mod.noa`](../../../../lib/sys/mod.noa#L26), [`_sys.c`](../../../../lib/sys/_sys.c#L133)
- Proceso y entorno: [artículo relacionado](proceso-y-entorno.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
