#include "_ncgame.h"

#include <SDL2/SDL.h>
#include <SDL2/SDL_image.h>

#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct TextureNode {
    SDL_Texture *texture;
    int64_t handle;
    struct TextureNode *next;
} TextureNode;

typedef struct ClockNode {
    int64_t id;
    Uint64 last_counter;
    struct ClockNode *next;
} ClockNode;

static SDL_Window *window;
static SDL_Renderer *renderer;
static TextureNode *textures;
static ClockNode *clocks;
static int64_t next_clock_id = 1;
static bool quit_flag;
static bool keys_down[SDL_NUM_SCANCODES];
static bool keys_pressed[SDL_NUM_SCANCODES];
static bool keys_released[SDL_NUM_SCANCODES];
static bool mouse_buttons[32];
static int64_t pointer_x;
static int64_t pointer_y;
static char last_error[256];

static void set_error(const char *message) {
    snprintf(last_error, sizeof(last_error), "%s", message ? message : "error SDL");
}

static void set_sdl_error(const char *operation) {
    snprintf(last_error, sizeof(last_error), "%s: %s", operation, SDL_GetError());
}

static int to_int(int64_t value) {
    if (value > INT_MAX) return INT_MAX;
    if (value < INT_MIN) return INT_MIN;
    return (int)value;
}

static Uint8 to_color(int64_t value) {
    if (value < 0) return 0;
    if (value > 255) return 255;
    return (Uint8)value;
}

static TextureNode *find_texture(int64_t handle) {
    for (TextureNode *node = textures; node; node = node->next) {
        if (node->handle == handle) return node;
    }
    return NULL;
}

static ClockNode *find_clock(int64_t id) {
    for (ClockNode *node = clocks; node; node = node->next) {
        if (node->id == id) return node;
    }
    return NULL;
}

int64_t noa_ncgame_drv_init(const char *title, int64_t width, int64_t height) {
    if (width <= 0 || height <= 0 || width > INT_MAX || height > INT_MAX) {
        set_error("el ancho y alto deben ser positivos y caber en int");
        return 0;
    }
    noa_ncgame_drv_quit();
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_TIMER | SDL_INIT_EVENTS) != 0) {
        set_sdl_error("SDL_Init");
        return 0;
    }

    IMG_Init(IMG_INIT_PNG | IMG_INIT_JPG);

    window = SDL_CreateWindow(title ? title : "Noa game",
                              SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED,
                              (int)width, (int)height, SDL_WINDOW_SHOWN);
    if (!window) {
        set_sdl_error("SDL_CreateWindow");
        IMG_Quit();
        SDL_Quit();
        return 0;
    }

    renderer = SDL_CreateRenderer(window, -1,
                                  SDL_RENDERER_ACCELERATED |
                                      SDL_RENDERER_PRESENTVSYNC);
    if (!renderer) {
        renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_SOFTWARE);
    }
    if (!renderer) {
        set_sdl_error("SDL_CreateRenderer");
        SDL_DestroyWindow(window);
        window = NULL;
        IMG_Quit();
        SDL_Quit();
        return 0;
    }

    memset(keys_down, 0, sizeof(keys_down));
    memset(keys_pressed, 0, sizeof(keys_pressed));
    memset(keys_released, 0, sizeof(keys_released));
    memset(mouse_buttons, 0, sizeof(mouse_buttons));
    quit_flag = false;
    int mouse_x = 0;
    int mouse_y = 0;
    SDL_GetMouseState(&mouse_x, &mouse_y);
    pointer_x = mouse_x;
    pointer_y = mouse_y;
    last_error[0] = '\0';
    return 1;
}

void noa_ncgame_drv_quit(void) {
    while (textures) {
        TextureNode *node = textures;
        textures = node->next;
        if (node->texture) SDL_DestroyTexture(node->texture);
        free(node);
    }
    while (clocks) {
        ClockNode *node = clocks;
        clocks = node->next;
        free(node);
    }
    if (renderer) SDL_DestroyRenderer(renderer);
    if (window) SDL_DestroyWindow(window);
    renderer = NULL;
    window = NULL;
    quit_flag = false;
    memset(keys_down, 0, sizeof(keys_down));
    memset(keys_pressed, 0, sizeof(keys_pressed));
    memset(keys_released, 0, sizeof(keys_released));
    memset(mouse_buttons, 0, sizeof(mouse_buttons));
    IMG_Quit();
    SDL_Quit();
}

