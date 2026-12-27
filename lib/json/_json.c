#include <stdlib.h>
#include <string.h>
#include <stdio.h>

typedef struct JsonNode {
    int type;
    double num;
    int b;
    char *str;
    struct JsonNode **items;
    char **keys;
    long long count;
} JsonNode;

typedef struct {
    const char *p;
    const char *end;
} JParse;

static void jskip(JParse *s) {
    while (s->p < s->end && (*s->p == ' ' || *s->p == '\t' || *s->p == '\n' || *s->p == '\r')) s->p++;
}

static JsonNode *jnode(int type) {
    JsonNode *n = calloc(1, sizeof(JsonNode));
    n->type = type;
    return n;
}

static void jfree(JsonNode *n) {
    if (!n) return;
    free(n->str);
    for (long long i = 0; i < n->count; i++) {
        jfree(n->items[i]);
        if (n->keys) free(n->keys[i]);
    }
    free(n->items);
    free(n->keys);
    free(n);
}

static void jpush(JsonNode *n, char *key, JsonNode *child) {
    n->items = realloc(n->items, sizeof(JsonNode *) * (size_t)(n->count + 1));
    if (n->keys) n->keys = realloc(n->keys, sizeof(char *) * (size_t)(n->count + 1));
    n->items[n->count] = child;
    if (n->keys) n->keys[n->count] = key;
    n->count++;
}

static int jlit(JParse *s, const char *word) {
    size_t len = strlen(word);
    if ((size_t)(s->end - s->p) < len || strncmp(s->p, word, len) != 0) return 0;
    s->p += len;
    return 1;
}

