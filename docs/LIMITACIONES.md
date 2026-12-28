# Limitaciones y diagnóstico

Estado real del compilador y errores habituales. Noa es experimental:
una compilación exitosa no es una garantía de seguridad de memoria ni de
corrección del programa.

## Errores habituales

### `clang` no está disponible

Instala una distribución de clang compatible y confirma que
`clang --version` funciona desde el mismo entorno que ejecuta Noa.

### No se encuentra una función de módulo

Comprueba que importaste con `import Lib::nombre;` y que los tipos
estáticos coinciden con una variante de la familia. Errores frecuentes
de la biblioteca:

- `módulo Lib::x no encontrado` — la ruta no corresponde a un archivo
  `.noa` ni a una carpeta con `mod.noa`.
- `import ambiguo` — coexisten la carpeta con `mod.noa` y el archivo
  homónimo.
- `función ... está definida dos veces con la misma firma` — dos unidades
  cargadas declaran la misma función con tipos idénticos; usa nombres
  distintos entre paquetes.
- `función privada de la librería: ...` — el nombre pertenece a un helper
  interno; llama a la `pub fn` del archivo.
- `no hay variante única para (...)` — la llamada a una sobrecarga no
  coincide con una sola firma.

Para funciones externas revisa el símbolo y las opciones `--link` /
`--link-lib`.

### Tipo incompatible

Revisa el tipo de la variable, los argumentos y el retorno. Los literales
enteros suelen inferirse como `i64`; usa una conversión explícita
(`Str`, `Int`, `Float`, `Bool`) cuando corresponda.

### El backend rechaza una construcción

La gramática puede reconocer una construcción que aún no está disponible
en LLVM. Reduce el programa y sustituye temporalmente la construcción por
funciones, variables, `if` o `while` compatibles. No quites la validación
para ocultar el error.

### Fallo durante el enlace

Comprueba que el archivo existe, que la arquitectura coincide y que la
biblioteca está presente. Si el símbolo lo proporciona C++, asegúrate de
exportarlo con ABI C cuando la declaración Noa usa `extern "C"`.

## Cobertura incompleta

Áreas con limitaciones conocidas hoy:

- Arrays, colecciones y memoria dinámica de primera clase (la biblioteca
  usa manejadores opacos basados en C).
- Módulos propios del usuario con resolución completa de dependencias
  (solo `lib/`).
- Iteración `for` sobre colecciones (solo se admiten rangos numéricos).
- Payloads de enum `string` o compuestos e interoperabilidad de
  structs/enums mediante `extern "C"`.
- Los targets `[lib]` generan `.a` y `.so` solo en Linux; los consumidores
  Noa deben declarar manualmente las firmas exportadas con `extern "C"`.
- Sombreado de una variable exterior en un bloque anidado; el análisis
  noaDO aún impone límites.
- Postcondiciones (`post`) demostradas y verificación matemática general.
- Propiedad/borrow completos y garantías formales de memoria.
- Diagnósticos con ubicación precisa, depurador y soporte maduro de
  editor.
- APIs de sistema y biblioteca estándar portable sin dependencias C.
- `Lib::ncgame` depende de SDL2 y SDL2_image, mantiene un único contexto SDL
  global y no debe compartir el ciclo de vida con `Lib::zgx`.

Las limitaciones cambian a medida que se desarrolla el compilador. El
diagnóstico emitido por la revisión compilada es la autoridad para saber
si una forma concreta se acepta; que se acepte no significa que tenga una
garantía de seguridad completa.

## Contratos y verificación

- `req` se comprueba en ejecución; `post` no está implementado y hace
  rechazar la función.
- El verificador matemático analiza terminación de `while` y
  postcondiciones de formas concretas; no demuestra propiedades generales.
- `--no-sema`, `--no-naodo`, `--no-verify` y `--force` sirven para
  diagnosticar el compilador, no para esquivar errores en código real.

## Seguridad de memoria

noaDO sigue recursos y movimientos en casos concretos; no modela todos
los alias, ciclos de vida, referencias, buffers ni fronteras FFI. Para
código sensible a memoria:

1. Mantén activas las comprobaciones.
2. Valida cadenas, identificadores y resultados de APIs nativas.
3. Libera recursos según el documento del módulo y evita duplicar la
   liberación.
4. Prueba con entradas válidas, inválidas y límites numéricos.
5. Revisa la implementación C enlazada y usa sanitizadores en ese código.

## Cómo reportar un problema reproducible

Incluye la versión o commit de Noa, sistema y versión de clang, el
archivo `.noa` mínimo, el comando usado y la salida observada. Si el
problema es de compilación, adjunta `.nc` y `.ll`
(`--emit-nc`/`--emit-ll --keep-temps`). No incluyas credenciales ni
datos privados.

Los hallazgos y revisiones de las IAs se guardan en
[`reports/`](reports/README.md) y la bitácora de sesiones en
[`log/`](log/README.md).
