# Documentación de Noa

**Empieza por [GUIA_NOA.md](GUIA_NOA.md)** — la guía completa: qué es Noa,
instalación, el lenguaje de punta a punta, memoria, biblioteca, el
compilador, problemas frecuentes y limitaciones, con ejemplos que compilan.

Para ir al detalle de un tema, el manual se desglosa en tres piezas:

| Documento | Contenido |
|---|---|
| [REFERENCIA.md](REFERENCIA.md) | Tipos, sintaxis, operadores, contratos, imports y FFI. |
| [GUIAS.md](GUIAS.md) | Instalación, primer programa, CLI, biblioteca `Lib::` y enlace con C. |
| [LIMITACIONES.md](LIMITACIONES.md) | Errores habituales, cobertura incompleta y cómo reportar problemas. |

Además, en esta misma carpeta:

- [wiki/](wiki/README.md) — wiki colectiva: conceptos, guías y arquitectura en profundidad.
- [log/](log/README.md) — bitácora de sesiones y bugs detectados.
- [reports/](reports/README.md) — informes formales (revisión de parches, diagnósticos, estado).

## Alcance

Noa está en desarrollo. El compilador analiza el programa, aplica análisis
semántico, de propiedad (noaDO) y verificación matemática, y genera un
ejecutable mediante NC → LLVM IR → `clang`. La cadena de compilación es:

```text
fuente .noa → análisis → NC tipado → LLVM IR (.ll) → clang → ejecutable
```

NC es la representación intermedia propia del proyecto. Cuando el manual y
el compilador discrepen, la autoridad es el error explícito que emite el
compilador; consulta [LIMITACIONES.md](LIMITACIONES.md).

## Uso rápido

```sh
cargo build --bin noac
./target/debug/noac run programa.noa
```

La biblioteca estándar vive en `lib/` y se importa explícitamente con
`import Lib::nombre;`. Nada se inyecta automáticamente.
