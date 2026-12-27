#include "_zgx.h"

#include <SDL2/SDL.h>
#include <SDL2/SDL_ttf.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ZGX_LABEL = 1, ZGX_BUTTON = 2, ZGX_HOURGLASS = 3, ZGX_MAX_WIDGETS = 256 };

typedef struct {
    int64_t id;
    int type;
    char *text;
    TTF_Font *font;
    int64_t remaining;
    int64_t total;
    SDL_Rect bounds;
} ZgxWidget;

typedef struct {
    SDL_Window *window;
    SDL_Renderer *renderer;
    TTF_Font *font;
    ZgxWidget widgets[ZGX_MAX_WIDGETS];
    size_t widget_count;
    int64_t next_id;
    bool open;
} ZgxContext;

static ZgxContext *active_context;
static char last_error[256];

static void set_error(const char *message) {
    snprintf(last_error, sizeof(last_error), "%s", message);
}

static void clear_error(void) {
    last_error[0] = '\0';
}

const char *noa_zgx_last_error(void) {
    return last_error;
}

int64_t noa_zgx_version(void) {
    return 1;
}

static TTF_Font *open_system_font(int size) {
    static const char *paths[] = {
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "C:/Windows/Fonts/arial.ttf",
        NULL
    };
    for (size_t i = 0; paths[i] != NULL; ++i) {
        TTF_Font *font = TTF_OpenFont(paths[i], size);
        if (font != NULL) {
            return font;
        }
    }
    return NULL;
}

static ZgxContext *get_context(const char *handle) {
    if (handle == NULL || active_context == NULL ||
        handle != (const char *)active_context) {
        set_error("ventana zgx inexistente o ya cerrada");
        return NULL;
    }
    return active_context;
}

char *noa_zgx_window(const char *title, int64_t width, int64_t height) {
    clear_error();
    if (active_context != NULL) {
        set_error("zgx solo permite una ventana activa");
        return NULL;
    }
    if (title == NULL || width < 160 || height < 120 || width > 8192 || height > 8192) {
        set_error("título o tamaño de ventana inválido");
        return NULL;
    }
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_EVENTS) != 0) {
        set_error(SDL_GetError());
        return NULL;
    }
    if (TTF_Init() != 0) {
        set_error(TTF_GetError());
        SDL_Quit();
        return NULL;
    }

    ZgxContext *context = calloc(1, sizeof(*context));
    if (context == NULL) {
        set_error("memoria insuficiente al crear la ventana");
        TTF_Quit();
        SDL_Quit();
        return NULL;
    }
    context->window = SDL_CreateWindow(title, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED,
                                       (int)width, (int)height, SDL_WINDOW_SHOWN);
    if (context->window == NULL) {
        set_error(SDL_GetError());
        free(context);
        TTF_Quit();
        SDL_Quit();
        return NULL;
    }
    context->renderer = SDL_CreateRenderer(context->window, -1,
                                            SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
    if (context->renderer == NULL) {
        context->renderer = SDL_CreateRenderer(context->window, -1, SDL_RENDERER_SOFTWARE);
    }
    if (context->renderer == NULL) {
        set_error(SDL_GetError());
        SDL_DestroyWindow(context->window);
        free(context);
        TTF_Quit();
        SDL_Quit();
        return NULL;
    }
    context->font = open_system_font(16);
    if (context->font == NULL) {
        set_error("no se encontró una fuente del sistema compatible con SDL_ttf");
        SDL_DestroyRenderer(context->renderer);
        SDL_DestroyWindow(context->window);
        free(context);
        TTF_Quit();
        SDL_Quit();
        return NULL;
    }
    context->open = true;
    context->next_id = 1;
    active_context = context;
    clear_error();
    return (char *)context;
}

static int64_t add_widget(const char *handle, const char *text, int type,
                          int64_t x, int64_t y, int64_t width, int64_t height,
                          int64_t font_size) {
    clear_error();
    ZgxContext *context = get_context(handle);
    if (context == NULL) return 0;
    if (text == NULL || x < 0 || y < 0 || width < 1 || height < 1 ||
        x > 8192 || y > 8192 || width > 8192 || height > 8192) {
        set_error("texto o dimensiones de control inválidos");
        return 0;
    }
    if (font_size < 0 || font_size > 256 ||
        (type == ZGX_LABEL && font_size > 0 && font_size < 8)) {
        set_error("tamaño de fuente inválido");
        return 0;
    }
    if (context->widget_count == ZGX_MAX_WIDGETS) {
        set_error("se alcanzó el límite de 256 controles por ventana");
        return 0;
    }
    char *text_copy = strdup(text);
    if (text_copy == NULL) {
        set_error("memoria insuficiente al crear el control");
        return 0;
    }
    TTF_Font *widget_font = font_size == 0 ? NULL : open_system_font((int)font_size);
    if (font_size > 0 && widget_font == NULL) {
        free(text_copy);
        set_error("no se pudo cargar la fuente del control");
        return 0;
    }
    int64_t id = context->next_id++;
    context->widgets[context->widget_count++] = (ZgxWidget) {
        .id = id,
        .type = type,
        .text = text_copy,
        .font = widget_font,
        .remaining = type == ZGX_HOURGLASS ? 1 : 0,
        .total = type == ZGX_HOURGLASS ? 1 : 0,
        .bounds = { (int)x, (int)y, (int)width, (int)height }
    };
    return id;
}

