#include "_crypto.h"

#include <limits.h>
#include <openssl/crypto.h>
#include <openssl/evp.h>
#include <openssl/hmac.h>
#include <openssl/rand.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static _Thread_local char crypto_error[160];

static void noa_crypto_set_error(const char *message) {
    snprintf(crypto_error, sizeof(crypto_error), "%s", message);
}

static void noa_crypto_clear_error(void) {
    crypto_error[0] = '\0';
}

static char *noa_crypto_empty_result(void) {
    char *result = malloc(1);
    if (result) result[0] = '\0';
    return result;
}

static char *noa_crypto_string(size_t length) {
    if (length == SIZE_MAX) {
        noa_crypto_set_error("tamaño de salida fuera de rango");
        return NULL;
    }
    char *result = malloc(length + 1);
    if (!result) noa_crypto_set_error("memoria insuficiente");
    return result;
}

static void noa_crypto_to_hex(
    const uint8_t *bytes,
    size_t length,
    char *out
) {
    static const char digits[] = "0123456789abcdef";
    for (size_t i = 0; i < length; i++) {
        out[i * 2] = digits[bytes[i] >> 4];
        out[i * 2 + 1] = digits[bytes[i] & 0x0f];
    }
    out[length * 2] = '\0';
}

static int noa_crypto_hex_value(char value) {
    if (value >= '0' && value <= '9') return value - '0';
    if (value >= 'a' && value <= 'f') return value - 'a' + 10;
    if (value >= 'A' && value <= 'F') return value - 'A' + 10;
    return -1;
}

static int noa_crypto_hex_decode(
    const char *text,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
) {
    if (!text || !out || !out_len) return -1;
    size_t text_len = strlen(text);
    if ((text_len & 1) != 0 || text_len / 2 > out_cap) return -1;
    for (size_t i = 0; i < text_len; i += 2) {
        int high = noa_crypto_hex_value(text[i]);
        int low = noa_crypto_hex_value(text[i + 1]);
        if (high < 0 || low < 0) {
            OPENSSL_cleanse(out, text_len / 2);
            return -1;
        }
        out[i / 2] = (uint8_t)((high << 4) | low);
    }
    *out_len = text_len / 2;
    return 0;
}

int noa_crypto_random_hex(size_t num_bytes, char *out_hex, size_t out_cap) {
    if (!out_hex || num_bytes == 0 || num_bytes > INT_MAX ||
        num_bytes > (SIZE_MAX - 1) / 2 || out_cap < num_bytes * 2 + 1) {
        return -1;
    }
    uint8_t *buffer = malloc(num_bytes);
    if (!buffer) return -1;
    if (RAND_bytes(buffer, (int)num_bytes) != 1) {
        OPENSSL_cleanse(buffer, num_bytes);
        free(buffer);
        return -1;
    }
    noa_crypto_to_hex(buffer, num_bytes, out_hex);
    OPENSSL_cleanse(buffer, num_bytes);
    free(buffer);
    return 0;
}

int noa_crypto_sha256_hex(
    const uint8_t *data,
    size_t len,
    char out_hex[65]
) {
    if ((!data && len != 0) || !out_hex) return -1;
    EVP_MD_CTX *ctx = EVP_MD_CTX_new();
    if (!ctx) return -1;
    uint8_t digest[32];
    unsigned int digest_len = 0;
    int ok = EVP_DigestInit_ex(ctx, EVP_sha256(), NULL) == 1 &&
        EVP_DigestUpdate(ctx, data ? data : (const uint8_t *)"", len) == 1 &&
        EVP_DigestFinal_ex(ctx, digest, &digest_len) == 1 &&
        digest_len == sizeof(digest);
    EVP_MD_CTX_free(ctx);
    if (!ok) {
        OPENSSL_cleanse(digest, sizeof(digest));
        return -1;
    }
    noa_crypto_to_hex(digest, sizeof(digest), out_hex);
    OPENSSL_cleanse(digest, sizeof(digest));
    return 0;
}

int noa_crypto_hmac_sha256_hex(
    const uint8_t *key,
    size_t key_len,
    const uint8_t *msg,
    size_t msg_len,
    char out_hex[65]
) {
    if ((!key && key_len != 0) || (!msg && msg_len != 0) ||
        key_len > INT_MAX || !out_hex) {
        return -1;
    }
    uint8_t mac[EVP_MAX_MD_SIZE];
    unsigned int mac_len = 0;
    const uint8_t empty = 0;
    const uint8_t *safe_key = key ? key : &empty;
    const uint8_t *safe_msg = msg ? msg : &empty;
    int ok = HMAC(
        EVP_sha256(),
        safe_key,
        (int)key_len,
        safe_msg,
        msg_len,
        mac,
        &mac_len
    ) != NULL && mac_len == 32;
    if (!ok) {
        OPENSSL_cleanse(mac, sizeof(mac));
        return -1;
    }
    noa_crypto_to_hex(mac, 32, out_hex);
    OPENSSL_cleanse(mac, sizeof(mac));
    return 0;
}

