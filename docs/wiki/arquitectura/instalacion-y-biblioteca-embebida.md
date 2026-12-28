# Instalación y biblioteca estándar embebida

> Cómo `cargo install --path .` distribuye `noa`/`noac` con `lib/` y cómo el
> compilador encuentra los archivos estándar sin configuración manual.

## Contenido

`cargo install` instala los ejecutables, pero no copia los archivos fuente
del repositorio. Noa resuelve esto embebiendo el contenido de `lib/` al
compilar el crate:

- [`build.rs`](../../../build.rs) recorre los archivos regulares de `lib/`,
  los ordena y genera `OUT_DIR/lib_bundle.rs`, con `include_bytes!` para cada
  ruta relativa.
- El mismo script genera `BUNDLE_ID`, un FNV-1a de rutas y contenidos.
  `cargo:rerun-if-changed=lib` fuerza la reconstrucción si cambia la
  biblioteca estándar.
- [`src/bundle.rs`](../../../src/bundle.rs) extrae esos bytes bajo
  `$XDG_DATA_HOME/noa/lib/<BUNDLE_ID>` o `~/.local/share/noa/lib/<BUNDLE_ID>`.
  El archivo `.bundle_id` y la presencia de los archivos permiten reutilizar
  una extracción válida. Los directorios identificados por bundle no se
  reemplazan, así una versión ya iniciada no pierde archivos si otra se
  ejecuta a la vez.

## Resolución de la biblioteca

`lib_root()` comprueba las fuentes en este orden:

1. `NOA_LIB`, si apunta a una raíz válida que contiene `print.noa`.
2. `lib/` junto al ejecutable.
3. `../share/noa/lib` respecto al ejecutable.
4. El bundle embebido extraído al directorio de datos del usuario.
5. `CARGO_MANIFEST_DIR/lib`, como fallback si sigue disponible el checkout.

La raíz elegida se usa para resolver `import Lib::...` y para localizar
recursos de enlace como `lib/ncgame/driver`. Si el programa no tiene imports
`Lib::`, no se resuelve ni extrae la biblioteca. En caso contrario, la
extracción solo ocurre cuando las opciones anteriores no proporcionan una raíz.

## Instalar

Desde la raíz del checkout:

```sh
cargo install --path .
noac help
```

Cargo instala ambos bins (`noa` y `noac`) en su directorio de binarios, que
debe estar en `PATH`. No se requiere `NOA_LIB` para una instalación normal.

## Límites y advertencias

- Los cambios en `lib/` requieren recompilar el crate para actualizar los
  bytes embebidos.
- Cada `BUNDLE_ID` queda en su propio directorio de datos para no reemplazar
  una biblioteca que otra versión del compilador todavía esté usando.
- FNV-1a identifica cambios para la caché; no es una firma criptográfica.
- Los enlaces simbólicos en `lib/` hacen fallar el build script en vez de
  incluir silenciosamente archivos externos al árbol.

## Relacionado

- Manual: [`docs/GUIAS.md`](../../GUIAS.md)
- Código: [`build.rs`](../../../build.rs), [`src/bundle.rs`](../../../src/bundle.rs),
  [`src/commands/common.rs`](../../../src/commands/common.rs)
- Otros artículos: [`diagnósticos estilo rustc`](diagnosticos-estilo-rustc.md)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-28
