#include <stdlib.h>
#include <string.h>

typedef struct {
    char **keys;
    char **vals;
    long long size;
    long long cap;
} NoaDict;

char *noa_dict_new(void) {
    NoaDict *d = malloc(sizeof(NoaDict));
    d->keys = NULL;
    d->vals = NULL;
    d->size = 0;
    d->cap = 0;
    return (char *)d;
}

static long long noa_dict_find(NoaDict *d, const char *key) {
    for (long long i = 0; i < d->size; i++) {
        if (strcmp(d->keys[i], key) == 0) return i;
    }
    return -1;
}

void noa_dict_set(char *handle, char *key, char *val) {
    NoaDict *d = (NoaDict *)handle;
    long long at = noa_dict_find(d, key);
    if (at >= 0) {
        d->vals[at] = val;
        return;
    }
    if (d->size == d->cap) {
        d->cap = d->cap ? d->cap * 2 : 4;
        d->keys = realloc(d->keys, (size_t)d->cap * sizeof(char *));
        d->vals = realloc(d->vals, (size_t)d->cap * sizeof(char *));
    }
    d->keys[d->size] = key;
    d->vals[d->size] = val;
    d->size++;
}

char *noa_dict_get(char *handle, char *key) {
    NoaDict *d = (NoaDict *)handle;
    long long at = noa_dict_find(d, key);
    return at >= 0 ? d->vals[at] : NULL;
}

long long noa_dict_has(char *handle, char *key) {
    return noa_dict_find((NoaDict *)handle, key) >= 0 ? 1 : 0;
}

void noa_dict_remove(char *handle, char *key) {
    NoaDict *d = (NoaDict *)handle;
    long long at = noa_dict_find(d, key);
    if (at < 0) return;
    for (long long i = at; i + 1 < d->size; i++) {
        d->keys[i] = d->keys[i + 1];
        d->vals[i] = d->vals[i + 1];
    }
    d->size--;
}

long long noa_dict_size(char *handle) {
    return ((NoaDict *)handle)->size;
}

void noa_dict_destroy(char *handle) {
    NoaDict *d = (NoaDict *)handle;
    free(d->keys);
    free(d->vals);
    free(d);
}
