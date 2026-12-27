# log/ — Bitácora de sesiones y bugs

Un archivo `.md` por sesión de trabajo o por bug detectado en el lenguaje.
Propósito: no perder el contexto entre sesiones y poder ver qué se intentó,
qué falló y qué quedó pendiente, sin releer el historial de git.

## Nombres de archivo

- Sesión: `docs/log/AAAA-MM-DD-<titulo-corto>.md`
- Bug: `docs/log/AAAA-MM-DD-bug-<titulo-corto>.md`

Ejemplos:
- `docs/log/2026-12-27-reestructuracion-docs.md`
- `docs/log/2026-12-27-bug-match-enums.md`

## Plantilla (copiar y rellenar)

```markdown
# <Título>

- **Fecha:** AAAA-MM-DD
- **Tipo:** sesión | bug
- **Estado:** en curso | resuelto | abandonado

## Qué pasó
<Descripción corta: qué se tocó, qué comando falló, qué error se vio.>

## Qué se intentó
- <intentos, hipótesis, cambios probados>

## Resultado
<Qué funcionó o por qué no siguió. Si es bug: pasos de reproducción.>

## Pendiente / siguiente
<Lo que queda por hacer; apunta a `docs/reports/` si hubo informe formal.>
```

## Reglas

- Un tema por archivo; no mezclar sesiones distintas.
- En español, breve y factual; sin transcribir salidas largas de terminal.
- Si el bug se resuelve, marcar **Estado: resuelto** y enlazar el commit o
  el informe de `docs/reports/`.
