#include <time.h>
#include <unistd.h>

long long noa_time_now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (long long)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

long long noa_time_now_s(void) {
    return (long long)time(NULL);
}

void noa_time_sleep_ms(long long ms) {
    if (ms > 0) usleep((useconds_t)(ms * 1000));
}