int noa_crypto_ct_equal(
    const uint8_t *a,
    size_t a_len,
    const uint8_t *b,
    size_t b_len
) {
    if ((!a && a_len != 0) || (!b && b_len != 0) || a_len != b_len) {
        return 0;
    }
    static const uint8_t empty = 0;
    return CRYPTO_memcmp(a ? a : &empty, b ? b : &empty, a_len) == 0;
}

int noa_crypto_aes256_gcm_encrypt(
    const uint8_t key[32],
    const uint8_t *plain,
    size_t plain_len,
    const uint8_t *aad,
    size_t aad_len,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
) {
    const size_t nonce_len = 12;
    const size_t tag_len = 16;
    if (!key || (!plain && plain_len != 0) || (!aad && aad_len != 0) ||
        !out || !out_len || plain_len > INT_MAX || aad_len > INT_MAX ||
        plain_len > SIZE_MAX - nonce_len - tag_len ||
        out_cap < nonce_len + plain_len + tag_len) {
        return -1;
    }
    if (RAND_bytes(out, (int)nonce_len) != 1) {
        OPENSSL_cleanse(out, nonce_len + plain_len + tag_len);
        return -1;
    }

    EVP_CIPHER_CTX *ctx = EVP_CIPHER_CTX_new();
    if (!ctx) {
        OPENSSL_cleanse(out, nonce_len + plain_len + tag_len);
        return -1;
    }
    int part_len = 0;
    int total_len = 0;
    uint8_t *ciphertext = out + nonce_len;
    int ok = EVP_EncryptInit_ex(ctx, EVP_aes_256_gcm(), NULL, NULL, NULL) == 1 &&
        EVP_EncryptInit_ex(ctx, NULL, NULL, key, out) == 1;
    if (ok && aad_len != 0) {
        ok = EVP_EncryptUpdate(ctx, NULL, &part_len, aad, (int)aad_len) == 1;
    }
    if (ok && plain_len != 0) {
        ok = EVP_EncryptUpdate(
            ctx,
            ciphertext,
            &part_len,
            plain,
            (int)plain_len
        ) == 1;
        total_len = part_len;
    }
    if (ok) {
        ok = EVP_EncryptFinal_ex(ctx, ciphertext + total_len, &part_len) == 1;
        total_len += part_len;
    }
    if (ok && (size_t)total_len == plain_len) {
        ok = EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_GET_TAG,
            (int)tag_len,
            out + nonce_len + (size_t)total_len
        ) == 1;
    } else {
        ok = 0;
    }
    EVP_CIPHER_CTX_free(ctx);
    if (!ok) {
        OPENSSL_cleanse(out, nonce_len + plain_len + tag_len);
        return -1;
    }
    *out_len = nonce_len + (size_t)total_len + tag_len;
    return 0;
}

int noa_crypto_aes256_gcm_decrypt(
    const uint8_t key[32],
    const uint8_t *blob,
    size_t blob_len,
    const uint8_t *aad,
    size_t aad_len,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
) {
    const size_t nonce_len = 12;
    const size_t tag_len = 16;
    if (!key || !blob || (!aad && aad_len != 0) || !out || !out_len ||
        blob_len < nonce_len + tag_len || aad_len > INT_MAX) {
        return -1;
    }
    size_t ciphertext_len = blob_len - nonce_len - tag_len;
    if (ciphertext_len > INT_MAX || out_cap < ciphertext_len) return -1;

    EVP_CIPHER_CTX *ctx = EVP_CIPHER_CTX_new();
    if (!ctx) return -1;
    int part_len = 0;
    int total_len = 0;
    uint8_t tag[16];
    memcpy(tag, blob + nonce_len + ciphertext_len, tag_len);
    int ok = EVP_DecryptInit_ex(ctx, EVP_aes_256_gcm(), NULL, NULL, NULL) == 1 &&
        EVP_DecryptInit_ex(ctx, NULL, NULL, key, blob) == 1;
    if (ok && aad_len != 0) {
        ok = EVP_DecryptUpdate(
            ctx,
            NULL,
            &part_len,
            aad,
            (int)aad_len
        ) == 1;
    }
    if (ok && ciphertext_len != 0) {
        ok = EVP_DecryptUpdate(
            ctx,
            out,
            &part_len,
            blob + nonce_len,
            (int)ciphertext_len
        ) == 1;
        total_len = part_len;
    }
    if (ok) {
        ok = EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_SET_TAG,
            (int)tag_len,
            tag
        ) == 1;
    }
    if (ok) {
        ok = EVP_DecryptFinal_ex(ctx, out + total_len, &part_len) == 1;
        total_len += part_len;
    }
    EVP_CIPHER_CTX_free(ctx);
    OPENSSL_cleanse(tag, sizeof(tag));
    if (!ok || (size_t)total_len != ciphertext_len) {
        OPENSSL_cleanse(out, out_cap);
        return -1;
    }
    *out_len = (size_t)total_len;
    return 0;
}

