# Proceso, entorno y argumentos

[⬅️](./README.md "Volver al índice de Lib::sys")

> Resumen: `sys` consulta información del proceso y lee o modifica variables
> de entorno.

## API

| Función | Firma | Nota |
|---|---|---|
| `arg` | `arg(index: i64) -> string` | Devuelve una copia del argumento. |
| `argc` | `argc() -> i64` | Cuenta argumentos, normalmente incluido `argv[0]`. |
| `cwd` | `cwd() -> string` | Directorio de trabajo actual. |
| `chdir` | `chdir(path: string)` | Cambia el directorio de trabajo. |
| `getenv` | `getenv(name: string) -> string` | Lee una variable; ausente se representa como cadena vacía. |
| `setenv` | `setenv(name: string, value: string)` | Establece o reemplaza la variable. |
| `unsetenv` | `unsetenv(name: string)` | Elimina la variable. |
| `hostname` | `hostname() -> string` | Nombre del host. |
| `os` | `os() -> string` | Nombre de sistema informado por `uname`. |
| `pid` | `pid() -> i64` | Identificador del proceso. |
| `exit` | `exit(code: i64)` | Termina el proceso. |

```noa
import Lib::sys;
import Lib::print;
import Lib::free;

fn main() {
    var directory: string = sys.cwd();
    print("cwd=", directory, " pid=", sys.pid(), "\n");
    free(directory);
}
```

Las cadenas que devuelve el runtime se copian o asignan dinámicamente y deben
liberarse con `Lib::free` cuando corresponda. `getenv` no distingue entre
variable ausente y variable definida con valor vacío.

## Límites y advertencias

- `arg` fuera de rango devuelve cadena vacía.
- El runtime actual obtiene argumentos desde `/proc/self/cmdline`; en sistemas
  sin ese archivo puede no informar argumentos.
- `chdir`, `setenv` y `unsetenv` no devuelven un estado de éxito. `exit` no
  retorna al llamador.

## Relacionado

- Manual: [`GUIAS.md`](../../../GUIAS.md)
- Código: [`mod.noa`](../../../../lib/sys/mod.noa#L20), [`_sys.c`](../../../../lib/sys/_sys.c#L39)
- Operaciones de archivos/procesos: [artículo relacionado](archivos-y-comandos.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
