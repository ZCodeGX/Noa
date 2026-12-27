# Longitud y terminación NUL

[⬅️](./README.md "Volver al índice de Lib::len")

> Resumen: `len(text: string) -> i64` devuelve el número de bytes antes del
> primer byte NUL, porque delega en `strlen`.

## Uso

```noa
import Lib::len;
import Lib::print;

fn main() {
    print(len("Noa"), "\n");
}
```

Para ASCII, bytes y caracteres coinciden. En UTF-8, una letra acentuada o un
emoji puede ocupar varios bytes; `len` no cuenta puntos de código ni grafemas.
Las cadenas con NUL incrustado se miden solo hasta su primer NUL.

## Límites y advertencias

- `len` no incluye el terminador NUL.
- La cadena debe ser un puntero válido y terminado en NUL.
- Para contar caracteres Unicode se necesita una operación específica de
  decodificación, que esta biblioteca no ofrece.

## Relacionado

- Manual: [`REFERENCIA.md`](../../../REFERENCIA.md)
- Código: [`len.noa`](../../../../lib/len.noa#L2)
- Operaciones por bytes: [Lib::str](../str/README.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
