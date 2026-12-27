#include <stdio.h>
#include <stdlib.h>

char *noa_io_read_line(void) {
    char *line = NULL;
    size_t cap = 0;
    ssize_t n = getline(&line, &cap, stdin);
    if (n < 0) {
        free(line);
        char *empty = malloc(1);
        empty[0] = 0;
        return empty;
    }
    while (n > 0 && (line[n - 1] == '\n' || line[n - 1] == '\r')) {
        line[--n] = 0;
    }
    return line;
}

char *noa_io_read_text(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        char *empty = malloc(1);
        empty[0] = 0;
        return empty;
    }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (size < 0) size = 0;
    char *buf = malloc((size_t)size + 1);
    size_t got = fread(buf, 1, (size_t)size, f);
    buf[got] = 0;
    fclose(f);
    return buf;
}

void noa_io_write_text(const char *path, const char *content) {
    FILE *f = fopen(path, "wb");
    if (!f) return;
    fputs(content, f);
    fclose(f);
}
