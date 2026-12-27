# Revisión de la integración de GUIA_NOA.md

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** docs/
- **Relacionado:** `docs/log/2026-12-27-integracion-guia-noa.md`

## Resumen

Se añadió `docs/GUIA_NOA.md` (guía completa de 19 secciones) como entrada
principal del manual y se corrigieron tres imprecisiones de la
documentación previa contrastándolas con el código.

## Hallazgos

- `panic` imprime su motivo: `src/llvm/ir_generator.rs:366`
  (`noa_panic` → `dprintf` a stderr). `REFERENCIA.md` decía que podía no
  mostrarse → corregido.
- Existe alias `int` de `i64`: `src/lexer/token.rs:117` → no documentado →
  añadido a la tabla de tipos.
- Existe el casteo `valor as tipo`: `src/parser/parser.rs:827` → no
  documentado → añadido a Conversiones.
- `import util;` (un segmento) es válido: `src/commands/common.rs:516` →
  documentado en Imports locales.
- Llamadas calificadas `str.upper(...)` tras `import Lib::str;` funcionan
  (`src/commands/common.rs:1379`).

## Verificación

- Enlaces de todos los `.md` de `docs/` + `CLAUDE.md` + `README.md`:
  0 rotos (grep de `](…)`).
- `noac run` sobre 3 ejemplos de la guía (secciones 5, 8 y 12):
  exit 0 y salida esperada en los tres.

## Recomendaciones

- Deduplicar biblioteca (`GUIA_NOA` §12 ↔ `GUIAS.md` §5) y limitaciones
  (`GUIA_NOA` §17 ↔ `LIMITACIONES.md`) cuando se estabilice el texto.
