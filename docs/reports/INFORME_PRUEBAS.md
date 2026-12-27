# Informe de pruebas de noa

**Fecha:** 23 de diciembre de 2026  
**Repositorio:** versión presente en el espacio de trabajo durante la ejecución  
**Entorno medido:** Linux x86_64, Ubuntu, Rust 1.98.0, clang 21.1.8

## Resumen

La batería existente de pruebas automatizadas terminó sin fallos. El benchmark de bucle de suma terminó correctamente en noa, C, C++, Rust y Python, con la misma salida calculada. En la ejecución actual y con las opciones predeterminadas del benchmark, el ejecutable noa tuvo una mediana de ejecución de 2,06 ms.

Estos datos solo describen lo ejecutado. No demuestran rendimiento general, seguridad de memoria, ausencia de fugas ni equivalencia de capacidades con Rust o C++. En particular, el análisis noaDO no implementa todavía un comprobador completo de préstamos. El resultado no justifica afirmar que noa sea seguro para producción ni que esté optimizado de forma general.

## Pruebas funcionales

Comando ejecutado:

```sh
cargo test -- --test-threads=1
```

Resultado actual: **correcto, 0 fallos**. Cargo informó:

- 9 pruebas de biblioteca.
- 9 pruebas para el binario principal (incluye las pruebas unitarias de los módulos compilados en ese binario).
- 19 pruebas de integración en `tests/language.rs`.
- 0 pruebas de documentación.

Las pruebas cubren argumentos/configuración, resolución y visibilidad de módulos, literales enteros y rangos, rechazo de sintaxis/tipos incorrectos, llamadas tipadas, `main` vacío, anchura/signo de `i32`/`u32`/`u64`, compilación/ejecución de funciones, `break`/`continue`, aserciones, primitivas `Lib::core`, módulos `Lib::io`, `Lib::str` y `Lib::collections`, matemáticas noa, biblioteca de tiempo y JSON. Hay pruebas repetidas entre los objetivos de biblioteca y binario; no deben interpretarse como casos independientes.

La compilación de pruebas emitió advertencias de código no usado. Entre ellas aparecen funciones/estados de préstamos de noaDO que no se invocan (`borrow_immutable`, `borrow_mutable` y otros), y estados `Borrowed`, `Moved` y `Dropped` que no se construyen. Esto es relevante para evaluar el alcance real de la verificación de memoria.

## Rendimiento

Comando ejecutado:

```sh
python3 benchmarks/compare_languages.py --runs 5 --iterations 100000
```

La tabla muestra medianas de cinco ejecuciones. Tiempos en milisegundos:

| Lenguaje | Compilación/preparación | Ejecución |
|---|---:|---:|
| C | 92,66 | 2,30 |
| C++ | 777,38 | 3,74 |
| Rust | 136,19 | 3,34 |
| Python | 115,24 | 54,65 |
| noa | 184,90 | 2,06 |

Todos los programas calcularon `4 999 950 000`, que es `n × (n − 1) / 2` para 100 000 iteraciones. No se midió dispersión ni se repitió en otros equipos.

### Cómo leer la comparación

- C, C++, Rust y noa se compilaron sin optimización (`-O0` para C/C++/noa; Rust usa el nivel predeterminado de `rustc`, sin `-O`). Python mide `py_compile` como preparación de bytecode, no compilación nativa.
- El tiempo de ejecución incluye crear un proceso nuevo y escribir la respuesta en stdout. Los lenguajes usan APIs de salida diferentes, por lo que la diferencia submilisegundo entre noa y los demás no permite aislar el costo del bucle.
- El benchmark usa un único bucle entero, no mide llamadas, asignaciones, carga, memoria, compilaciones en frío controladas ni escalado con tamaños distintos. El tiempo de compilación de C++ varía con cabeceras y cachés.
- Por tanto, la lectura válida es: **en esta ejecución puntual, noa completó este caso de prueba**. No es una clasificación de velocidad de lenguajes ni evidencia de que noa supere a C o Rust en general.

## Pruebas adversariales de memoria

Se añadió el probe reproducible `python3 tests/security_memory.py`. Comprueba qué programas acepta noaDO y compila el LLVM IR generado junto con el backend JSON C usando AddressSanitizer. Para este último paso el probe apaga LeakSanitizer (`detect_leaks=0`), porque su inicialización falla en el entorno restringido con “LeakSanitizer has encountered a fatal error”.

Resultado observado:

