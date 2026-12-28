# Símbolo de pánico duplicado en enlace estático

- **Fecha:** 2026-12-28
- **Tipo:** bug
- **Estado:** resuelto

## Qué pasó

La primera prueba E2E de una biblioteca `[lib]` enlazada estáticamente falló
porque tanto el objeto de la biblioteca como el bin definían `noa_panic`.

## Qué se intentó

- Se reprodujo el fallo creando una biblioteca Noa y llamando su export desde
  un bin del mismo manifiesto.
- Se hizo que el modo LLVM de biblioteca mantenga interno `noa_panic` y las
  funciones auxiliares no exportadas, reservando símbolos públicos para los
  exports `pub extern "C"`.

## Resultado

La prueba vuelve a enlazar y ejecutar correctamente. También comprueba con
`nm -D` que la biblioteca compartida expone `twice` pero no el helper privado
ni `noa_panic`.

## Pendiente / siguiente

Resuelto; ver el informe
[`2026-12-28-manifiesto-y-bibliotecas-nativas.md`](../reports/2026-12-28-manifiesto-y-bibliotecas-nativas.md).
