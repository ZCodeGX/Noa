# Informe técnico de Noa

**Fecha:** 23 de diciembre de 2026  
**Estado revisado:** prototipo experimental con compilación y ejecución funcionales para casos limitados.

## Conclusión ejecutiva

La revisión actual ya supera el bloqueo que impedía generar ejecutables: `fn main() {}` compila, se ejecuta y termina con código 0. La suite Rust pasa completamente y los casos instrumentados de JSON pasan con AddressSanitizer.

Noa tiene una arquitectura reconocible y una cobertura básica de extremo a extremo, pero todavía no ofrece garantías de seguridad de memoria ni un compilador completo. Lo considero adecuado para experimentación y desarrollo del lenguaje, no para software real donde se requieran garantías fuertes.

## Qué se comprobó

- `cargo build --bin noa`: compila correctamente. Se mantienen 22 advertencias de código sin usar.
- `cargo test -- --test-threads=1`: pasan 18 pruebas unitarias —9 del binario principal y 9 de la biblioteca—, más 15 pruebas de integración y 0 pruebas de documentación.
- El caso `fn main() {}` genera LLVM IR válido y produce un ejecutable con salida de estado 0.
- Las pruebas de integración cubren funciones, tipos `i32`/`u32`/`u64`, bucles, `break`/`continue`, aserciones, módulos, tiempo, matemáticas y JSON.
- `python3 tests/security_memory.py`: pasan los dos probes estáticos de noaDO y los cuatro probes ASan de JSON.
- `npm --prefix editors/vscode test`: pasan las 6 pruebas de la extensión.
- `python3 benchmarks/compare_languages.py --runs 5 --iterations 100000`: Noa produce la salida esperada en una ejecución puntual; los tiempos no son una comparación general de rendimiento.

Los datos se probaron con Rust 1.98.0, clang 21.1.8 y Node.js 24.21.0 en Linux x86_64.

## Problemas principales

| Prioridad | Hallazgo | Evidencia y consecuencia |
|---|---|---|
| **Alta** | **noaDO sigue siendo un comprobador parcial.** | Los métodos centrales de movimientos y préstamos existen, pero Cargo indica que varios no se utilizan en el flujo normal. Las pruebas rechazan doble movimiento y préstamos `borrow`/`bmut` conflictivos, pero no demuestran corrección ante todos los caminos, aliasados ni ciclos de vida. |
| **Alta** | **El verificador matemático es limitado.** | La implementación describe el análisis como simplificado y usa heurísticas acotadas para terminación y contratos. No debe presentarse como un demostrador matemático general. |
| **Media** | **La gramática anuncia más de lo que el backend implementa.** | `for`, `match`, `struct`, `enum`, `elif` y postcondiciones se rechazan explícitamente o no tienen soporte de ejecución completo. Véase [`src/llvm/ir_generator.rs`](../../src/llvm/ir_generator.rs). |
| **Media** | **La semántica y la ABI de enteros necesitan más cobertura.** | `i32`, `u32`, `u64` e `i64` tienen pruebas básicas y el backend diferencia comparaciones y divisiones con signo. Todavía hacen falta casos adicionales de límites, conversión, desbordamiento, ABI externa y operaciones aritméticas. |
| **Media** | **La sintaxis tiene límites conocidos.** | El lexer admite identificadores ASCII y necesita revisar reglas de identificación y puntos numéricos para evitar discrepancias con la gramática. Véase [`src/lexer/lexer.rs`](../../src/lexer/lexer.rs). |
| **Media** | **La seguridad de memoria está solo parcialmente instrumentada.** | Las rutas JSON probadas pasan ASan, pero no se ejecutó LeakSanitizer ni fuzzing. Además, módulos C externos pueden tener riesgos independientes del analizador noaDO. |

## Lo que sí está bien encaminado

- La arquitectura separa lexer, parser, AST, análisis semántico, NC, backend LLVM y CLI. El flujo está documentado en [`README.md`](../README.md).
- El backend ya genera ejecutables válidos para funciones, bucles, ramas y llamadas a biblioteca.
- Las pruebas de ejecución usan salida observable y cubren casos reales, no solo la generación de texto IR.
- La biblioteca incluye implementaciones probadas de módulos de sistema, tiempo, matemáticas y JSON.
- El verificador rechaza explícitamente características no implementadas en lugar de producir resultados ambiguos.
- La extensión de VS Code ofrece resaltado, snippets y completado con seis pruebas que pasan.
- El manual reconoce límites de memoria, contratos y módulos: [`LIMITACIONES.md`](../LIMITACIONES.md).

## Resultado de seguridad

Las cuatro rutas JSON y los dos casos estáticos de noaDO pasan:

- Doble movimiento y alias mutable conflictivo son rechazados.
- Parsear y liberar una raíz no produce un hallazgo ASan.
- Consultar hijos después de liberar la raíz o la raíz después de liberar el hijo devuelve estados inválidos controlados.
- Liberar dos veces el mismo documento no produce un doble liberación.

Estas pruebas son específicas. No prueban ausencia de fugas ni seguridad general. AddressSanitizer solo cubrió accesos inválidos con LeakSanitizer desactivado.

## Rendimiento observado

En la ejecución puntual del benchmark con cinco ejecuciones y 100 000 iteraciones:

| Lenguaje | Preparación (ms) | Ejecución (ms) |
|---|---:|---:|
| C | 92,66 | 2,30 |
| C++ | 777,38 | 3,74 |
| Rust | 136,19 | 3,34 |
| Python | 115,24 | 54,65 |
| Noa | 184,90 | 2,06 |

Noa produjo el mismo resultado que los demás lenguajes, pero el benchmark usa un único bucle entero y no permite afirmar una ventaja general. La medición incluye inicio de proceso y salida; la carga es demasiado estrecha para comparar compiladores o optimizadores.

## Orden recomendado

1. Convertir la suite de integración en una matriz continua de soporte por construcción, con compilación y ejecución.
2. Completar pruebas de ancho y signo de enteros, desbordamiento, casts y ABI C.
3. Integrar noaDO con el flujo real de análisis y añadir cobertura a alias, préstamos y ciclos de vida.
4. Distinguir claramente prueba matemática, heurística y “no se pudo demostrar”.
5. Añadir fuzzing, ASan/LSan automatizados y casos de entradas malformadas.
6. Expandir módulos, colecciones y cadenas solo después de estabilizar tipos, errores y ejecución.

## Resumen

Noa ha dejado atrás el fallo inmediato que impedía producir ejecutables y cuenta con una base funcional básica. Sin embargo, sus garantías de memoria y contrato siguen incompletas, varias construcciones sintácticas no están implementadas y la cobertura de tipos/ABI es limitada. Por tanto, permanece como **prototipo experimental**, útil para desarrollo y evaluación, no como alternativa de producción.
