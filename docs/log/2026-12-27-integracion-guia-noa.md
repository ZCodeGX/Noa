# Integración de GUIA_NOA.md en docs/

- **Fecha:** 2026-12-27
- **Tipo:** sesión
- **Estado:** resuelto

## Qué pasó

Llegó de fuera una guía completa (`GUIA_NOA.md`, 19 secciones) escrita
contra el código del zip. Había que integrarla en la estructura
`README + REFERENCIA + GUIAS + LIMITACIONES` sin duplicar texto.

## Qué se intentó

- Verificar los tres desfases anunciados contra el código:
  `NowMs/NowSeconds/Sleep` (ya correcto en `GUIAS.md`), `Lib::sys`
  (ya en el inventario) y el mensaje de `panic`.
- **Sorpresa:** `panic` **sí** imprime el motivo (`noa_panic` →
  `dprintf(2, "%s\n")` en `src/llvm/ir_generator.rs:366`); mi
  `REFERENCIA.md` decía lo contrario. También faltaban el alias `int`
  (`src/lexer/token.rs:117`) y el casteo `as` (`src/parser/parser.rs:827`).
- Verificar `import util;` (un segmento): resuelve a `util.noa` junto al
  importador (`src/commands/common.rs:516`).

## Resultado

- `docs/GUIA_NOA.md` guardada como entrada principal; `docs/README.md`
  la encabeza y enlaza el desglose.
- Corregidos en `REFERENCIA.md`: mensaje de `panic`, alias `int`,
  casteo `as` e import local de un segmento.
- `CLAUDE.md` y `map.txt` actualizados con la nueva estructura.
- Prueba de humo: 3 ejemplos de la guía (cast `as` + `print` de dos
  argumentos, `match` de enum, `str.upper` calificado) compilan y
  ejecutan con `noac run` (exit 0).

## Pendiente / siguiente

- Deduplicar contenido compartido entre `GUIA_NOA.md` y
  `REFERENCIA/GUIAS/LIMITACIONES` (pendiente declarado: biblioteca →
  `REFERENCIA`, §17 → `LIMITACIONES`).
