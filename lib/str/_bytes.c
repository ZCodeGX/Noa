#include <stdlib.h>

int noa_str_byte(const char *text, long long index) {
    return (unsigned char)text[index];
}

void noa_str_set(char *text, long long index, int value) {
    text[index] = (char)value;
}