void noa_ncgame_drv_clear(int64_t r, int64_t g, int64_t b) {
    if (!renderer) return;
    SDL_SetRenderDrawColor(renderer, to_color(r), to_color(g), to_color(b), 255);
    if (SDL_RenderClear(renderer) != 0) set_sdl_error("SDL_RenderClear");
}

void noa_ncgame_drv_present(void) {
    if (renderer) SDL_RenderPresent(renderer);
}

void noa_ncgame_drv_set_title(const char *title) {
    if (window && title) SDL_SetWindowTitle(window, title);
}

const char *noa_ncgame_drv_last_error(void) {
    return last_error;
}

void noa_ncgame_drv_poll(void) {
    memset(keys_pressed, 0, sizeof(keys_pressed));
    memset(keys_released, 0, sizeof(keys_released));
    SDL_Event event;
    while (SDL_PollEvent(&event)) {
        switch (event.type) {
            case SDL_QUIT:
                quit_flag = true;
                break;
            case SDL_KEYDOWN:
                if (event.key.keysym.scancode >= 0 &&
                    event.key.keysym.scancode < SDL_NUM_SCANCODES) {
                    int code = event.key.keysym.scancode;
                    if (!keys_down[code] && !event.key.repeat) keys_pressed[code] = true;
                    keys_down[code] = true;
                }
                break;
            case SDL_KEYUP:
                if (event.key.keysym.scancode >= 0 &&
                    event.key.keysym.scancode < SDL_NUM_SCANCODES) {
                    int code = event.key.keysym.scancode;
                    if (keys_down[code]) keys_released[code] = true;
                    keys_down[code] = false;
                }
                break;
            case SDL_MOUSEMOTION:
                pointer_x = event.motion.x;
                pointer_y = event.motion.y;
                break;
            case SDL_MOUSEBUTTONDOWN:
            case SDL_MOUSEBUTTONUP:
                pointer_x = event.button.x;
                pointer_y = event.button.y;
                if (event.button.button < sizeof(mouse_buttons)) {
                    mouse_buttons[event.button.button] = event.type == SDL_MOUSEBUTTONDOWN;
                }
                break;
            default:
                break;
        }
    }
}

bool noa_ncgame_drv_quit_requested(void) {
    return quit_flag;
}

bool noa_ncgame_drv_key_down(int64_t code) {
    return code >= 0 && code < SDL_NUM_SCANCODES && keys_down[code];
}

bool noa_ncgame_drv_key_pressed(int64_t code) {
    return code >= 0 && code < SDL_NUM_SCANCODES && keys_pressed[code];
}

bool noa_ncgame_drv_key_released(int64_t code) {
    return code >= 0 && code < SDL_NUM_SCANCODES && keys_released[code];
}

int64_t noa_ncgame_drv_mouse_x(void) {
    return pointer_x;
}

int64_t noa_ncgame_drv_mouse_y(void) {
    return pointer_y;
}

bool noa_ncgame_drv_mouse_down(int64_t button) {
    return button > 0 && button < (int64_t)sizeof(mouse_buttons) &&
           mouse_buttons[button];
}

void noa_ncgame_drv_rect(int64_t x, int64_t y, int64_t width, int64_t height,
                         int64_t r, int64_t g, int64_t b, bool filled) {
    if (!renderer || width <= 0 || height <= 0) return;
    SDL_Rect rect = {to_int(x), to_int(y), to_int(width), to_int(height)};
    SDL_SetRenderDrawColor(renderer, to_color(r), to_color(g), to_color(b), 255);
    int result = filled ? SDL_RenderFillRect(renderer, &rect)
                        : SDL_RenderDrawRect(renderer, &rect);
    if (result != 0) set_sdl_error("SDL_RenderDrawRect");
}

void noa_ncgame_drv_line(int64_t x1, int64_t y1, int64_t x2, int64_t y2,
                         int64_t r, int64_t g, int64_t b) {
    if (!renderer) return;
    SDL_SetRenderDrawColor(renderer, to_color(r), to_color(g), to_color(b), 255);
    if (SDL_RenderDrawLine(renderer, to_int(x1), to_int(y1), to_int(x2),
                           to_int(y2)) != 0) {
        set_sdl_error("SDL_RenderDrawLine");
    }
}

