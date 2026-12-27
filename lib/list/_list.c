#include <stdlib.h>

typedef struct {
    char **items;
    long long size;
    long long cap;
} NoaList;

char *noa_list_new(void) {
    NoaList *l = malloc(sizeof(NoaList));
    l->items = NULL;
    l->size = 0;
    l->cap = 0;
    return (char *)l;
}

void noa_list_push(char *handle, char *item) {
    NoaList *l = (NoaList *)handle;
    if (l->size == l->cap) {
        l->cap = l->cap ? l->cap * 2 : 4;
        l->items = realloc(l->items, (size_t)l->cap * sizeof(char *));
    }
    l->items[l->size++] = item;
}

char *noa_list_get(char *handle, long long index) {
    NoaList *l = (NoaList *)handle;
    if (index < 0 || index >= l->size) return NULL;
    return l->items[index];
}

void noa_list_set(char *handle, long long index, char *item) {
    NoaList *l = (NoaList *)handle;
    if (index < 0 || index >= l->size) return;
    l->items[index] = item;
}

long long noa_list_size(char *handle) {
    return ((NoaList *)handle)->size;
}

void noa_list_destroy(char *handle) {
    NoaList *l = (NoaList *)handle;
    free(l->items);
    free(l);
}
