# Espacio extra tras un f-string

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Estado:** resuelto

## Qué pasó

La salida del ejemplo comenzaba su segunda línea con un espacio. El f-string
de `test/src/saludo.noa` contenía `\n `: el espacio después del escape forma
parte del texto y el compilador lo imprimía correctamente.

## Qué se intentó

- Se eliminó el espacio antes y después del salto de línea en el f-string.
- Se amplió la prueba de regresión para imprimir otra línea y comparar la
  salida completa, incluidos los espacios.

## Resultado

El ejemplo imprime `Hola mundo` y `Hola, mundo!` en líneas consecutivas, sin
espacios iniciales ni finales.

## Pendiente / siguiente

Resuelto; ver el [informe del bug](../reports/2026-12-28-bug-espacio-final-fstring.md).
