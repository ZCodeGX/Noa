# Análisis de solicitudes y construcción de respuestas HTTP

[⬅️](./README.md "Volver al índice de Lib::http")

> Resumen: referencia para extraer método, ruta, cabeceras y cuerpo, y
> generar respuestas HTTP con una longitud de contenido correcta.

## Uso básico

```noa
import Lib::http;
import Lib::net;
import Lib::free;

fn responder(client: i64) {
    var raw: string = net.read(client, 4096);
    if http.parse_request(raw) {
        var method: string = http.method(raw);
        var path: string = http.path(raw);
        var host: string = http.header(raw, "Host");
        var response: string = http.ok_text("Servidor Noa activo");
        net.write(client, response);
        free(method);
        free(path);
        free(host);
        free(response);
    } else {
        var response: string = http.bad_request("Solicitud invalida");
        net.write(client, response);
        free(response);
    }
    free(raw);
    net.close(client);
}
```

`parse_request(raw)` devuelve `true` para una línea de solicitud con método,
destino y versión HTTP/1.0 o HTTP/1.1, y una separación de cabeceras/cuerpo
`CRLF CRLF`. Los accesores reciben el texto original. `path` descarta la
query string. `header` compara nombres sin distinguir mayúsculas ASCII y
devuelve la primera coincidencia; si no existe, devuelve una cadena vacía
asignada dinámicamente.

## Respuestas

- `response(status, content_type, body)` crea una respuesta HTTP/1.1,
  calcula `Content-Length` en bytes y agrega `Connection: close`.
- `status_text` conoce `200`, `201`, `204`, `400`, `404`, `405` y `500`.
- Atajos: `ok_text`, `ok_json`, `not_found` y `bad_request`.
- Si `Content-Type` contiene CR/LF o falla la asignación/formateo,
  `response` devuelve una cadena nula. Consulta inmediatamente
  `last_error()`; ambas cadenas dinámicas deben liberarse con `Lib::free`
  (liberar una cadena nula es seguro).

## Límites

- El lector TCP hace una sola recepción. El programa debe acumular lecturas
  hasta la cabecera completa antes de llamar a `parse_request`.
- No se valida que el cuerpo recibido coincida con `Content-Length`; tampoco
  se implementa `Transfer-Encoding: chunked`, TLS, parsing de formularios,
  parámetros de query ni un router.
- El runtime de biblioteca estándar solo admite imports y funciones, no
  declaraciones `struct`; por eso `parse_request` devuelve `bool` y los
  accesores vuelven a analizar el string original.
- El constructor de respuesta usa un helper C pequeño para calcular el
  tamaño y asignar una sola cadena; el parsing y los helpers de protocolo
  están escritos en Noa.

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
