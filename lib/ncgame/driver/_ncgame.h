#ifndef NOA_NCGAME_H
#define NOA_NCGAME_H

#include <stdbool.h>
#include <stdint.h>

int64_t noa_ncgame_drv_init(const char *title, int64_t width, int64_t height);
void noa_ncgame_drv_quit(void);
void noa_ncgame_drv_clear(int64_t r, int64_t g, int64_t b);
void noa_ncgame_drv_present(void);
void noa_ncgame_drv_set_title(const char *title);
const char *noa_ncgame_drv_last_error(void);

void noa_ncgame_drv_poll(void);
bool noa_ncgame_drv_quit_requested(void);
bool noa_ncgame_drv_key_down(int64_t code);
bool noa_ncgame_drv_key_pressed(int64_t code);
bool noa_ncgame_drv_key_released(int64_t code);
int64_t noa_ncgame_drv_mouse_x(void);
int64_t noa_ncgame_drv_mouse_y(void);
bool noa_ncgame_drv_mouse_down(int64_t button);

void noa_ncgame_drv_rect(int64_t x, int64_t y, int64_t width, int64_t height,
                         int64_t r, int64_t g, int64_t b, bool filled);
void noa_ncgame_drv_line(int64_t x1, int64_t y1, int64_t x2, int64_t y2,
                         int64_t r, int64_t g, int64_t b);

int64_t noa_ncgame_drv_tex_load(const char *path);
void noa_ncgame_drv_tex_blit(int64_t handle, int64_t x, int64_t y,
                             int64_t width, int64_t height);
void noa_ncgame_drv_tex_blit_clip(int64_t handle, int64_t sx, int64_t sy,
                                  int64_t sw, int64_t sh, int64_t dx,
                                  int64_t dy, int64_t dw, int64_t dh);
void noa_ncgame_drv_tex_free(int64_t handle);

int64_t noa_ncgame_drv_ticks(void);
void noa_ncgame_drv_delay(int64_t ms);
int64_t noa_ncgame_drv_clock_new(void);
double noa_ncgame_drv_clock_tick(int64_t clock_id, int64_t fps);

#endif
