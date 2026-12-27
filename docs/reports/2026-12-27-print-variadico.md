# Impresión variádica en `Lib::print`

- **Fecha:** 2026-12-27
- **Tipo:** revisión de parche
- **Área:** biblioteca estándar, resolución de imports y bajada a NC
- **Relacionado:** `lib/print.noa`

## Resumen

`Lib::print` acepta ahora cualquier cantidad de argumentos primitivos y los
imprime concatenados, sin separadores implícitos. Se conservó la sobrecarga
local de tres cadenas y se añadió una prueba que cubre ambas rutas.

## Hallazgos

- `lib/print.noa:2` declara la entrada variádica; la bajada en `src/nc/ir.rs:777`
  emite una llamada a `printf` por argumento con el formato correspondiente,
  promoviendo `bool` a `i32` para la ABI variádica.
- `src/commands/common.rs:1488` resuelve llamadas de aridad variable a la entrada
  base de `Lib::print`; `src/semantic/type_checker.rs:313` comprueba también los
  argumentos variádicos y rechaza tipos agregados no admitidos.
- `lib/print_string.noa:3` conserva la variante existente de tres cadenas y ya
  no declara el tipo de retorno `void`, que no es válido en esa posición.
- `tests/language.rs:50` verifica cadenas, enteros de distintos anchos, `float`,
  `bool` y la sobrecarga de tres cadenas.

## Verificación

- `cargo build`: correcto.
- `cargo test`: correcto; 38 pruebas unitarias y 37 de lenguaje.
- `python3 tests/security_memory.py`: correcto; cero fallos.
- `cargo fmt -- --check`: detecta diferencias de formato ya presentes en varios
  archivos con cambios locales; no se aplicó formato global para evitar tocar
  cambios ajenos.
- `git diff --check`: señala un salto en blanco final preexistente en
  `.gitignore:6`, fuera del alcance del parche.

## Recomendaciones

Los valores `struct` y `enum` siguen sin estar admitidos por `print`; conviértelos
explícitamente a una representación imprimible antes de pasarlos.
