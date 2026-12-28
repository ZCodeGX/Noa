# Manifiestos de proyecto y bibliotecas nativas

> Resumen en una frase: explica cómo `noa.toml` selecciona los targets y cómo
> el backend construye una biblioteca C ABI compartida y estática.

## Contenido

`noa build` y `noa run` sin archivo de entrada leen `noa.toml` desde el
directorio actual o una carpeta superior. `[package]` identifica el proyecto;
cada `[[bin]]` declara un ejecutable `.noa` o `.nc`; `[lib]` declara una
biblioteca nativa cuyo fuente es `.noa`. `noa build` produce todos los bins y
la biblioteca si existe. `noa run` usa un bin único o requiere `--bin nombre`.

El parser restringido del manifiesto se encuentra en
[`common.rs`](../../../src/commands/common.rs): interpreta las tablas de
paquete, build, binarios, biblioteca y dependencias sin incorporar una
dependencia TOML al compilador. `target_dir` y `output_dir` son alias; cada
bin puede sobrescribir opciones de build.

Las funciones exportadas se definen explícitamente como:

```noa
pub extern "C" fn doble(n: i64) -> i64 {
    return n * 2;
}
```

La distinción entre declaración FFI y definición se hace en
[`parser.rs`](../../../src/parser/parser.rs). El bin consumidor declara la
misma firma con `extern "C" fn doble(n: i64) -> i64;`. El backend conserva
internas las demás funciones de `[lib]`, produce `.a` y `.so` en Linux y
enlaza el bin contra el archivo estático del mismo proyecto.

La construcción de la biblioteca crea un objeto PIC, lo empaqueta con `ar` y
genera la variante compartida con `clang`; la selección de visibilidad LLVM
está en [`ir_generator.rs`](../../../src/llvm/ir_generator.rs).

## Límites y advertencias

- Solo se generan bibliotecas nativas en Linux.
- El consumidor Noa repite manualmente las firmas FFI; no se genera un módulo
  ni un header automáticamente.
- Las firmas deben coincidir exactamente con las funciones exportadas.
- La extensión `.nc` solo se admite para targets `[[bin]]`, no para `[lib]`.

## Relacionado

- Manual: [`Proyectos y noa.toml`](../../GUIA_NOA.md#15-proyectos-y-noatoml)
- Manual de comandos: [`GUIAS.md`](../../GUIAS.md)
- Limitaciones: [`LIMITACIONES.md`](../../LIMITACIONES.md)
- Código: [`common.rs`](../../../src/commands/common.rs),
  [`parser.rs`](../../../src/parser/parser.rs),
  [`ir_generator.rs`](../../../src/llvm/ir_generator.rs)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-28
