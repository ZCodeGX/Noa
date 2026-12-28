# Declaración duplicada de `strcmp`

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Estado:** resuelto

## Qué pasó

Al compilar el ejemplo de conversiones de biblioteca, `clang` rechazó el LLVM
IR porque `strcmp` aparecía tanto en el preludio del backend como entre las
declaraciones FFI de `Lib::Bool`.

## Qué se intentó

- Se reprodujo el error compilando `examples/lib/core/main.noa`.
- Se hizo que ambos generadores omitan la declaración FFI solo cuando coincide
  exactamente con la declaración `strcmp` que ya emite el preludio.
- Se añadió una prueba E2E que importa `Lib::Bool`, construye y ejecuta el
  binario.

## Resultado

La conversión `Bool("true")` se enlaza y ejecuta correctamente; los 17
ejemplos de bibliotecas compilan.

## Pendiente / siguiente

Resuelto; ver el [informe de ejemplos](../reports/2026-12-28-ejemplos-bibliotecas-ffi.md).
