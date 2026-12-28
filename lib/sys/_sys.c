#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <unistd.h>

static char *noa_sys_dup(const char *text) {
    size_t size = strlen(text) + 1;
    char *copy = malloc(size);
    if (!copy) return NULL;
    memcpy(copy, text, size);
    return copy;
}

static char *noa_sys_empty(void) {
    char *empty = malloc(1);
    if (empty) empty[0] = 0;
    return empty;
}

static char *noa_sys_copy(const char *text) {
    char *copy = noa_sys_dup(text);
    return copy ? copy : noa_sys_empty();
}

static char **sys_args = NULL;
static long long sys_arg_count = 0;

static void noa_sys_load_args(void) {
    if (sys_args) return;
    sys_args = malloc(sizeof(char *));
    if (!sys_args) return;
    sys_args[0] = NULL;
    FILE *file = fopen("/proc/self/cmdline", "rb");
    if (!file) return;
    long long cap = 4096;
    long long len = 0;
    char *buffer = malloc((size_t)cap);
    if (!buffer) {
        fclose(file);
        return;
    }
    size_t got;
    while ((got = fread(buffer + len, 1, (size_t)(cap - len - 1), file)) > 0) {
        len += (long long)got;
        if (len + 1 >= cap) {
            cap *= 2;
            char *grown = realloc(buffer, (size_t)cap);
            if (!grown) {
                free(buffer);
                fclose(file);
                return;
            }
            buffer = grown;
        }
    }
    fclose(file);
    if (len == 0) {
        free(buffer);
        return;
    }
    if (buffer[len - 1] != 0) buffer[len++] = 0;
    long long count = 0;
    for (long long i = 0; i < len; i++) {
        if (buffer[i] == 0) count++;
    }
    char **args = malloc(sizeof(char *) * (size_t)(count + 1));
    if (!args) {
        free(buffer);
        return;
    }
    long long at = 0;
    long long start = 0;
    for (long long i = 0; i < len; i++) {
        if (buffer[i] == 0) {
            args[at++] = buffer + start;
            start = i + 1;
        }
    }
    args[at] = NULL;
    free(sys_args);
    sys_args = args;
    sys_arg_count = at;
}

void noa_sys_exit(long long code) {
    exit((int)code);
}

long long noa_sys_pid(void) {
    return (long long)getpid();
}

char *noa_sys_getenv(const char *name) {
    const char *value = getenv(name);
    if (!value) return noa_sys_empty();
    return noa_sys_copy(value);
}

void noa_sys_setenv(const char *name, const char *value) {
    setenv(name, value, 1);
}

void noa_sys_unsetenv(const char *name) {
    unsetenv(name);
}

long long noa_sys_argc(void) {
    noa_sys_load_args();
    return sys_arg_count;
}

char *noa_sys_arg(long long index) {
    noa_sys_load_args();
    if (!sys_args || index < 0 || index >= sys_arg_count) return noa_sys_empty();
    return noa_sys_copy(sys_args[index]);
}

char *noa_sys_cwd(void) {
    long long cap = 256;
    while (cap <= (1 << 20)) {
        char *buffer = malloc((size_t)cap);
        if (!buffer) return noa_sys_empty();
        if (getcwd(buffer, (size_t)cap)) return buffer;
        free(buffer);
        if (errno != ERANGE) return noa_sys_empty();
        cap *= 2;
    }
    return noa_sys_empty();
}

void noa_sys_chdir(const char *path) {
    chdir(path);
}

char *noa_sys_hostname(void) {
    long long cap = 256;
    char *buffer = malloc((size_t)cap);
    if (!buffer) return noa_sys_empty();
    if (gethostname(buffer, (size_t)cap) != 0) {
        free(buffer);
        return noa_sys_empty();
    }
    buffer[cap - 1] = 0;
    return buffer;
}

char *noa_sys_os(void) {
    struct utsname info;
    if (uname(&info) != 0) return noa_sys_empty();
    return noa_sys_copy(info.sysname);
}

long long noa_sys_cmd(const char *command) {
    fflush(stdout);
    int status = system(command);
    if (status == -1) return -1;
    if (WIFEXITED(status)) return WEXITSTATUS(status);
    if (WIFSIGNALED(status)) return 128 + WTERMSIG(status);
    return status;
}

void noa_sys_clear(void) {
    fputs("\033[2J\033[H", stdout);
    fflush(stdout);
}

void noa_sys_mkdir(const char *path) {
    mkdir(path, 0755);
}

void noa_sys_rm(const char *path) {
    remove(path);
}

long long noa_sys_exists(const char *path) {
    return access(path, F_OK) == 0 ? 1 : 0;
}

long long noa_sys_is_dir(const char *path) {
    struct stat info;
    if (stat(path, &info) != 0) return 0;
    return S_ISDIR(info.st_mode) ? 1 : 0;
}
