#ifndef NOA_CRYPTO_H
#define NOA_CRYPTO_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

int noa_crypto_random_hex(size_t num_bytes, char *out_hex, size_t out_cap);
int noa_crypto_sha256_hex(const uint8_t *data, size_t len, char out_hex[65]);
int noa_crypto_hmac_sha256_hex(
    const uint8_t *key,
    size_t key_len,
    const uint8_t *msg,
    size_t msg_len,
    char out_hex[65]
);
int noa_crypto_ct_equal(
    const uint8_t *a,
    size_t a_len,
    const uint8_t *b,
    size_t b_len
);
int noa_crypto_aes256_gcm_encrypt(
    const uint8_t key[32],
    const uint8_t *plain,
    size_t plain_len,
    const uint8_t *aad,
    size_t aad_len,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
);
int noa_crypto_aes256_gcm_decrypt(
    const uint8_t key[32],
    const uint8_t *blob,
    size_t blob_len,
    const uint8_t *aad,
    size_t aad_len,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
);

char *noa_crypto_random_hex_string(long long num_bytes);
char *noa_crypto_sha256_hex_string(const char *data);
char *noa_crypto_hmac_sha256_hex_string(const char *key, const char *msg);
bool noa_crypto_ct_eq_string(const char *a, const char *b);
char *noa_crypto_hex_encode_string(const char *data);
char *noa_crypto_aes256_gcm_encrypt_string(
    const char *key_hex,
    const char *plain,
    const char *aad
);
char *noa_crypto_aes256_gcm_decrypt_string(
    const char *key_hex,
    const char *blob_hex,
    const char *aad
);
char *noa_crypto_last_error(void);

#endif
