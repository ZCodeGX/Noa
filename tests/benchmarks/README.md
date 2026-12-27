# Comparación orientativa de compilación y ejecución

Desde la raíz del repositorio:

```sh
cargo build --bin noa
python3 benchmarks/compare_languages.py --runs 5 --iterations 100000
```

El script compila y ejecuta el mismo bucle de suma en noa, C, C++, Rust y
Python. Informa la mediana del tiempo de compilación/preparación y del tiempo
de ejecución. Para Python, la compilación es `py_compile` (bytecode), no
compilación nativa. C y C++ usan `-O0`; Rust y noa usan su configuración sin
optimización. noa ejecuta el análisis de tipos, pero omite el verificador
matemático para poder medir bucles cuyo límite es una constante. Las mediciones
son orientativas y dependen del equipo, sistema
operativo y cachés. Si falta un compilador, el script lo indica y continúa con
los disponibles.

`NOA_BIN=/ruta/al/noa` permite elegir otro binario del compilador.
