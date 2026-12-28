# Biblioteca criptográfica

- **Fecha:** 2026-12-27
- **Tipo:** sesión
- **Estado:** resuelto

## Qué pasó

Se añadió `Lib::crypto` usando primitivas OpenSSL en C, con interfaz Noa basada
en cadenas hexadecimales para hashes, HMAC y AES-256-GCM.

## Qué se intentó

- Implementar entropía con `RAND_bytes`, SHA-256/HMAC, comparación con
  `CRYPTO_memcmp` y limpieza de buffers sensibles.
- Hacer que el compilador enlace `-lcrypto` automáticamente al importar el
  paquete.
- Cubrir vectores estándar, comparación de firmas, round-trip AES-GCM,
  rechazo de autenticación incorrecta y mensajes vacíos.

## Resultado

Las dos pruebas E2E criptográficas, las regresiones de URL/HTTP/red/random,
las 38 pruebas unitarias, compilación C con warnings y las sondas de memoria
pasaron. La suite completa sigue bloqueada por fuentes autoalojados ausentes.
El informe está en
[revisión de Lib::crypto](../reports/2026-12-27-revision-lib-crypto.md).

## Pendiente / siguiente

La API no incluye KDF para contraseñas ni datos binarios con NUL; tampoco
administra claves ni certificados. Ver
[límites de Lib::crypto](../wiki/lib/crypto/primitivas-y-limites.md).
