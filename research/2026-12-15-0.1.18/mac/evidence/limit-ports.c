#include <arpa/inet.h>
#include <errno.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>

static int scoped_bind(int fd, const struct sockaddr *address, socklen_t len) {
    if (address->sa_family != AF_INET && address->sa_family != AF_INET6) {
        return bind(fd, address, len);
    }
    struct sockaddr_storage copy = {0};
    if (len > sizeof copy || len < (address->sa_family == AF_INET ? sizeof(struct sockaddr_in) : sizeof(struct sockaddr_in6))) {
        errno = EINVAL;
        return -1;
    }
    __builtin_memcpy(&copy, address, len);
    in_port_t *port = address->sa_family == AF_INET
        ? &((struct sockaddr_in *)&copy)->sin_port
        : &((struct sockaddr_in6 *)&copy)->sin6_port;
    unsigned first = 28501, last = 28519;
    unsigned requested = ntohs(*port);
    if (requested) {
        if (requested >= first && requested <= last) {
            return bind(fd, address, len);
        }
        fprintf(stderr, "AZ5 refused out-of-range listener %u (PID %d)\n", requested, getpid());
        errno = EACCES;
        return -1;
    }
    static _Atomic unsigned next;
    unsigned start = atomic_fetch_add(&next, 1);
    for (unsigned index = 0; index <= last - first; ++index) {
        unsigned candidate = first + (start + index) % (last - first + 1);
        *port = htons(candidate);
        if (bind(fd, (const struct sockaddr *)&copy, len) == 0) {
            const char *path = getenv("AZ5_BIND_LOG");
            if (path) {
                FILE *log = fopen(path, "a");
                if (log) {
                    fprintf(log, "%d port-zero -> %u\n", getpid(), candidate);
                    fclose(log);
                }
            }
            return 0;
        }
        if (errno != EADDRINUSE) {
            return -1;
        }
    }
    errno = EADDRINUSE;
    return -1;
}
__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement, *original; } pair = {scoped_bind, bind};
