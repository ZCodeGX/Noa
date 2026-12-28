# Sockets TCP, lectura y errores

[⬅️](./README.md "Volver al índice de Lib::net")

> Resumen: describe el modelo de descriptores de `Lib::net`, el tratamiento
> de cadenas y cómo consultar errores de sockets.

## API

| Función | Comportamiento |
|---|---|
| `listen(port: i64) -> i64` | Escucha TCP en `0.0.0.0:port`, con `SO_REUSEADDR`; devuelve fd o `-1`. |
| `accept(server_fd: i64) -> i64` | Espera una conexión y devuelve su fd o `-1`. |
| `read(fd: i64, max_bytes: i64) -> string` | Recibe como máximo el tamaño solicitado. |
| `write(fd: i64, data: string) -> i64` | Envía una parte del texto y devuelve los bytes enviados o `-1`. |
| `close(fd: i64) -> bool` | Cierra el descriptor e informa si tuvo éxito. |
| `connect(host: string, port: i64) -> i64` | Resuelve el host y conecta por TCP; devuelve fd o `-1`. |
| `last_error() -> string` | Copia el detalle del último error; libera la cadena con `Lib::free`. |

```noa
import Lib::net;
import Lib::free;

fn main() {
    var server: i64 = net.listen(8080);
    if server >= 0 {
        var client: i64 = net.accept(server);
        if client >= 0 {
            var message: string = net.read(client, 1024);
            net.write(client, message);
            free(message);
            net.close(client);
        }
        net.close(server);
    }
}
```

## Límites importantes

- `listen` acepta puertos `1..=65535`, enlaza todas las interfaces IPv4 y usa
  `SO_REUSEADDR`. No expongas el puerto fuera de la red prevista sin reglas
  de firewall.
- `accept` y `read` son bloqueantes. `read` hace una sola recepción: puede
  devolver menos bytes que el máximo aunque la conexión siga abierta. La
  aplicación debe implementar el encuadre del protocolo y repetir lecturas
  cuando sea necesario.
- Las cadenas no representan bytes NUL. Si una lectura falla (incluido un
  dato NUL), devuelve una cadena nula y deja el diagnóstico en `last_error()`.
  EOF es una cadena vacía sin error. Esta API es de texto; no sirve para
  protocolos binarios.
- `write` puede enviar menos bytes que los solicitados. El llamador debe
  repetir el envío desde el offset devuelto hasta completar el mensaje.
  `MSG_NOSIGNAL` evita que un peer cerrado termine el proceso mediante
  `SIGPIPE`.
- Los errores operativos devuelven `-1` (o `false` en `close`); consulta
  `last_error()` inmediatamente después. Cada operación de red limpia el
  error anterior. El estado del último error es global y no está sincronizado
  para uso concurrente.
- `read` devuelve memoria dinámica: libera el resultado con `Lib::free`.
  También libera el resultado de `last_error()`.

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
