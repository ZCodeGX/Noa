#define _GNU_SOURCE

#include <errno.h>
#include <limits.h>
#include <netdb.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <unistd.h>

static char net_error[256];

static void noa_net_clear_error(void) {
    net_error[0] = 0;
}

static void noa_net_set_error(const char *operation, int error_code) {
    snprintf(net_error, sizeof(net_error), "%s: %s", operation, strerror(error_code));
}

static void noa_net_set_error_text(const char *message) {
    snprintf(net_error, sizeof(net_error), "%s", message);
}

static char *noa_net_copy(const char *text) {
    size_t length = strlen(text);
    char *copy = malloc(length + 1);
    if (!copy) return NULL;
    memcpy(copy, text, length + 1);
    return copy;
}

static int noa_net_fd(long long fd) {
    if (fd < 0 || fd > INT_MAX) {
        errno = EBADF;
        return -1;
    }
    return (int)fd;
}

long long noa_net_listen(long long port) {
    noa_net_clear_error();
    if (port < 1 || port > 65535) {
        errno = EINVAL;
        noa_net_set_error("listen", errno);
        return -1;
    }

    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        noa_net_set_error("socket", errno);
        return -1;
    }

    int reuse_address = 1;
    if (setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &reuse_address, sizeof(reuse_address)) < 0) {
        int error_code = errno;
        close(fd);
        noa_net_set_error("setsockopt", error_code);
        errno = error_code;
        return -1;
    }

    struct sockaddr_in address = {0};
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_ANY);
    address.sin_port = htons((uint16_t)port);
    if (bind(fd, (struct sockaddr *)&address, sizeof(address)) < 0) {
        int error_code = errno;
        close(fd);
        noa_net_set_error("bind", error_code);
        errno = error_code;
        return -1;
    }

    if (listen(fd, SOMAXCONN) < 0) {
        int error_code = errno;
        close(fd);
        noa_net_set_error("listen", error_code);
        errno = error_code;
        return -1;
    }
    return fd;
}

long long noa_net_accept(long long server_fd) {
    noa_net_clear_error();
    int fd = noa_net_fd(server_fd);
    if (fd < 0) {
        noa_net_set_error("accept", errno);
        return -1;
    }

    int client_fd;
    do {
        client_fd = accept(fd, NULL, NULL);
    } while (client_fd < 0 && errno == EINTR);
    if (client_fd < 0) {
        noa_net_set_error("accept", errno);
        return -1;
    }
    return client_fd;
}

char *noa_net_read(long long socket_fd, long long max_bytes) {
    noa_net_clear_error();
    int fd = noa_net_fd(socket_fd);
    if (fd < 0) {
        noa_net_set_error("read", errno);
        return NULL;
    }
    if (max_bytes <= 0 || (uint64_t)max_bytes > (uint64_t)SSIZE_MAX ||
        (uint64_t)max_bytes >= (uint64_t)SIZE_MAX) {
        errno = EINVAL;
        noa_net_set_error("read", errno);
        return NULL;
    }

    size_t capacity = (size_t)max_bytes;
    char *buffer = malloc(capacity + 1);
    if (!buffer) {
        noa_net_set_error("read", errno);
        return NULL;
    }

    ssize_t received;
    do {
        received = recv(fd, buffer, capacity, 0);
    } while (received < 0 && errno == EINTR);
    if (received < 0) {
        int error_code = errno;
        free(buffer);
        noa_net_set_error("read", error_code);
        errno = error_code;
        return NULL;
    }
    if (memchr(buffer, 0, (size_t)received)) {
        free(buffer);
        noa_net_set_error_text("read: los datos contienen NUL y no caben en string");
        errno = EILSEQ;
        return NULL;
    }
    buffer[received] = 0;
    return buffer;
}

long long noa_net_write(long long socket_fd, const char *data) {
    noa_net_clear_error();
    int fd = noa_net_fd(socket_fd);
    if (fd < 0) {
        noa_net_set_error("write", errno);
        return -1;
    }
    if (!data) {
        errno = EINVAL;
        noa_net_set_error("write", errno);
        return -1;
    }

    size_t length = strlen(data);
    if (length > (size_t)SSIZE_MAX) {
        errno = EOVERFLOW;
        noa_net_set_error("write", errno);
        return -1;
    }

    ssize_t sent;
    do {
        sent = send(fd, data, length, MSG_NOSIGNAL);
    } while (sent < 0 && errno == EINTR);
    if (sent < 0) {
        noa_net_set_error("write", errno);
        return -1;
    }
    return sent;
}

int noa_net_close(long long socket_fd) {
    noa_net_clear_error();
    int fd = noa_net_fd(socket_fd);
    if (fd < 0) {
        noa_net_set_error("close", errno);
        return 0;
    }
    if (close(fd) < 0) {
        noa_net_set_error("close", errno);
        return 0;
    }
    return 1;
}

long long noa_net_connect(const char *host, long long port) {
    noa_net_clear_error();
    if (!host || port < 1 || port > 65535) {
        errno = EINVAL;
        noa_net_set_error("connect", errno);
        return -1;
    }

    char service[6];
    snprintf(service, sizeof(service), "%lld", port);
    struct addrinfo hints = {0};
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM;
    hints.ai_protocol = IPPROTO_TCP;

    struct addrinfo *addresses = NULL;
    int result = getaddrinfo(host, service, &hints, &addresses);
    if (result != 0) {
        snprintf(net_error, sizeof(net_error), "connect: %s", gai_strerror(result));
        return -1;
    }

    int connected_fd = -1;
    int last_error = EHOSTUNREACH;
    for (struct addrinfo *address = addresses; address; address = address->ai_next) {
        int fd = socket(address->ai_family, address->ai_socktype, address->ai_protocol);
        if (fd < 0) {
            last_error = errno;
            continue;
        }
        if (connect(fd, address->ai_addr, address->ai_addrlen) == 0) {
            connected_fd = fd;
            break;
        }
        last_error = errno;
        close(fd);
    }
    freeaddrinfo(addresses);
    if (connected_fd < 0) {
        noa_net_set_error("connect", last_error);
        errno = last_error;
        return -1;
    }
    return connected_fd;
}

char *noa_net_last_error(void) {
    return noa_net_copy(net_error);
}
