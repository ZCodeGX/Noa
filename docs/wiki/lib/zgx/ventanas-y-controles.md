# Ventanas y controles gráficos

[⬅️](./README.md "Volver al índice de Lib::zgx")

> Resumen: `zgx` crea una ventana SDL y registra etiquetas, botones y relojes
> de arena como controles identificados por un entero.

## API de ventana y controles

| Función | Firma |
|---|---|
| `version` | `version() -> i64` |
| `window` | `window(title: string, width: i64, height: i64) -> string` |
| `label` | `label(window: string, text: string, x: i64, y: i64) -> i64` |
| `label_sized` | `label_sized(window: string, text: string, x: i64, y: i64, font_size: i64) -> i64` |
| `set_label` | `set_label(window: string, id: i64, text: string) -> i64` |
| `button` | `button(window: string, text: string, x: i64, y: i64, width: i64, height: i64) -> i64` |
| `hourglass` | `hourglass(window: string, x: i64, y: i64, width: i64, height: i64) -> i64` |
| `set_hourglass` | `set_hourglass(window: string, id: i64, remaining: i64, total: i64) -> i64` |
| `render` | `render(window: string)` |
| `set_title` | `set_title(window: string, title: string)` |
| `close` | `close(window: string)` |

```noa
import Lib::zgx;
import Lib::print;

fn main() {
    var window: string = zgx.window("Demo", 640, 480);
    var error: string = zgx.last_error();
    if error != "" {
        print(error, "\n");
    } else {
        var label_id: i64 = zgx.label(window, "Hola", 20, 20);
        zgx.render(window);
        zgx.close(window);
    }
}
```

El handle de ventana es opaco y solo puede existir una ventana activa. Las
dimensiones admitidas para la ventana son de 160 a 8192 píxeles en cada eje.
Cada ventana permite hasta 256 controles. Las etiquetas usan una fuente del
sistema; `label_sized` requiere un tamaño entre 8 y 256.

Un identificador cero normalmente señala que una operación de control falló;
consulta `last_error`. `window` puede devolver un handle nulo al fallar, así que
usa el texto de error inmediatamente en vez de comparar el handle con `""`.
`label` devuelve un identificador positivo si creó el control. Los controles
permanecen asociados a la ventana hasta cerrarla.

## Dependencias y límites

- El import añade los enlaces nativos SDL2 y SDL2_ttf; deben estar instalados
  en el sistema de compilación y ejecución.
- Se usa una fuente del sistema buscada en rutas predefinidas; si no se
  encuentra una, `window` falla.
- Los botones no llaman automáticamente una función Noa; el programa interpreta
  el identificador que devuelve `poll`.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`mod.noa`](../../../../lib/zgx/mod.noa#L16), [`_zgx.c`](../../../../lib/zgx/_zgx.c#L49)
- Eventos: [bucle de eventos](eventos-y-errores.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
