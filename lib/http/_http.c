#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char http_error[160];

static void noa_http_set_error(const char *message) {
    snprintf(http_error, sizeof(http_error), "%s", message);
}

char *noa_http_response(
    long long status,
    const char *status_text,
    const char *content_type,
    const char *body
) {
    http_error[0] = 0;
    if (!status_text || !content_type || !body) {
        errno = EINVAL;
        noa_http_set_error("response: argumento nulo");
        return NULL;
    }
    if (strchr(content_type, '\r') || strchr(content_type, '\n')) {
        errno = EINVAL;
        noa_http_set_error("response: Content-Type contiene CR o LF");
        return NULL;
    }

    size_t body_length = strlen(body);
    int header_length = snprintf(
        NULL,
        0,
        "HTTP/1.1 %lld %s\r\n"
        "Content-Type: %s\r\n"
        "Content-Length: %zu\r\n"
        "Connection: close\r\n\r\n",
        status,
        status_text,
        content_type,
        body_length
    );
    if (header_length < 0 || (size_t)header_length > SIZE_MAX - body_length - 1) {
        errno = EOVERFLOW;
        noa_http_set_error("response: tamaño fuera de rango");
        return NULL;
    }

    size_t response_size = (size_t)header_length + body_length + 1;
    char *response = malloc(response_size);
    if (!response) {
        noa_http_set_error("response: memoria insuficiente");
        return NULL;
    }

    int written = snprintf(
        response,
        (size_t)header_length + 1,
        "HTTP/1.1 %lld %s\r\n"
        "Content-Type: %s\r\n"
        "Content-Length: %zu\r\n"
        "Connection: close\r\n\r\n",
        status,
        status_text,
        content_type,
        body_length
    );
    if (written != header_length) {
        free(response);
        errno = EIO;
        noa_http_set_error("response: no se pudo formatear la cabecera");
        return NULL;
    }
    memcpy(response + header_length, body, body_length + 1);
    return response;
}

char *noa_http_last_error(void) {
    size_t length = strlen(http_error);
    char *copy = malloc(length + 1);
    if (!copy) return NULL;
    memcpy(copy, http_error, length + 1);
    return copy;
}