int64_t noa_ncgame_drv_tex_load(const char *path) {
    if (!renderer || !path || !path[0]) {
        set_error("se requiere un renderer activo y una ruta de imagen");
        return 0;
    }
    SDL_Surface *surface = IMG_Load(path);
    if (!surface) {
        set_error(IMG_GetError());
        return 0;
    }
    SDL_Texture *texture = SDL_CreateTextureFromSurface(renderer, surface);
    SDL_FreeSurface(surface);
    if (!texture) {
        set_sdl_error("SDL_CreateTextureFromSurface");
        return 0;
    }
    TextureNode *node = malloc(sizeof(*node));
    if (!node) {
        SDL_DestroyTexture(texture);
        set_error("sin memoria para registrar la textura");
        return 0;
    }
    node->texture = texture;
    node->handle = (int64_t)(intptr_t)texture;
    node->next = textures;
    textures = node;
    last_error[0] = '\0';
    return node->handle;
}

void noa_ncgame_drv_tex_blit(int64_t handle, int64_t x, int64_t y,
                             int64_t width, int64_t height) {
    TextureNode *node = find_texture(handle);
    if (!renderer || !node) {
        set_error("handle de textura inválido o renderer inactivo");
        return;
    }
    int texture_width = 0;
    int texture_height = 0;
    if (SDL_QueryTexture(node->texture, NULL, NULL, &texture_width,
                         &texture_height) != 0) {
        set_sdl_error("SDL_QueryTexture");
        return;
    }
    SDL_Rect dest = {to_int(x), to_int(y),
                     to_int(width > 0 ? width : texture_width),
                     to_int(height > 0 ? height : texture_height)};
    if (SDL_RenderCopy(renderer, node->texture, NULL, &dest) != 0) {
        set_sdl_error("SDL_RenderCopy");
    }
}

void noa_ncgame_drv_tex_blit_clip(int64_t handle, int64_t sx, int64_t sy,
                                  int64_t sw, int64_t sh, int64_t dx,
                                  int64_t dy, int64_t dw, int64_t dh) {
    TextureNode *node = find_texture(handle);
    if (!renderer || !node || sw <= 0 || sh <= 0 || dw <= 0 || dh <= 0) {
        set_error("handle de textura o dimensiones inválidos");
        return;
    }
    SDL_Rect source = {to_int(sx), to_int(sy), to_int(sw), to_int(sh)};
    SDL_Rect dest = {to_int(dx), to_int(dy), to_int(dw), to_int(dh)};
    if (SDL_RenderCopy(renderer, node->texture, &source, &dest) != 0) {
        set_sdl_error("SDL_RenderCopy");
    }
}

void noa_ncgame_drv_tex_free(int64_t handle) {
    TextureNode **link = &textures;
    while (*link) {
        if ((*link)->handle == handle) {
            TextureNode *node = *link;
            *link = node->next;
            SDL_DestroyTexture(node->texture);
            free(node);
            return;
        }
        link = &(*link)->next;
    }
    set_error("handle de textura desconocido");
}

int64_t noa_ncgame_drv_ticks(void) {
    return (int64_t)SDL_GetTicks64();
}

void noa_ncgame_drv_delay(int64_t ms) {
    if (ms > 0) SDL_Delay(ms > UINT_MAX ? UINT_MAX : (Uint32)ms);
}

int64_t noa_ncgame_drv_clock_new(void) {
    ClockNode *node = malloc(sizeof(*node));
    if (!node) {
        set_error("sin memoria para crear el reloj");
        return 0;
    }
    node->id = next_clock_id++;
    node->last_counter = SDL_GetPerformanceCounter();
    node->next = clocks;
    clocks = node;
    return node->id;
}

double noa_ncgame_drv_clock_tick(int64_t clock_id, int64_t fps) {
    ClockNode *clock = find_clock(clock_id);
    if (!clock) {
        set_error("identificador de reloj inválido");
        return 0.0;
    }
    Uint64 frequency = SDL_GetPerformanceFrequency();
    if (frequency == 0) {
        set_error("el contador de rendimiento de SDL no está disponible");
        return 0.0;
    }
    Uint64 now = SDL_GetPerformanceCounter();
    if (fps > 0) {
        Uint64 target = frequency / (Uint64)fps;
        Uint64 elapsed = now - clock->last_counter;
        if (elapsed < target) {
            Uint64 remaining = target - elapsed;
            Uint32 delay_ms = (Uint32)((remaining * 1000) / frequency);
            if (delay_ms > 0) SDL_Delay(delay_ms);
            now = SDL_GetPerformanceCounter();
        }
    }
    double dt = (double)(now - clock->last_counter) / (double)frequency;
    clock->last_counter = now;
    return dt;
}
