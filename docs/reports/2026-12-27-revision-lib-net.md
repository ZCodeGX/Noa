# Informe de implementación de `Lib::net`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** biblioteca estándar `Lib::net`
- **Relacionado:** [bitácora](../log/2026-12-27-lib-net.md)

## Resumen

Se añadió una API TCP POSIX para Linux con escucha, aceptación, conexión,
lectura, escritura y cierre de descriptores. También se agregó `last_error()`
para consultar fallos de lectura y diagnósticos de las operaciones.

## Hallazgos

- `lib/net/_net.c:45` abre el servidor IPv4 en `0.0.0.0`, habilita
  `SO_REUSEADDR` y valida el puerto.
- `lib/net/_net.c:109` recibe hasta el máximo solicitado y detecta datos NUL
  incompatibles con `string`; `lib/net/_net.c:151` devuelve la cantidad real
  enviada y evita `SIGPIPE`.
- `lib/net/_net.c:196` resuelve IPv4/IPv6 para `connect`; la fachada Noa,
  incluida `last_error`, está en `lib/net/mod.noa:9`.
- `tests/net.rs:52` valida un servidor echo local; `tests/net.rs:118` valida
  conexión cliente, lectura y reporte de un puerto inválido.

## Verificación

- `cargo build`: correcto.
- `cargo test --test net`: 2 pruebas correctas sobre loopback.
- `cargo test --test random`: 4 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto.
- `rustfmt --check tests/net.rs`, `git diff --check` y verificación de
  enlaces relativos de la documentación modificada: correctos.
- `cargo test`: bloqueado al compilar `tests/language.rs`, porque faltan los
  archivos preexistentes `noa/src/lexer.noa`, `noa/src/parser.noa` y
  `noa/src/lexer_dump.noa`.

## Recomendaciones

La API es bloqueante y de texto; `read` puede devolver lecturas parciales y
`write` envíos parciales. Para HTTP u otros protocolos, el código de usuario
debe implementar encuadre, límites y repetición de operaciones.
