# wiki/ — Wiki colectiva de Noa

Conocimiento compartido del lenguaje y su compilador, en piezas cortas y
reutilizables. **No es el manual de usuario** (`REFERENCIA.md`,
`GUIAS.md` y `LIMITACIONES.md` de esta misma carpeta `docs/`): el manual
describe
cómo usar Noa de punta a punta; la wiki explica el *por qué* y el *cómo
funciona por dentro*, con la profundidad que el manual no da.

Cualquier IA o humano puede añadir artículos siguiendo las convenciones.

## Estructura

Además de las secciones temáticas, [`lib/`](lib/README.md) contiene índices y
artículos navegables de cada módulo de la biblioteca estándar.

```
wiki/
├── README.md        ← este índice
├── plantilla.md     ← copiar para cada artículo nuevo
├── conceptos/       ← conceptos del lenguaje explicados en profundidad
│   └── README.md
├── guias/           ← recetas: "cómo hacer X en Noa"
│   └── README.md
├── arquitectura/    ← internals: etapas del compilador, NC, noaDO, LLVM
└── lib/             ← bibliotecas estándar, con índice y artículos por módulo
    └── README.md
```

| Sección | Contenido | Ejemplo |
|---|---|---|
| `conceptos/` | Ideas del lenguaje con ejemplos y límites actuales | `propiedad-y-prestamos.md` |
| `guias/` | Tareas concretas paso a paso | `añadir-funcion-a-lib.md` |
| `arquitectura/` | Cómo funciona el compilador por dentro | `pipeline-de-compilacion.md` |
| `lib/` | Índices y artículos por biblioteca estándar `Lib::` | `lib/list/README.md` |

## Convenciones de artículo

- Archivo en `snake_case.md` dentro de su sección.
- Título en español; empezar con `# Título` y una frase de resumen.
- Copiar `plantilla.md` y rellenar sus secciones.
- Enlazar a los capítulos del manual (`../`) para lo básico y a
  `archivo:línea` del código para lo profundo. No duplicar el manual.
- Al final, **Estado** y **Última revisión** (fecha) para saber si el
  artículo sigue vigente; si el compilador cambia, actualizar el artículo
  o marcarlo obsoleto, no borrarlo.
- Todo en inglés no: en español, como el resto del repo.

## Cómo contribuir (flujos para IA)

1. Al terminar un parche no trivial: si apareció conocimiento nuevo
   (una regla, un límite, una trampa), crear o actualizar el artículo
   correspondiente y anotarlo en el informe (`../reports/`).
2. Al detectar un bug: documentar en `../log/`; si la lección es durable
   (por qué el diseño es así), promoverla a `conceptos/`.
3. Un artículo nuevo se registra en la tabla del presente `README.md`.