static char *noa_crypto_encode_bytes(const uint8_t *data, size_t length) {
    if (length > (SIZE_MAX - 1) / 2) {
        noa_crypto_set_error("tamaño hexadecimal fuera de rango");
        return NULL;
    }
    char *result = noa_crypto_string(length * 2);
    if (!result) return NULL;
    noa_crypto_to_hex(data, length, result);
    return result;
}

static int noa_crypto_parse_key(const char *key_hex, uint8_t key[32]) {
    if (!key) return -1;
    memset(key, 0, 32);
    if (!key_hex || strlen(key_hex) != 64) return -1;
    size_t key_len = 0;
    if (noa_crypto_hex_decode(key_hex, key, 32, &key_len) != 0 ||
        key_len != 32) {
        OPENSSL_cleanse(key, 32);
        return -1;
    }
    return 0;
}

char *noa_crypto_random_hex_string(long long num_bytes) {
    noa_crypto_clear_error();
    if (num_bytes <= 0 || (unsigned long long)num_bytes > INT_MAX ||
        (unsigned long long)num_bytes > (SIZE_MAX - 1) / 2) {
        noa_crypto_set_error("random_hex requiere un tamaño positivo válido");
        return noa_crypto_empty_result();
    }
    size_t output_len = (size_t)num_bytes * 2;
    char *result = noa_crypto_string(output_len);
    if (!result) return noa_crypto_empty_result();
    if (noa_crypto_random_hex((size_t)num_bytes, result, output_len + 1) != 0) {
        OPENSSL_cleanse(result, output_len + 1);
        free(result);
        noa_crypto_set_error("falló el generador criptográfico del sistema");
        return noa_crypto_empty_result();
    }
    return result;
}

char *noa_crypto_sha256_hex_string(const char *data) {
    noa_crypto_clear_error();
    if (!data) {
        noa_crypto_set_error("sha256_hex recibió una cadena nula");
        return noa_crypto_empty_result();
    }
    char *result = noa_crypto_string(64);
    if (!result) return noa_crypto_empty_result();
    if (noa_crypto_sha256_hex(
            (const uint8_t *)data,
            strlen(data),
            result
        ) != 0) {
        free(result);
        noa_crypto_set_error("falló SHA-256");
        return noa_crypto_empty_result();
    }
    return result;
}

char *noa_crypto_hmac_sha256_hex_string(const char *key, const char *msg) {
    noa_crypto_clear_error();
    if (!key || !msg) {
        noa_crypto_set_error("hmac_sha256_hex recibió una cadena nula");
        return noa_crypto_empty_result();
    }
    size_t key_len = strlen(key);
    char *result = noa_crypto_string(64);
    if (!result) return noa_crypto_empty_result();
    if (noa_crypto_hmac_sha256_hex(
            (const uint8_t *)key,
            key_len,
            (const uint8_t *)msg,
            strlen(msg),
            result
        ) != 0) {
        OPENSSL_cleanse(result, 65);
        free(result);
        noa_crypto_set_error("falló HMAC-SHA-256 o la clave excede el límite");
        return noa_crypto_empty_result();
    }
    return result;
}

bool noa_crypto_ct_eq_string(const char *a, const char *b) {
    noa_crypto_clear_error();
    if (!a || !b) {
        noa_crypto_set_error("ct_eq recibió una cadena nula");
        return false;
    }
    return noa_crypto_ct_equal(
        (const uint8_t *)a,
        strlen(a),
        (const uint8_t *)b,
        strlen(b)
    ) == 1;
}

char *noa_crypto_hex_encode_string(const char *data) {
    noa_crypto_clear_error();
    if (!data) {
        noa_crypto_set_error("hex_encode recibió una cadena nula");
        return noa_crypto_empty_result();
    }
    char *result = noa_crypto_encode_bytes(
        (const uint8_t *)data,
        strlen(data)
    );
    return result ? result : noa_crypto_empty_result();
}

