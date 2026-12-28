# Patrones literales no aceptados por match

- **Fecha:** 2026-12-27
- **Tipo:** bug
- **Estado:** resuelto

## Qué pasó

`match` ya soportaba variantes enum y patrones numéricos, pero el parser
rechazaba patrones literales de texto/booleanos y patrones numéricos negativos.

## Qué se intentó

- Revisar parser, validación semántica y bajada a NC/LLVM.
- Agregar parseo de literales `string` y `bool`, y parseo numérico con signo
  reutilizable para patrones/rangos.
- Añadir una prueba E2E que compila y ejecuta esos patrones.

## Resultado

La nueva prueba y las regresiones seleccionadas pasan. El informe está en
[revisión del parche](../reports/2026-12-27-revision-match.md).

## Pendiente / siguiente

`match` sigue siendo una sentencia, no una expresión; los brazos escalares
requieren catch-all `any` o binding final y los rangos son numéricos, con límite superior
exclusivo. La guía de patrones está en
[la wiki](../wiki/conceptos/match-y-patrones.md).
