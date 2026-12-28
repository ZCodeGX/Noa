# Ejemplos de Noa

Estos programas muestran usos pequeños e independientes del lenguaje y de las
bibliotecas estándar. La implementación de las bibliotecas permanece en
`lib/`; aquí están los programas que las consumen.

Compila el ejecutable del compilador desde la raíz del repositorio:

```sh
cargo build --bin noac
```

Ejecuta un ejemplo de biblioteca:

```sh
./target/debug/noac run examples/lib/core/main.noa
```

El índice de [ejemplos de bibliotecas](lib/README.md) enumera los módulos y
sus requisitos. Los programas gráficos requieren SDL2; crypto necesita los
headers de OpenSSL. El ejemplo de red usa únicamente `127.0.0.1`.

Los ejemplos FFI y sus comandos están en [ffi/](ffi/README.md).
