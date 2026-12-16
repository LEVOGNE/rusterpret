#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

static void record(const char *event, unsigned requested, unsigned actual) {
    const char *path = getenv("AZ5_BIND_LOG");
    if (path == NULL) return;
    int log = open(path, O_WRONLY | O_APPEND | O_CREAT, 0600);
    if (log < 0) return;
    char line[128];
    int length = snprintf(line, sizeof(line), "%d %s requested=%u bound=%u\n",
                          getpid(), event, requested, actual);
    if (length > 0 && (size_t)length < sizeof(line)) (void)write(log, line, (size_t)length);
    close(log);
}

static int confined_bind(int fd, const struct sockaddr *address, socklen_t length) {
    if (address == NULL || (address->sa_family != AF_INET && address->sa_family != AF_INET6)) {
        return bind(fd, address, length);
    }
    struct sockaddr_storage chosen = {0};
    socklen_t minimum = address->sa_family == AF_INET ? sizeof(struct sockaddr_in) : sizeof(struct sockaddr_in6);
    if (length < minimum || length > sizeof(chosen)) {
        errno = EINVAL;
        return -1;
    }
    memcpy(&chosen, address, length);
    in_port_t *port = address->sa_family == AF_INET
        ? &((struct sockaddr_in *)&chosen)->sin_port
        : &((struct sockaddr_in6 *)&chosen)->sin6_port;
    unsigned requested = ntohs(*port);
    // Reuse a closed listener address while prior connections remain in TIME_WAIT.
    // SO_REUSEADDR on TCP still rejects a bind to an active listener.
    int type = 0;
    socklen_t type_size = sizeof(type);
    if (getsockopt(fd, SOL_SOCKET, SO_TYPE, &type, &type_size) == 0 && type == SOCK_STREAM) {
        int enabled = 1;
        if (setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &enabled, sizeof(enabled)) != 0) return -1;
    }

    // The smoke probe uses the first port. Cargo tests use the remaining ports.
    const unsigned first = 25181, last = 25199;
    if (requested != 0 && requested != 8787) {
        if (requested < first || requested > last) {
            record("denied", requested, 0);
            errno = EACCES;
            return -1;
        }
        int result = bind(fd, address, length);
        if (result == 0) record("success", requested, requested);
        return result;
    }

    static _Atomic unsigned next;
    unsigned start = atomic_fetch_add(&next, 1);
    for (unsigned index = 0; index <= last - first; ++index) {
        unsigned candidate = first + (start + index) % (last - first + 1);
        *port = htons(candidate);
        if (bind(fd, (const struct sockaddr *)&chosen, length) == 0) {
            record("success", requested, candidate);
            return 0;
        }
        if (errno != EADDRINUSE) return -1;
    }
    record("exhausted", requested, 0);
    errno = EADDRINUSE;
    return -1;
}

#define INTERPOSE(new_function, old_function) \
    __attribute__((used, section("__DATA,__interpose"))) \
    static const struct { const void *replacement; const void *original; } \
    binding = {new_function, old_function}
INTERPOSE(confined_bind, bind);
