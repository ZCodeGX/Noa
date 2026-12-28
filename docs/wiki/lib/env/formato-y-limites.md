# Formato, lectura y límites de `Lib::env`

[⬅️](./README.md "Volver al índice de Lib::env")

> Resumen: referencia del parser `CLAVE=VALOR`, sus reglas y la integración
> con `Lib::dict`.

## Funciones

| Función | Comportamiento |
|---|---|
| `strip_quotes(value)` | Recorta espacios y quita un par envolvente de comillas simples o dobles. |
| `parse_line(table, line)` | Añade una asignación válida al mapa; ignora comentario/línea inválida. |
| `load_text(text)` | Parsea texto delimitado por LF; CRLF se limpia con `trim`. |
| `load_file(path)` | Lee el archivo con `Lib::io::read_text` y luego lo parsea. |
| `get_or(table, key, fallback)` | Devuelve una copia del valor no vacío o del fallback. |

```noa
import Lib::env;
import Lib::dict;
import Lib::free;

fn main() {
    var table: string = env.load_text("HOST='localhost'\r\nPORT=8080");
    var host: string = env.get_or(table, "HOST", "127.0.0.1");
    free(host);
    dict.destroy(table);
}
```

Los nombres de claves distinguen mayúsculas/minúsculas. Se ignoran líneas
vacías, comentarios cuyo primer carácter no blanco sea `#`, y líneas sin `=`.
Solo el primer `=` separa clave y valor; los siguientes permanecen en el
valor. Las claves repetidas se sobrescriben (prevalece la última). Se quitan
comillas solo si envuelven el valor completo después de recortarlo.

## Límites y advertencias

- No se procesan comentarios inline, escapes, `export`, expansión de
  variables ni interpolación.
- `load_file` no puede distinguir un archivo vacío de un error de lectura:
  el `Lib::io::read_text` existente devuelve `""` para ambos.
- `Lib::dict` almacena los punteros recibidos y su `destroy` actual no libera
  las cadenas de claves/valores. Sobrescribir una clave también pierde el
  acceso a sus cadenas anteriores. Esta implementación respeta el requisito
  de no añadir runtime C; los mapas grandes/repetidamente reemplazados pueden
  retener memoria hasta la salida del proceso.
- No uses este parser como mecanismo de borrado seguro de secretos. Las
  cadenas no se limpian de memoria al destruir el mapa.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`lib/env/`](../../../../lib/env/), [`lib/dict/`](../../../../lib/dict/)
- Pruebas: [`tests/env.rs`](../../../../tests/env.rs)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