static int jhex(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static int junicode(JParse *s, unsigned int *out) {
    if (s->end - s->p < 4) return 0;
    unsigned int cp = 0;
    for (int i = 0; i < 4; i++) {
        int h = jhex(s->p[i]);
        if (h < 0) return 0;
        cp = (cp << 4) | (unsigned int)h;
    }
    s->p += 4;
    *out = cp;
    return 1;
}

static int jutf8(unsigned int cp, char *out) {
    if (cp < 0x80) { out[0] = (char)cp; return 1; }
    if (cp < 0x800) {
        out[0] = (char)(0xC0 | (cp >> 6));
        out[1] = (char)(0x80 | (cp & 0x3F));
        return 2;
    }
    if (cp < 0x10000) {
        out[0] = (char)(0xE0 | (cp >> 12));
        out[1] = (char)(0x80 | ((cp >> 6) & 0x3F));
        out[2] = (char)(0x80 | (cp & 0x3F));
        return 3;
    }
    out[0] = (char)(0xF0 | (cp >> 18));
    out[1] = (char)(0x80 | ((cp >> 12) & 0x3F));
    out[2] = (char)(0x80 | ((cp >> 6) & 0x3F));
    out[3] = (char)(0x80 | (cp & 0x3F));
    return 4;
}

static char *jstring(JParse *s) {
    if (s->p >= s->end || *s->p != '"') return NULL;
    s->p++;
    size_t cap = 16, len = 0;
    char *out = malloc(cap);
    while (s->p < s->end && *s->p != '"') {
        char c = *s->p;
        if (c == '\\') {
            s->p++;
            if (s->p >= s->end) goto fail;
            char e = *s->p++;
            char esc;
            switch (e) {
                case '"': esc = '"'; break;
                case '\\': esc = '\\'; break;
                case '/': esc = '/'; break;
                case 'b': esc = '\b'; break;
                case 'f': esc = '\f'; break;
                case 'n': esc = '\n'; break;
                case 'r': esc = '\r'; break;
                case 't': esc = '\t'; break;
                case 'u': {
                    unsigned int cp;
                    if (!junicode(s, &cp)) goto fail;
                    if (cp >= 0xD800 && cp <= 0xDBFF && s->end - s->p >= 6 && s->p[0] == '\\' && s->p[1] == 'u') {
                        JParse save = *s;
                        s->p += 2;
                        unsigned int lo;
                        if (junicode(s, &lo) && lo >= 0xDC00 && lo <= 0xDFFF) {
                            cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                        } else {
                            *s = save;
                        }
                    }
                    char tmp[4];
                    int n = jutf8(cp, tmp);
                    for (int i = 0; i < n; i++) {
                        if (len + 1 >= cap) { cap *= 2; out = realloc(out, cap); }
                        out[len++] = tmp[i];
                    }
                    continue;
                }
                default: goto fail;
            }
            if (len + 1 >= cap) { cap *= 2; out = realloc(out, cap); }
            out[len++] = esc;
        } else {
            if (len + 1 >= cap) { cap *= 2; out = realloc(out, cap); }
            out[len++] = c;
            s->p++;
        }
    }
    if (s->p >= s->end) goto fail;
    s->p++;
    out[len] = 0;
    return out;
fail:
    free(out);
    return NULL;
}

static JsonNode *jvalue(JParse *s);

static JsonNode *jarray(JParse *s) {
    s->p++;
    JsonNode *n = jnode(4);
    jskip(s);
    if (s->p < s->end && *s->p == ']') { s->p++; return n; }
    for (;;) {
        jskip(s);
        JsonNode *child = jvalue(s);
        if (!child) { jfree(n); return NULL; }
        jpush(n, NULL, child);
        jskip(s);
        if (s->p < s->end && *s->p == ',') { s->p++; continue; }
        if (s->p < s->end && *s->p == ']') { s->p++; return n; }
        jfree(n);
        return NULL;
    }
}

static JsonNode * jobject(JParse *s) {
    s->p++;
    JsonNode *n = jnode(5);
    jskip(s);
    if (s->p < s->end && *s->p == '}') { s->p++; return n; }
    for (;;) {
        jskip(s);
        char *key = jstring(s);
        if (!key) { jfree(n); return NULL; }
        jskip(s);
        if (s->p >= s->end || *s->p != ':') { free(key); jfree(n); return NULL; }
        s->p++;
        jskip(s);
        JsonNode *child = jvalue(s);
        if (!child) { free(key); jfree(n); return NULL; }
        n->keys = realloc(n->keys, sizeof(char *) * (size_t)(n->count + 1));
        jpush(n, key, child);
        jskip(s);
        if (s->p < s->end && *s->p == ',') { s->p++; continue; }
        if (s->p < s->end && *s->p == '}') { s->p++; return n; }
        jfree(n);
        return NULL;
    }
}

static JsonNode *jvalue(JParse *s) {
    jskip(s);
    if (s->p >= s->end) return NULL;
    char c = *s->p;
    if (c == '{') return jobject(s);
    if (c == '[') return jarray(s);
    if (c == '"') {
        char *str = jstring(s);
        if (!str) return NULL;
        JsonNode *n = jnode(3);
        n->str = str;
        return n;
    }
    if (c == 't') {
        JsonNode *n = jnode(1);
        if (!jlit(s, "true")) { jfree(n); return NULL; }
        n->b = 1;
        return n;
    }
    if (c == 'f') {
        JsonNode *n = jnode(1);
        if (!jlit(s, "false")) { jfree(n); return NULL; }
        n->b = 0;
        return n;
    }
    if (c == 'n') {
        JsonNode *n = jnode(0);
        if (!jlit(s, "null")) { jfree(n); return NULL; }
        return n;
    }
    if (c == '-' || (c >= '0' && c <= '9')) {
        char *endptr = NULL;
        double v = strtod(s->p, &endptr);
        if (endptr == s->p || endptr > s->end) return NULL;
        s->p = endptr;
        JsonNode *n = jnode(2);
        n->num = v;
        return n;
    }
    return NULL;
}

char *noa_json_parse(const char *text) {
    JParse s;
    s.p = text;
    s.end = text + strlen(text);
    JsonNode *n = jvalue(&s);
    if (!n) return NULL;
    jskip(&s);
    if (s.p != s.end) { jfree(n); return NULL; }
    return (char *)n;
}

long long noa_json_type(char *handle) {
    return handle ? ((JsonNode *)handle)->type : -1;
}

long long noa_json_size(char *handle) {
    JsonNode *n = (JsonNode *)handle;
    if (!n || (n->type != 4 && n->type != 5)) return -1;
    return n->count;
}

char *noa_json_at(char *handle, long long index) {
    JsonNode *n = (JsonNode *)handle;
    if (!n || n->type != 4 || index < 0 || index >= n->count) return NULL;
    return (char *)n->items[index];
}

char *noa_json_field(char *handle, const char *key) {
    JsonNode *n = (JsonNode *)handle;
    if (!n || n->type != 5) return NULL;
    for (long long i = 0; i < n->count; i++) {
        if (strcmp(n->keys[i], key) == 0) return (char *)n->items[i];
    }
    return NULL;
}

double noa_json_number(char *handle) {
    JsonNode *n = (JsonNode *)handle;
    return n && n->type == 2 ? n->num : 0.0;
}

long long noa_json_bool(char *handle) {
    JsonNode *n = (JsonNode *)handle;
    return n && n->type == 1 ? n->b : 0;
}

char *noa_json_string(char *handle) {
    JsonNode *n = (JsonNode *)handle;
    return n && n->type == 3 ? n->str : NULL;
}

typedef struct {
    char *buf;
    size_t len;
    size_t cap;
} JBuf;

static void jbuf_put(JBuf *b, const char *s, size_t n) {
    if (b->len + n + 1 > b->cap) {
        while (b->len + n + 1 > b->cap) b->cap *= 2;
        b->buf = realloc(b->buf, b->cap);
    }
    memcpy(b->buf + b->len, s, n);
    b->len += n;
    b->buf[b->len] = 0;
}

static void jbuf_str(JBuf *b, const char *s) { jbuf_put(b, s, strlen(s)); }

static void jwrite(JBuf *b, JsonNode *n) {
    if (!n) { jbuf_str(b, "null"); return; }
    switch (n->type) {
        case 0: jbuf_str(b, "null"); break;
        case 1: jbuf_str(b, n->b ? "true" : "false"); break;
        case 2: {
            char tmp[40];
            if (n->num == (double)(long long)n->num) {
                snprintf(tmp, sizeof(tmp), "%lld", (long long)n->num);
            } else {
                for (int prec = 15; prec <= 17; prec++) {
                    snprintf(tmp, sizeof(tmp), "%.*g", prec, n->num);
                    if (strtod(tmp, NULL) == n->num) break;
                }
            }
            jbuf_str(b, tmp);
            break;
        }
        case 3: {
            jbuf_put(b, "\"", 1);
            for (const char *p = n->str; *p; p++) {
                unsigned char c = (unsigned char)*p;
                if (c == '"' || c == '\\') { char e[2] = {'\\', (char)c}; jbuf_put(b, e, 2); }
                else if (c == '\n') jbuf_str(b, "\\n");
                else if (c == '\r') jbuf_str(b, "\\r");
                else if (c == '\t') jbuf_str(b, "\\t");
                else if (c < 0x20) { char e[8]; snprintf(e, sizeof(e), "\\u%04x", c); jbuf_str(b, e); }
                else jbuf_put(b, (const char *)&c, 1);
            }
            jbuf_put(b, "\"", 1);
            break;
        }
        case 4: {
            jbuf_put(b, "[", 1);
            for (long long i = 0; i < n->count; i++) {
                if (i) jbuf_put(b, ",", 1);
                jwrite(b, n->items[i]);
            }
            jbuf_put(b, "]", 1);
            break;
        }
        case 5: {
            jbuf_put(b, "{", 1);
            for (long long i = 0; i < n->count; i++) {
                if (i) jbuf_put(b, ",", 1);
                JsonNode keynode;
                memset(&keynode, 0, sizeof(keynode));
                keynode.type = 3;
                keynode.str = n->keys[i];
                jwrite(b, &keynode);
                jbuf_put(b, ":", 1);
                jwrite(b, n->items[i]);
            }
            jbuf_put(b, "}", 1);
            break;
        }
    }
}

char *noa_json_stringify(char *handle) {
    JsonNode *n = (JsonNode *)handle;
    JBuf b;
    b.cap = 64;
    b.len = 0;
    b.buf = malloc(b.cap);
    b.buf[0] = 0;
    jwrite(&b, n);
    return b.buf;
}

void noa_json_free(char *handle) {
    jfree((JsonNode *)handle);
}
