#include <errno.h>
#include <inttypes.h>
#include <stdio.h>
#include <sys/resource.h>

int main(void)
{
    struct rlimit initial;
    if (getrlimit(RLIMIT_NOFILE, &initial) == -1) {
        perror("initial getrlimit");
        return 1;
    }
    printf("initial soft=%ju hard=%ju\n",
           (uintmax_t)initial.rlim_cur, (uintmax_t)initial.rlim_max);

    const rlim_t wanted[] = {
        initial.rlim_cur + 64, 10240, 10241, initial.rlim_max
    };
    for (size_t i = 0; i < sizeof(wanted) / sizeof(wanted[0]); ++i) {
        const struct rlimit request = { .rlim_cur = wanted[i],
                                        .rlim_max = initial.rlim_max };
        struct rlimit actual;
        errno = 0;
        const int result = setrlimit(RLIMIT_NOFILE, &request);
        const int set_errno = errno;
        if (getrlimit(RLIMIT_NOFILE, &actual) == -1) {
            perror("subsequent getrlimit");
            return 1;
        }
        printf("requested_soft=%ju rc=%d errno=%d actual_soft=%ju actual_hard=%ju\n",
               (uintmax_t)wanted[i], result, set_errno,
               (uintmax_t)actual.rlim_cur, (uintmax_t)actual.rlim_max);
    }
    return 0;
}