int64_t noa_zgx_label(const char *window, const char *text, int64_t x, int64_t y) {
    return add_widget(window, text, ZGX_LABEL, x, y, 1, 1, 0);
}

int64_t noa_zgx_label_sized(const char *window, const char *text, int64_t x, int64_t y,
                            int64_t font_size) {
    if (font_size < 8 || font_size > 256) {
        clear_error();
        set_error("tamaño de fuente inválido");
        return 0;
    }
    return add_widget(window, text, ZGX_LABEL, x, y, 1, 1, font_size);
}

int64_t noa_zgx_set_label(const char *window, int64_t id, const char *text) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return 0;
    if (text == NULL) {
        set_error("el texto de la etiqueta no puede ser nulo");
        return 0;
    }
    for (size_t i = 0; i < context->widget_count; ++i) {
        ZgxWidget *widget = &context->widgets[i];
        if (widget->id != id) continue;
        if (widget->type != ZGX_LABEL) {
            set_error("el control indicado no es una etiqueta");
            return 0;
        }
        char *text_copy = strdup(text);
        if (text_copy == NULL) {
            set_error("memoria insuficiente al actualizar la etiqueta");
            return 0;
        }
        free(widget->text);
        widget->text = text_copy;
        return 1;
    }
    set_error("etiqueta zgx inexistente");
    return 0;
}

int64_t noa_zgx_hourglass(const char *window, int64_t x, int64_t y,
                          int64_t width, int64_t height) {
    if (width < 80 || height < 100) {
        clear_error();
        set_error("dimensiones del reloj de arena inválidas");
        return 0;
    }
    return add_widget(window, "", ZGX_HOURGLASS, x, y, width, height, 0);
}

int64_t noa_zgx_set_hourglass(const char *window, int64_t id, int64_t remaining,
                              int64_t total) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return 0;
    if (total <= 0 || remaining < 0 || remaining > total) {
        set_error("tiempo del reloj de arena inválido");
        return 0;
    }
    for (size_t i = 0; i < context->widget_count; ++i) {
        ZgxWidget *widget = &context->widgets[i];
        if (widget->id != id) continue;
        if (widget->type != ZGX_HOURGLASS) {
            set_error("el control indicado no es un reloj de arena");
            return 0;
        }
        widget->remaining = remaining;
        widget->total = total;
        return 1;
    }
    set_error("reloj de arena zgx inexistente");
    return 0;
}

int64_t noa_zgx_button(const char *window, const char *text, int64_t x, int64_t y,
                       int64_t width, int64_t height) {
    return add_widget(window, text, ZGX_BUTTON, x, y, width, height, 0);
}

static void draw_hourglass(SDL_Renderer *renderer, const ZgxWidget *widget) {
    const SDL_Rect bounds = widget->bounds;
    int center_x = bounds.x + bounds.w / 2;
    int middle_y = bounds.y + bounds.h / 2;
    int margin_x = bounds.w / 8;
    int maximum_half_width = (bounds.w - margin_x * 2) / 2;
    int neck_half_width = 5;
    int cap_height = bounds.h / 14;
    int top_y = bounds.y + cap_height + 5;
    int bottom_y = bounds.y + bounds.h - cap_height - 5;
    int top_height = middle_y - top_y;
    int bottom_height = bottom_y - middle_y;
    double remaining_ratio = (double)widget->remaining / (double)widget->total;
    int sand_top = middle_y - (int)(top_height * remaining_ratio);
    int sand_bottom = middle_y + (int)(bottom_height * remaining_ratio);

    SDL_SetRenderDrawColor(renderer, 54, 92, 190, 255);
    for (int y = top_y + 1; y < middle_y; ++y) {
        if (y < sand_top) continue;
        int half_width = neck_half_width +
            (maximum_half_width - neck_half_width) * (middle_y - y) / top_height;
        SDL_RenderDrawLine(renderer, center_x - half_width + 2, y,
                           center_x + half_width - 2, y);
    }
    for (int y = middle_y + 1; y < bottom_y; ++y) {
        if (y < sand_bottom) continue;
        int half_width = neck_half_width +
            (maximum_half_width - neck_half_width) * (y - middle_y) / bottom_height;
        SDL_RenderDrawLine(renderer, center_x - half_width + 2, y,
                           center_x + half_width - 2, y);
    }

    SDL_SetRenderDrawColor(renderer, 54, 62, 75, 255);
    for (int y = top_y; y <= middle_y; ++y) {
        int half_width = neck_half_width +
            (maximum_half_width - neck_half_width) * (middle_y - y) / top_height;
        SDL_RenderDrawPoint(renderer, center_x - half_width, y);
        SDL_RenderDrawPoint(renderer, center_x + half_width, y);
    }
    for (int y = middle_y; y <= bottom_y; ++y) {
        int half_width = neck_half_width +
            (maximum_half_width - neck_half_width) * (y - middle_y) / bottom_height;
        SDL_RenderDrawPoint(renderer, center_x - half_width, y);
        SDL_RenderDrawPoint(renderer, center_x + half_width, y);
    }

    SDL_Rect top_cap = { bounds.x + margin_x, bounds.y, bounds.w - margin_x * 2, cap_height };
    SDL_Rect bottom_cap = {
        bounds.x + margin_x, bounds.y + bounds.h - cap_height,
        bounds.w - margin_x * 2, cap_height
    };
    SDL_SetRenderDrawColor(renderer, 151, 91, 43, 255);
    SDL_RenderFillRect(renderer, &top_cap);
    SDL_RenderFillRect(renderer, &bottom_cap);
    SDL_SetRenderDrawColor(renderer, 99, 59, 31, 255);
    SDL_RenderDrawRect(renderer, &top_cap);
    SDL_RenderDrawRect(renderer, &bottom_cap);
}

