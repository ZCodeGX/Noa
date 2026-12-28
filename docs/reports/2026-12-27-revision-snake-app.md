# Implementación de Snake en la aplicación de ejemplo

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** `app/main.noa`, `Lib::ncgame`
- **Relacionado:** solicitud del usuario para crear un Snake básico con SDL2

## Resumen
Se sustituyó la aplicación anterior por un Snake jugable construido sobre `Lib::ncgame`. El juego permite controlar la serpiente con flechas o WASD, comer comida aleatoria, crecer y terminar por colisión con paredes o consigo misma.

## Hallazgos
- `app/main.noa:120` inicializa SDL, prepara la serpiente y ejecuta el bucle de juego con lectura de eventos y limitación de FPS.
- `app/main.noa:22` comprueba colisiones y permite avanzar sobre la celda de la cola cuando esta se mueve en el mismo turno.
- `app/main.noa:16` reemplaza las celdas de la lista circular liberando antes el string anterior; al salir, `main` libera todos los elementos y destruye la lista.
- El juego requiere el verificador desactivado porque su bucle interactivo no tiene terminación estática demostrable.

## Verificación
- `./target/debug/noa build app/main.noa --no-verify --ll-only` — correcto; generó NC y LLVM IR.
- `cargo build` — correcto.
- `cargo test --lib` — 39 pruebas pasaron.
- `python3 tests/security_memory.py` — pasó, sin fallos.
- `cargo test` — no pudo compilar el target `language` porque faltan `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.
- El enlace nativo falla porque falta `SDL2/SDL_image.h`. Se intentó instalar `libsdl2-image-dev`, pero dpkg está bloqueado por otro `apt full-upgrade` activo; no se interrumpió ese proceso.

## Recomendaciones
Cuando termine la actualización activa de apt, instala `libsdl2-dev` y `libsdl2-image-dev` según `docs/GUIAS.md` y compila sin `--ll-only`.
