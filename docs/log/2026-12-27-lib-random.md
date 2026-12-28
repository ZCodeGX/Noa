# Biblioteca pseudoaleatoria compatible con Python

- **Fecha:** 2026-12-27
- **Tipo:** sesión
- **Estado:** resuelto

## Qué pasó

Se añadió `Lib::random` con MT19937 y seis funciones compatibles con las
operaciones equivalentes de Python para semillas `i64`.

## Qué se intentó

- Implementar el sembrado CPython por palabras de 32 bits, `random()` de 53
  bits, muestreo por rechazo, `uniform()` y `getrandbits()` de hasta 64 bits.
- Comparar las salidas compiladas de Noa con referencias de
  `random.Random(42)`, incluido el rango completo de `i64`.
- Ejecutar la suite completa para validar posibles regresiones.

## Resultado

Las cuatro pruebas específicas, las 38 pruebas unitarias y
`tests/security_memory.py` pasaron. `cargo test` no pudo compilar el test de
integración existente porque faltan `noa/src/lexer.noa`, `noa/src/parser.noa`
y `noa/src/lexer_dump.noa`. El informe formal está en
[`docs/reports/2026-12-27-revision-lib-random.md`](../reports/2026-12-27-revision-lib-random.md).

## Pendiente / siguiente

Restaurar los archivos autoalojados faltantes y volver a ejecutar `cargo test`.
