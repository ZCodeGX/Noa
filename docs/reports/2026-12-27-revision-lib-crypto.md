# Revisión de Lib::crypto

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** lib::crypto
- **Relacionado:** [bitácora de Lib::crypto](../log/2026-12-27-lib-crypto.md)

## Resumen

Se implementó `Lib::crypto` sobre OpenSSL `libcrypto`: aleatoriedad del SO,
SHA-256, HMAC-SHA-256, comparación de contenido con `CRYPTO_memcmp`,
codificación hexadecimal y cifrado autenticado AES-256-GCM. Se añadieron
wrappers Noa y errores recuperables mediante `last_error()`.

## Hallazgos

- [`_crypto.c:81`](../../lib/crypto/_crypto.c#L81) valida tamaños antes de llamar a
  OpenSSL; limpia temporales sensibles y rechaza errores criptográficos.
- AES-GCM genera un nonce aleatorio de 12 bytes y empaqueta
  `nonce || ciphertext || tag de 16 bytes`; el descifrado valida el tag antes
  de devolver el resultado (  [cifrado](../../lib/crypto/_crypto.c#L170),
  [descifrado](../../lib/crypto/_crypto.c#L239)).
- [`common.rs:1037`](../../src/commands/common.rs#L1037) detecta la importación del
  paquete y añade `-lcrypto` al enlace.
- [`verify_sig:5`](../../lib/crypto/verify_sig.noa#L5) verifica HMAC con clave
  compartida; no es una firma asimétrica.
- Las cadenas Noa son C terminadas en NUL: la API no acepta datos binarios con
  NUL. No se ofrece KDF para contraseñas; esos límites están detallados en
  [la wiki](../wiki/lib/crypto/primitivas-y-limites.md).

## Verificación

- `cargo build`: correcto.
- `cargo test --test crypto --test url --test http --test net --test random`:
  13 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto, cero fallos.
- `clang -std=c11 -Wall -Wextra -fsyntax-only $(pkg-config --cflags openssl)
  lib/crypto/_crypto.c`: correcto, sin advertencias.
- `git diff --check` y enlaces relativos de la documentación añadida:
  correctos.
- `cargo test` completo queda bloqueado por los fuentes autoalojados ausentes
  `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.

## Recomendaciones

Instala los headers de desarrollo de OpenSSL en los sistemas que compilen
programas que importen `Lib::crypto`. No uses `sha256_hex` para almacenar
contraseñas; incorporar PBKDF2/scrypt requiere una API específica de KDF y
parámetros de coste versionados.
