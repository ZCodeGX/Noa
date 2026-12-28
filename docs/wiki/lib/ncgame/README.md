# `Lib::ncgame`

[⬅️](../README.md "Volver al índice de bibliotecas")

API 2D de SDL2 para ventana, entrada, dibujo, texturas y temporización.

## Importación y módulos

```noa
import Lib::ncgame;
import Lib::print;

fn main() {
    var started: i64 = ncgame.display.init("Noa", 640, 480);
    if started == 0 {
        print(ncgame.display.last_error());
    } else {
        ncgame.display.clear(0, 0, 0);
        ncgame.display.flip();
        ncgame.display.quit();
    }
}
```

El compilador resuelve las rutas de módulo completas (`display.init`) y
expande las constantes `pub const` como literales antes del análisis
semántico. Los submódulos públicos son:

| Módulo | API |
|---|---|
| `display` | `init`, `quit`, `clear`, `flip`, `set_title`, `last_error` |
| `event` | `poll`, `quit_requested`, `key_down`, `key_pressed`, `key_released`, `mouse_x`, `mouse_y`, `mouse_down` |
| `key` | Scancodes `K_UP`, `K_DOWN`, `K_LEFT`, `K_RIGHT`, `K_SPACE`, `K_ESCAPE`, `K_RETURN`, `K_W`, `K_A`, `K_S`, `K_D`; botones `MOUSE_LEFT`, `MOUSE_MIDDLE`, `MOUSE_RIGHT` |
| `draw` | `rect`, `line`, `border` |
| `surface` | `load`, `blit`, `blit_clip`, `free` |
| `time` | `ticks`, `delay`, `clock_new`, `clock_tick` |

`display.init` devuelve `1` si se creó la ventana y `0` si falló. En caso de
error, `display.last_error()` devuelve el texto SDL vigente. `event.poll`
drena la cola de eventos y limpia los estados de pulsación/liberación del
frame anterior; llámala una vez por frame. `key_down` consulta estado
continuo y `key_pressed`/`key_released` consultan transiciones del último
sondeo.

`surface.load` crea una textura desde una ruta compatible con SDL2_image y
devuelve `0` ante error. Libera cada handle con `surface.free`; `display.quit`
libera también los recursos aún registrados. `clock_tick(clock_id, fps)`
limita el frame rate si `fps > 0` y devuelve el delta en segundos.

## Implementación y límites

La API y los wrappers viven en `.noa`; el driver C de `driver/` contiene el
estado mutable necesario para SDL, eventos y relojes. Los handles de
texturas/relojes son `i64`. La biblioteca requiere SDL2 y SDL2_image y usa
un contexto SDL global; no mezcles su inicialización con `Lib::zgx` en el
mismo proceso.

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