| Caso | Resultado |
|---|---|
| Parsear JSON y liberar la raíz una vez | AddressSanitizer pasa. |
| Mover `first` a `second`, volver a mover `first` y usarlo | noaDO lo rechaza como uso de un valor movido. |
| Pasar `value` como `borrow` y `bmut` en la misma llamada | noaDO lo rechaza por préstamos conflictivos. |
| Obtener un hijo JSON, liberar la raíz y consultar el hijo | AddressSanitizer pasa; el handle vencido devuelve tipo `0`. |
| Obtener un hijo JSON, liberar el hijo y consultar la raíz | AddressSanitizer pasa; todos los handles del documento quedan invalidados. |
| Liberar la raíz dos veces | AddressSanitizer pasa; la segunda liberación no hace nada. |
| Transformar cadenas y liberar resultados de `Lib::str` | AddressSanitizer pasa para `trim`, `to_upper` y `substr` liberados con `str.free`. |
| Usar y liberar handles de `Lib::collections` | AddressSanitizer pasa para lista, mapa y conjunto; liberar el mismo handle dos veces no accede al recurso liberado. |
| Leer y liberar un buffer de `Lib::io` | AddressSanitizer pasa para el buffer de `read_text` liberado con `io.free`. |

Se corrigió el rastreador noaDO para marcar el origen como movido y crear el recurso del nuevo propietario; también comprueba alias entre parámetros `borrow`/`bmut` en llamadas. Se corrigió el backend JSON: ahora usa handles enteros monotónicos en una tabla y elimina los handles de un documento antes de liberar su árbol. Las cuatro rutas de memoria instrumentadas pasan bajo AddressSanitizer, incluidas consultas con handles vencidos y doble liberación.

La prueba limpia de parsear/liberar muestra que esa ruta concreta no reportó un acceso inválido con AddressSanitizer. **No es una prueba de ausencia de fugas**: LeakSanitizer no pudo ejecutarse. Tampoco se verificaron dobles liberaciones de raíz, entradas malformadas a escala, asignaciones fallidas, fuzzing o concurrencia.

Además, el estado del código apoya estas reservas:

- El comentario de noaDO describe el modelo como simplificado.
- En el verificador, parámetros `borrow` y `bmut` no registran un préstamo activo; se indica que el sitio de uso queda pendiente de una validación simplificada.
- Cargo advierte que los métodos centrales del comprobador de préstamos no se usan.
- El backend enlaza módulos C y dependencias externas, que pueden tener sus propios riesgos de memoria.

Así que noaDO puede servir como comprobación inicial de ciertos movimientos de recursos, pero hoy no equivale al borrow checker de Rust ni prueba seguridad completa de memoria. Los dos casos estáticos adversariales ahora se rechazan; esto no cubre todos los aliasados, flujos de control ni usos de recursos.

## Alcance funcional observado y pendientes

El proyecto sí tiene pruebas ejecutables de tipos básicos, funciones, llamadas, control de flujo, importaciones selectivas, JSON y reloj. Sin embargo, la gramática por sí sola no certifica que cada construcción esté soportada de extremo a extremo. `struct`, `enum`, `match`, `for`, préstamos y varias sentencias no cuentan aquí con cobertura funcional completa. La verificación matemática también documenta un alcance acotado y no debe considerarse un demostrador general de contratos.

La suite actual es una base útil, pero limitada: 19 pruebas de integración. No establece cobertura exhaustiva, compatibilidad de ABI amplia, estabilidad de errores, comportamiento ante entradas maliciosas, concurrencia ni corrección para todos los tipos y combinaciones sintácticas.

## Conclusión

**Calidad demostrada por estas pruebas:** el compilador pasa su suite y ejecuta los ejemplos cubiertos; el benchmark confirma una ejecución correcta de un bucle sencillo.  
**Rendimiento:** prometedor en esa carga concreta, pero todavía sin evidencia suficiente para declarar que noa sea más rápido que C/C++/Rust en términos generales.  
**Seguridad de memoria:** no demostrada; los casos JSON y los dos probes estáticos actuales pasan, pero LeakSanitizer no pudo inicializarse y la cobertura de noaDO sigue siendo parcial.  
**Recomendación de uso:** adecuado para experimentación y desarrollo del lenguaje; no hay base en estas pruebas para recomendarlo en software donde la seguridad de memoria sea un requisito garantizado.

## Reproducción

Desde la raíz del repositorio, con Cargo, Python 3, clang, compiladores C/C++ y rustc instalados:

```sh
cargo test -- --test-threads=1
python3 benchmarks/compare_languages.py --runs 5 --iterations 100000
python3 tests/security_memory.py
```

El benchmark acepta `NOA_BIN=/ruta/al/noa` para seleccionar otro ejecutable noa. Los números pueden cambiar con sistema, hardware, carga y versiones de compilador.