static void draw_text(ZgxContext *context, TTF_Font *font, const char *text, int x, int y,
                      SDL_Color color, bool centered, int width, int height) {
    SDL_Surface *surface = TTF_RenderUTF8_Blended(font, text, color);
    if (surface == NULL) {
        set_error(TTF_GetError());
        return;
    }
    SDL_Texture *texture = SDL_CreateTextureFromSurface(context->renderer, surface);
    if (texture == NULL) {
        set_error(SDL_GetError());
        SDL_FreeSurface(surface);
        return;
    }
    SDL_Rect destination = { x, y, surface->w, surface->h };
    if (centered) {
        destination.x += (width - surface->w) / 2;
        destination.y += (height - surface->h) / 2;
    }
    SDL_RenderCopy(context->renderer, texture, NULL, &destination);
    SDL_DestroyTexture(texture);
    SDL_FreeSurface(surface);
}

void noa_zgx_render(const char *window) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return;
    SDL_SetRenderDrawColor(context->renderer, 246, 248, 252, 255);
    SDL_RenderClear(context->renderer);
    for (size_t i = 0; i < context->widget_count; ++i) {
        ZgxWidget *widget = &context->widgets[i];
        if (widget->type == ZGX_HOURGLASS) {
            draw_hourglass(context->renderer, widget);
        } else if (widget->type == ZGX_BUTTON) {
            SDL_SetRenderDrawColor(context->renderer, 55, 111, 230, 255);
            SDL_RenderFillRect(context->renderer, &widget->bounds);
            SDL_SetRenderDrawColor(context->renderer, 35, 83, 190, 255);
            SDL_RenderDrawRect(context->renderer, &widget->bounds);
            draw_text(context, context->font, widget->text, widget->bounds.x, widget->bounds.y,
                      (SDL_Color){ 255, 255, 255, 255 }, true,
                      widget->bounds.w, widget->bounds.h);
        } else {
            draw_text(context, widget->font != NULL ? widget->font : context->font,
                      widget->text, widget->bounds.x, widget->bounds.y,
                      (SDL_Color){ 35, 42, 55, 255 }, false, 0, 0);
        }
    }
    SDL_RenderPresent(context->renderer);
}

int64_t noa_zgx_poll(const char *window) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return 0;
    SDL_Event event;
    if (SDL_WaitEventTimeout(&event, 16)) {
        do {
            if (event.type == SDL_QUIT ||
                (event.type == SDL_WINDOWEVENT &&
                 event.window.event == SDL_WINDOWEVENT_CLOSE)) {
                context->open = false;
                break;
            }
            if (event.type == SDL_MOUSEBUTTONUP &&
                event.button.button == SDL_BUTTON_LEFT) {
                for (size_t i = 0; i < context->widget_count; ++i) {
                    ZgxWidget *widget = &context->widgets[i];
                    if (widget->type == ZGX_BUTTON &&
                        SDL_PointInRect(&(SDL_Point){ event.button.x, event.button.y },
                                        &widget->bounds)) {
                        noa_zgx_render(window);
                        return widget->id;
                    }
                }
            }
        } while (SDL_PollEvent(&event));
    }
    noa_zgx_render(window);
    return context->open ? 0 : -1;
}

bool noa_zgx_is_open(const char *window) {
    ZgxContext *context = get_context(window);
    return context != NULL && context->open;
}

void noa_zgx_set_title(const char *window, const char *title) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return;
    if (title == NULL) {
        set_error("el título de la ventana no puede ser nulo");
        return;
    }
    SDL_SetWindowTitle(context->window, title);
}

void noa_zgx_close(const char *window) {
    clear_error();
    ZgxContext *context = get_context(window);
    if (context == NULL) return;
    for (size_t i = 0; i < context->widget_count; ++i) {
        free(context->widgets[i].text);
        if (context->widgets[i].font != NULL) {
            TTF_CloseFont(context->widgets[i].font);
        }
    }
    TTF_CloseFont(context->font);
    SDL_DestroyRenderer(context->renderer);
    SDL_DestroyWindow(context->window);
    free(context);
    active_context = NULL;
    TTF_Quit();
    SDL_Quit();
}