char *noa_crypto_aes256_gcm_encrypt_string(
    const char *key_hex,
    const char *plain,
    const char *aad
) {
    noa_crypto_clear_error();
    if (!plain || !aad) {
        noa_crypto_set_error("aes256_gcm_encrypt recibió una cadena nula");
        return noa_crypto_empty_result();
    }
    uint8_t key[32];
    if (noa_crypto_parse_key(key_hex, key) != 0) {
        noa_crypto_set_error("la clave AES-256 debe tener 64 dígitos hexadecimales");
        return noa_crypto_empty_result();
    }
    size_t plain_len = strlen(plain);
    size_t aad_len = strlen(aad);
    const size_t overhead = 12 + 16;
    if (plain_len > INT_MAX || aad_len > INT_MAX ||
        plain_len > SIZE_MAX - overhead) {
        OPENSSL_cleanse(key, sizeof(key));
        noa_crypto_set_error("mensaje demasiado grande para AES-GCM");
        return noa_crypto_empty_result();
    }
    size_t blob_cap = overhead + plain_len;
    uint8_t *blob = malloc(blob_cap);
    if (!blob) {
        OPENSSL_cleanse(key, sizeof(key));
        noa_crypto_set_error("memoria insuficiente");
        return noa_crypto_empty_result();
    }
    size_t blob_len = 0;
    int ok = noa_crypto_aes256_gcm_encrypt(
        key,
        (const uint8_t *)plain,
        plain_len,
        (const uint8_t *)aad,
        aad_len,
        blob,
        blob_cap,
        &blob_len
    );
    OPENSSL_cleanse(key, sizeof(key));
    char *result = ok == 0 ? noa_crypto_encode_bytes(blob, blob_len) : NULL;
    OPENSSL_cleanse(blob, blob_cap);
    free(blob);
    if (!result) {
        noa_crypto_set_error("falló el cifrado AES-256-GCM");
        return noa_crypto_empty_result();
    }
    return result;
}

char *noa_crypto_aes256_gcm_decrypt_string(
    const char *key_hex,
    const char *blob_hex,
    const char *aad
) {
    noa_crypto_clear_error();
    if (!blob_hex || !aad) {
        noa_crypto_set_error("aes256_gcm_decrypt recibió una cadena nula");
        return noa_crypto_empty_result();
    }
    uint8_t key[32];
    if (noa_crypto_parse_key(key_hex, key) != 0) {
        noa_crypto_set_error("la clave AES-256 debe tener 64 dígitos hexadecimales");
        return noa_crypto_empty_result();
    }
    size_t blob_hex_len = strlen(blob_hex);
    if ((blob_hex_len & 1) != 0 || blob_hex_len / 2 < 28) {
        OPENSSL_cleanse(key, sizeof(key));
        noa_crypto_set_error("blob AES-GCM hexadecimal inválido");
        return noa_crypto_empty_result();
    }
    size_t blob_cap = blob_hex_len / 2;
    uint8_t *blob = malloc(blob_cap);
    if (!blob) {
        OPENSSL_cleanse(key, sizeof(key));
        noa_crypto_set_error("memoria insuficiente");
        return noa_crypto_empty_result();
    }
    size_t blob_len = 0;
    if (noa_crypto_hex_decode(blob_hex, blob, blob_cap, &blob_len) != 0) {
        OPENSSL_cleanse(key, sizeof(key));
        OPENSSL_cleanse(blob, blob_cap);
        free(blob);
        noa_crypto_set_error("blob AES-GCM hexadecimal inválido");
        return noa_crypto_empty_result();
    }
    size_t plain_cap = blob_len - 28;
    if (plain_cap == SIZE_MAX) {
        OPENSSL_cleanse(key, sizeof(key));
        OPENSSL_cleanse(blob, blob_cap);
        free(blob);
        noa_crypto_set_error("tamaño de texto plano fuera de rango");
        return noa_crypto_empty_result();
    }
    char *plain = noa_crypto_string(plain_cap);
    if (!plain) {
        OPENSSL_cleanse(key, sizeof(key));
        OPENSSL_cleanse(blob, blob_cap);
        free(blob);
        return noa_crypto_empty_result();
    }
    size_t plain_len = 0;
    size_t aad_len = strlen(aad);
    int ok = aad_len <= INT_MAX && noa_crypto_aes256_gcm_decrypt(
        key,
        blob,
        blob_len,
        (const uint8_t *)aad,
        aad_len,
        (uint8_t *)plain,
        plain_cap,
        &plain_len
    ) == 0;
    OPENSSL_cleanse(key, sizeof(key));
    OPENSSL_cleanse(blob, blob_cap);
    free(blob);
    if (!ok || memchr(plain, '\0', plain_len) != NULL) {
        OPENSSL_cleanse(plain, plain_cap + 1);
        free(plain);
        noa_crypto_set_error("falló autenticación AES-GCM o el texto contiene NUL");
        return noa_crypto_empty_result();
    }
    plain[plain_len] = '\0';
    return plain;
}

char *noa_crypto_last_error(void) {
    size_t length = strlen(crypto_error);
    char *result = noa_crypto_string(length);
    if (result) memcpy(result, crypto_error, length + 1);
    return result;
}
