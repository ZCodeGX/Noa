# Plan de instalación con Cargo y biblioteca embebida

**Fecha:** 2026-12-28  
**Estado:** completado  
**Alcance:** instalar los bins `noa` y `noac` mediante `cargo install --path .`
sin que el usuario tenga que configurar la ubicación de `lib/`.

## Diseño aplicado

- `build.rs` embebe todos los archivos de `lib/` en el binario y genera un
  identificador de contenido; los cambios en `lib/` disparan la reconstrucción.
- `src/bundle.rs` resuelve `NOA_LIB`, rutas junto al ejecutable, extracción al
  directorio de datos del usuario y fallback al checkout.
- La extracción usa un directorio identificado por bundle para no reemplazar
  archivos que otra versión del compilador pueda estar utilizando.
- La ayuda CLI, README y guías documentan `cargo install --path .`.

## Estado

| Fase | Contenido | Estado |
|---|---|---|
| A | Generación de bundle en build y resolución/extracción en runtime | ✅ |
| B | Tests unitarios para orden de rutas, override y extracción | ✅ |
| C | Ayuda CLI y manuales de instalación actualizados | ✅ |
| D | Informe, wiki, mapa y versión 0.9.0 sincronizados | ✅ |

## Verificación

Los comandos y resultados ejecutados para este parche están registrados en
[`docs/reports/2026-12-28-instalacion-cargo-install.md`](../reports/2026-12-28-instalacion-cargo-install.md).
