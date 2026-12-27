# reports/ — Informes de IA

Aquí se guardan los `.md` que genera una IA al terminar un trabajo:
revisión de un parche, verificación de una tarea, o diagnóstico de un bug.
Es la documentación formal; `docs/log/` es la bitácora cruda.

También viven aquí los informes históricos del proyecto:
- `INFORME_PRUEBAS.md` — resultados de la suite de pruebas.
- `INFORME_TECNICO.md` — revisión técnica de estado del compilador.

## Tipos de informe

| Tipo | Nombre de archivo | Cuándo se crea |
|---|---|---|
| Revisión de parche | `docs/reports/AAAA-MM-DD-revision-<area>.md` | al terminar de editar un módulo |
| Diagnóstico de bug | `docs/reports/AAAA-MM-DD-bug-<titulo>.md` | al cerrar un bug (con verificación) |
| Informe de estado | `docs/reports/AAAA-MM-DD-informe-<tema>.md` | al terminar de leer/auditar una parte del código |

## Plantilla (copiar y rellenar)

```markdown
# <Título del informe>

- **Fecha:** AAAA-MM-DD
- **Tipo:** revisión | bug | estado
- **Área:** <p. ej. parser, nc/ir, lib::list>
- **Relacionado:** <commit, issue, docs/log/AAAA-MM-DD-...md>

## Resumen
<2-4 frases: qué se revisó/halló/arregló.>

## Hallazgos
- <hecho 1 con `archivo:línea` cuando aplique>
- <hecho 2>

## Verificación
<comandos ejecutados y resultado: `cargo test`, `python3
tests/security_memory.py`, prueba manual del programa .noa, etc.>

## Recomendaciones
<qué queda por hacer; si es opcional, indicarlo>
```

## Reglas

- Todo informe en español y con fecha.
- Citar siempre `archivo:línea` en los hallazgos.
- La sección **Verificación** es obligatoria: sin comandos ejecutados,
  el informe queda incompleto.
- No borrar informes históricos; si quedan obsoletos, añadir una nota
  al principio.
