# Bucle de eventos y gestión de errores

[⬅️](./README.md "Volver al índice de Lib::zgx")

> Resumen: `poll` espera brevemente, informa clics/cierre y renderiza; los
> errores del último uso se consultan con `last_error`.

## Firmas

- `poll(window: string) -> i64`
- `is_open(window: string) -> bool`
- `last_error() -> string`

`poll` devuelve el identificador del botón cuando detecta un clic izquierdo,
`0` cuando no hay una acción de usuario y `-1` cuando la ventana se cierra.
Después de procesar eventos, dibuja la ventana. Un ciclo típico sigue
sondeando mientras la ventana esté abierta:

```noa
import Lib::zgx;

fn main() {
    var window: string = zgx.window("Demo", 640, 480);
    if window != "" {
        var mut open: bool = true;
        while open {
            var event: i64 = zgx.poll(window);
            if event < 0 {
                open = false;
            }
        }
        zgx.close(window);
    }
}
```

`last_error` devuelve el texto guardado por el runtime. Muchas funciones limpian
el error al empezar y actualizan el texto al fallar; lee el mensaje
inmediatamente después de la operación que devolvió `0`, `-1` o un handle
nulo. No hay un objeto de error por cada ventana.

## Límites y advertencias

- `poll` puede devolver `0` muchas veces antes de un clic o cierre; no lo
  interpretes como error.
- Llama `close` al terminar para liberar SDL, renderer, fuentes y controles.
- Usar el handle después de cerrar la ventana produce un error de handle
  inexistente/cerrado.
- La implementación mantiene un contexto global y solo permite una ventana
  activa.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`mod.noa`](../../../../lib/zgx/mod.noa#L48), [`_zgx.c`](../../../../lib/zgx/_zgx.c#L326)
- Ventanas y controles: [artículo relacionado](ventanas-y-controles.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
