# Primitivas, formatos y límites de `Lib::crypto`

[⬅️](./README.md "Volver al índice de Lib::crypto")

> Resumen: referencia de la API criptográfica de Noa y de los límites de su
> interfaz de cadenas.

## Funciones

| Función | Comportamiento |
|---|---|
| `random_hex(n)` | Genera `n` bytes con OpenSSL y los devuelve como hexadecimal. |
| `sha256_hex(text)` | SHA-256 del contenido UTF-8/bytes de la cadena. |
| `hmac_sha256_hex(key, text)` | HMAC-SHA-256 con clave compartida. |
| `ct_eq(a, b)` | Compara en tiempo constante los bytes cuando las longitudes coinciden. |
| `hex_encode(text)` | Codifica en hexadecimal los bytes de una cadena. |
| `verify_sig(key, text, mac)` | Calcula HMAC-SHA-256 y compara su texto hexadecimal. |
| `aes256_gcm_encrypt(key_hex, text, aad)` | Cifra con clave AES-256 de 32 bytes y AAD opcional. |
| `aes256_gcm_decrypt(key_hex, blob_hex, aad)` | Autentica y descifra el formato de blob de esta biblioteca. |
| `last_error()` | Copia el último error de la hebra actual. |

```noa
import Lib::crypto;
import Lib::free;

fn main() {
    var key: string = "0000000000000000000000000000000000000000000000000000000000000000";
    var blob: string = crypto.aes256_gcm_encrypt(key, "mensaje", "contexto");
    var plain: string = crypto.aes256_gcm_decrypt(key, blob, "contexto");
    free(blob);
    free(plain);
}
```

El formato cifrado es hexadecimal de `[nonce aleatorio de 12 bytes][ciphertext][tag GCM de 16 bytes]`.
AES-GCM autentica tanto el texto como AAD; si la autenticación falla, el
resultado se rechaza y el buffer temporal se limpia. No reutilices un nonce
con la misma clave. El formato de cadena requiere exactamente 64 caracteres
hexadecimales para la clave y acepta hex en mayúsculas o minúsculas.

Las operaciones que devuelven cadenas asignan memoria compatible con
`Lib::free`. Ante un error devuelven `""`; llama a `last_error()` de inmediato
para distinguir un error de un resultado vacío válido. Una operación exitosa
limpia el error anterior. OpenSSL debe estar instalado con headers de
desarrollo; el compilador añade `-lcrypto` automáticamente al importar el
paquete.

## Límites y advertencias

- Las funciones reciben cadenas C terminadas en NUL. No aceptan datos que
  contengan bytes NUL; el descifrado rechaza texto plano con NUL.
- `ct_eq` no revela la posición del primer byte distinto cuando las cadenas
  tienen igual longitud. La longitud sí se compara y puede observarse.
- `verify_sig` es una verificación HMAC con clave compartida, no una firma
  asimétrica ni una función de gestión de claves.
- SHA-256 no es un KDF de contraseñas; no almacenes contraseñas con
  `sha256_hex`. Aún no se incluye scrypt ni PBKDF2.
- La API no maneja claves, rotación, almacenamiento seguro ni formato de
  certificados.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../../GUIA_NOA.md)
- Código: [`lib/crypto/_crypto.c`](../../../../lib/crypto/_crypto.c),
  [`lib/crypto/_crypto.h`](../../../../lib/crypto/_crypto.h)
- Pruebas: [`tests/crypto.rs`](../../../../tests/crypto.rs)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27
