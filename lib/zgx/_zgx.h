#ifndef NOA_ZGX_H
#define NOA_ZGX_H

#include <stdbool.h>
#include <stdint.h>

int64_t noa_zgx_version(void);
char *noa_zgx_window(const char *title, int64_t width, int64_t height);
int64_t noa_zgx_label(const char *window, const char *text, int64_t x, int64_t y);
int64_t noa_zgx_label_sized(const char *window, const char *text, int64_t x, int64_t y,
                            int64_t font_size);
int64_t noa_zgx_set_label(const char *window, int64_t id, const char *text);
int64_t noa_zgx_hourglass(const char *window, int64_t x, int64_t y,
                          int64_t width, int64_t height);
int64_t noa_zgx_set_hourglass(const char *window, int64_t id, int64_t remaining,
                              int64_t total);
int64_t noa_zgx_button(const char *window, const char *text, int64_t x, int64_t y,
                       int64_t width, int64_t height);
int64_t noa_zgx_poll(const char *window);
void noa_zgx_render(const char *window);
bool noa_zgx_is_open(const char *window);
void noa_zgx_set_title(const char *window, const char *title);
void noa_zgx_close(const char *window);
const char *noa_zgx_last_error(void);

#endif
