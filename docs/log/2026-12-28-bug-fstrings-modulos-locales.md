# F-strings no resueltos en módulos locales

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Estado:** resuelto

## Qué pasó

`noa build` fallaba en un proyecto con `saludo.noa` importado localmente y un
f-string, mostrando `función no importada o no disponible en el módulo:
utils.stringify`.

## Qué se intentó

- Se reprodujo el error compilando el proyecto en `test/`.
- Se comprobó que el parser representa los f-strings con llamadas internas a
  `utils.stringify` y `core.str_concat`, que el resolvedor trataba como imports
  cualificados escritos por el usuario.
- Se cambiaron esas llamadas a `Str` y `str::concat`, cargando los helpers de
  la biblioteca estándar automáticamente.

## Resultado

El proyecto reportado compila y ejecuta el saludo. Una prueba de regresión
comprueba el mismo flujo con un módulo local.

## Pendiente / siguiente

Resuelto; ver el informe
[`2026-12-28-bug-fstrings-modulos-locales.md`](../reports/2026-12-28-bug-fstrings-modulos-locales.md).
