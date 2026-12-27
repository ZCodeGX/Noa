# Documentación de las bibliotecas estándar

- **Fecha:** 2026-12-27
- **Tipo:** revisión de documentación
- **Área:** `docs/wiki/lib/`
- **Relacionado:** índice de [`docs/wiki/lib/README.md`](../wiki/lib/README.md)

## Resumen

Se creó un catálogo navegable para las bibliotecas importables de `lib/`.
Contiene un índice global, un `README.md` por módulo y artículos temáticos con
firmas, ejemplos, representación interna, memoria, errores y límites conocidos.

## Hallazgos

- El índice agrupa 20 módulos o submódulos: las familias individuales de la
  raíz, ocho paquetes de nivel superior y `math::trig`.
- Se documentaron las funciones públicas de conversiones, listas, diccionarios,
  cadenas, entrada/salida, matemáticas, JSON, sistema, tiempo y `zgx`.
- Cada artículo incluye un enlace de retorno emoji `[⬅️]` que lleva al índice
  de su biblioteca. Los enlaces son Markdown relativo, portable en GitHub y
  VS Code; no dependen de JavaScript ni del historial del navegador.
- Se corrigió la frase obsoleta sobre la aridad de `print` en
  `docs/GUIA_NOA.md`.

## Verificación

- Comprobación automática de los 65 archivos Markdown de `docs/`: los 44
  archivos de `docs/wiki/lib/` incluyen 21 índices `README.md` en 20 carpetas
  de biblioteca; todos los enlaces relativos resuelven y los artículos
  incluyen el botón de retorno.
- Revisión de referencias en `docs/wiki/README.md` y `map.txt`.
- No se ejecutó build ni suite de pruebas: los cambios son documentación.

## Recomendaciones

Revisar los artículos junto con futuras modificaciones de `lib/`, especialmente
contratos de memoria y estados de error de los runtimes C.
