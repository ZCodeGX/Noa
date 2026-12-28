# arquitectura/

Cómo funciona el compilador por dentro: etapas, representaciones
intermedias y decisiones de diseño.

Artículos (añadir filas al contribuir):

| Artículo | Estado | Última revisión |
|---|---|---|
| [Compilar .nc directamente](nc-directo.md) (formato `.nc`, `--ll-only`) | vigente | 2026-12-27 |
| [Diagnósticos estilo rustc](diagnosticos-estilo-rustc.md) (`Location`, render, notas) | vigente | 2026-12-28 |
| [Instalación y biblioteca estándar embebida](instalacion-y-biblioteca-embebida.md) (`cargo install`, `lib/`, bundle) | vigente | 2026-12-28 |
| [Manifiestos y bibliotecas nativas](manifiestos-y-bibliotecas-nativas.md) (`[[bin]]`, `[lib]`, ABI C) | vigente | 2026-12-28 |
| _(pendiente)_ pipeline completo `Lexer → … → clang` | — | — |
| _(pendiente)_ NC: la IR propia y su optimizador `--nc-O*` | — | — |
| _(pendiente)_ noaDO: ownership, scopes y merge de caminos | — | — |
| _(pendiente)_ resolución de imports `Lib::` y familias de variantes | — | — |

Plantilla: [`../plantilla.md`](../plantilla.md).
El punto de partida es `map.txt` (mapa de funciones) y
`src/commands/common.rs:254` (`build`).
