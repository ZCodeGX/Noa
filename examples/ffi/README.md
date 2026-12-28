# Ejemplos FFI

## Noa llama a una función C

Desde la raíz del repositorio, compila el ejemplo que declara una función C
con ABI `C` y enlaza su implementación:

```sh
./target/debug/noac build examples/ffi/c-call/main.noa \
  --link examples/ffi/c-call/suma.c \
  -o target/examples/ffi-c-call
./target/examples/ffi-c-call
```

La firma `extern "C"` de Noa y la firma C deben coincidir exactamente.

## Exportar una biblioteca Noa

`noa-library/` declara una función `pub extern "C"` en `[lib]`, la compila y
la enlaza desde un binario del mismo manifiesto:

```sh
cd examples/ffi/noa-library
../../../target/debug/noac build
../../../target/debug/noac run
```

La compilación también genera la biblioteca estática y la compartida bajo
`target/lib/`.
