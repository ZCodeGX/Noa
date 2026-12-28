#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define NOA_MT_N 624
#define NOA_MT_M 397

static uint32_t mt_state[NOA_MT_N];
static int mt_index = NOA_MT_N;
static int mt_initialized = 0;

static void noa_random_init_genrand(uint32_t seed) {
    mt_state[0] = seed;
    for (mt_index = 1; mt_index < NOA_MT_N; mt_index++) {
        mt_state[mt_index] =
            1812433253U * (mt_state[mt_index - 1] ^ (mt_state[mt_index - 1] >> 30))
            + (uint32_t)mt_index;
    }
}

static void noa_random_init_by_array(const uint32_t *key, size_t key_length) {
    noa_random_init_genrand(19650218U);

    size_t i = 1;
    size_t j = 0;
    size_t count = NOA_MT_N > key_length ? NOA_MT_N : key_length;
    for (; count > 0; count--) {
        mt_state[i] = (mt_state[i] ^
            ((mt_state[i - 1] ^ (mt_state[i - 1] >> 30)) * 1664525U))
            + key[j] + (uint32_t)j;
        i++;
        j++;
        if (i >= NOA_MT_N) {
            mt_state[0] = mt_state[NOA_MT_N - 1];
            i = 1;
        }
        if (j >= key_length) j = 0;
    }

    for (count = NOA_MT_N - 1; count > 0; count--) {
        mt_state[i] = (mt_state[i] ^
            ((mt_state[i - 1] ^ (mt_state[i - 1] >> 30)) * 1566083941U))
            - (uint32_t)i;
        i++;
        if (i >= NOA_MT_N) {
            mt_state[0] = mt_state[NOA_MT_N - 1];
            i = 1;
        }
    }

    mt_state[0] = 0x80000000U;
    mt_index = NOA_MT_N;
}

static void noa_random_seed_u64(uint64_t seed) {
    uint32_t key[2] = {(uint32_t)seed, (uint32_t)(seed >> 32)};
    size_t key_length = key[1] == 0 ? 1 : 2;
    noa_random_init_by_array(key, key_length);
    mt_initialized = 1;
}

static void noa_random_ensure_seeded(void) {
    if (mt_initialized) return;

    uint32_t entropy[NOA_MT_N];
    FILE *source = fopen("/dev/urandom", "rb");
    if (!source || fread(entropy, sizeof(entropy), 1, source) != 1) {
        if (source) fclose(source);
        fputs("Lib::random: no se pudo obtener entropía del sistema\n", stderr);
        exit(EXIT_FAILURE);
    }
    fclose(source);
    noa_random_init_by_array(entropy, NOA_MT_N);
    mt_initialized = 1;
}

static uint32_t noa_random_genrand_uint32(void) {
    noa_random_ensure_seeded();

    if (mt_index >= NOA_MT_N) {
        uint32_t y;
        int i;
        for (i = 0; i < NOA_MT_N - NOA_MT_M; i++) {
            y = (mt_state[i] & 0x80000000U) | (mt_state[i + 1] & 0x7fffffffU);
            mt_state[i] = mt_state[i + NOA_MT_M] ^ (y >> 1) ^
                ((y & 1U) ? 0x9908b0dfU : 0U);
        }
        for (; i < NOA_MT_N - 1; i++) {
            y = (mt_state[i] & 0x80000000U) | (mt_state[i + 1] & 0x7fffffffU);
            mt_state[i] = mt_state[i + (NOA_MT_M - NOA_MT_N)] ^ (y >> 1) ^
                ((y & 1U) ? 0x9908b0dfU : 0U);
        }
        y = (mt_state[NOA_MT_N - 1] & 0x80000000U) | (mt_state[0] & 0x7fffffffU);
        mt_state[NOA_MT_N - 1] = mt_state[NOA_MT_M - 1] ^ (y >> 1) ^
            ((y & 1U) ? 0x9908b0dfU : 0U);
        mt_index = 0;
    }

    uint32_t y = mt_state[mt_index++];
    y ^= y >> 11;
    y ^= (y << 7) & 0x9d2c5680U;
    y ^= (y << 15) & 0xefc60000U;
    y ^= y >> 18;
    return y;
}

static __uint128_t noa_random_getrandbits_internal(unsigned int bits) {
    if (bits == 0) return 0;

    unsigned int words = (bits + 31) / 32;
    __uint128_t result = 0;
    for (unsigned int i = 0; i < words; i++) {
        unsigned int remaining = bits - i * 32;
        uint32_t word = noa_random_genrand_uint32();
        if (remaining < 32) word >>= 32 - remaining;
        result |= (__uint128_t)word << (i * 32);
    }
    return result;
}

static unsigned int noa_random_bit_length(__uint128_t value) {
    unsigned int bits = 0;
    while (value != 0) {
        bits++;
        value >>= 1;
    }
    return bits;
}

static __uint128_t noa_random_randbelow(__uint128_t limit) {
    unsigned int bits = noa_random_bit_length(limit);
    __uint128_t value;
    do {
        value = noa_random_getrandbits_internal(bits);
    } while (value >= limit);
    return value;
}

static void noa_random_invalid(const char *message) {
    fprintf(stderr, "Lib::random: %s\n", message);
    exit(EXIT_FAILURE);
}

void noa_random_seed(long long seed) {
    uint64_t magnitude = (uint64_t)seed;
    if (seed < 0) magnitude = 0U - magnitude;
    noa_random_seed_u64(magnitude);
}

double noa_random_random(void) {
    uint32_t a = noa_random_genrand_uint32() >> 5;
    uint32_t b = noa_random_genrand_uint32() >> 6;
    return (a * 67108864.0 + b) / 9007199254740992.0;
}

long long noa_random_randrange(long long start, long long stop) {
    if (start >= stop) noa_random_invalid("randrange requiere start < stop");
    __uint128_t width = (__uint128_t)((__int128_t)stop - (__int128_t)start);
    __int128_t result = (__int128_t)start + (__int128_t)noa_random_randbelow(width);
    return (long long)result;
}

long long noa_random_randint(long long a, long long b) {
    if (a > b) noa_random_invalid("randint requiere a <= b");
    __uint128_t width = (__uint128_t)((__int128_t)b - (__int128_t)a + 1);
    __int128_t result = (__int128_t)a + (__int128_t)noa_random_randbelow(width);
    return (long long)result;
}

double noa_random_uniform(double a, double b) {
    return a + (b - a) * noa_random_random();
}

unsigned long long noa_random_getrandbits(long long bits) {
    if (bits < 0 || bits > 64) {
        noa_random_invalid("getrandbits requiere 0 <= k <= 64");
    }
    return (unsigned long long)noa_random_getrandbits_internal((unsigned int)bits);
}
