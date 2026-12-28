# Revisión de implementación de `Lib::ncgame`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** biblioteca estándar, parser e imports
- **Relacionado:** [`../log/2026-12-27-lib-ncgame.md`](../log/2026-12-27-lib-ncgame.md)

## Resumen

Se añadió `Lib::ncgame` como API `.noa` anidada sobre un driver SDL2 en C.
El compilador ahora resuelve llamadas como `ncgame.display.init(...)` e
inlinea constantes públicas `pub const` de módulos antes de semántica. El
enlazado de `ncgame` añade el driver y SDL2/SDL2_image automáticamente.

## Hallazgos

- [lib/ncgame/core/display/mod.noa](../../lib/ncgame/core/display/mod.noa)
  y sus submódulos exponen display, eventos, scancodes, dibujo, texturas y
  tiempo; [lib/ncgame/driver/_ncgame.c](../../lib/ncgame/driver/_ncgame.c)
  mantiene el estado SDL y
  [lib/ncgame/driver/_ncgame.h](../../lib/ncgame/driver/_ncgame.h) declara
  la frontera FFI.
- `src/parser/parser.rs:824` compone nombres de llamada con varios
  segmentos; `src/parser/ast.rs:30` incorpora declaraciones `const` con
  tipo explícito.
- `src/commands/common.rs:965` resuelve imports anidados;
  `src/commands/common.rs:1741` forma los miembros públicos y
  `src/commands/common.rs:1813` sustituye constantes literales respetando
  nombres locales. El mismo resolver añade SDL2_image al enlazado al detectar
  unidades `ncgame`.
- El ciclo de vida SDL es global; `Lib::ncgame` no debe combinarse con el
  ciclo de vida de `Lib::zgx` en el mismo proceso.

## Verificación

- `cargo build`: correcto.
- `cargo test --lib`: 39 pruebas correctas.
- `cargo test --test ncgame`: correcto con SDL2_image extraído temporalmente
  y `SDL_VIDEODRIVER=dummy`; verificó ventana, renderizado, textura BMP,
  reloj, scancode y cierre.
- `clang -std=c11 -Wall -Wextra -Werror -fsyntax-only
  lib/ncgame/driver/_ncgame.c`: correcto.
- `python3 tests/security_memory.py`: correcto, cero fallos.
- `cargo test`: bloqueado por los autoarchivos preexistentes ausentes
  `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.
- `cargo fmt --check` completo sigue señalando formato previo en archivos
  ajenos a este cambio; los archivos Rust nuevos/modificados fuera de
  `common.rs` pasan `rustfmt --check`.

## Recomendaciones

Instala `libsdl2-image-dev` antes de enlazar programas que importen
`Lib::ncgame`. En esta sesión no se instaló porque un `apt full-upgrade`
concurrente mantenía el bloqueo de `dpkg`; la prueba se ejecutó con una
extracción temporal de los paquetes.
