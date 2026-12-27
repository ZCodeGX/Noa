# Lectura del reloj y pausa

[⬅️](./README.md "Volver al índice de Lib::time")

> Resumen: el paquete consulta `CLOCK_REALTIME`/`time()` y pausa el proceso
> mediante una espera en microsegundos.

## API

| Firma | Unidad |
|---|---|
| `NowSeconds() -> i64` | Segundos desde el epoch del sistema. |
| `NowMs() -> i64` | Milisegundos desde el reloj de pared. |
| `Sleep(ms: i64)` | Espera si `ms > 0`; duración expresada en milisegundos. |

```noa
import Lib::time;
import Lib::print;

fn main() {
    var started: i64 = time.NowMs();
    time.Sleep(25);
    print(time.NowMs() - started, " ms\n");
}
```

La resolución observada depende del sistema operativo y del planificador; una
espera de 25 ms no garantiza que el programa reanude exactamente en ese
instante.

## Límites y advertencias

- `NowMs` usa reloj de pared, no un reloj monotónico; ajustes del reloj del
  sistema pueden afectar duraciones calculadas por diferencia.
- `Sleep` con cero o valor negativo no espera.
- El código multiplica milisegundos por 1000 para llamar a `usleep`; evita
  cantidades enormes que puedan desbordar esa conversión.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`mod.noa`](../../../../lib/time/mod.noa#L10), [`_time.c`](../../../../lib/time/_time.c#L4)
- Reloj monotónico de alto nivel: no está disponible en este paquete.

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
