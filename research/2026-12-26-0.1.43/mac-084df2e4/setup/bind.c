#include <arpa/inet.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>

static void record(const char *event, unsigned port) {
    const char *path = getenv("MAC43_BIND_LOG");
    FILE *log = path ? fopen(path, "a") : NULL;
    if (log) {
        fprintf(log, "%s pid=%d process=%s port=%u\n", event, getpid(), getprogname(), port);
        fclose(log);
    }
}

static int assigned_bind(int fd, const struct sockaddr *address, socklen_t len) {
    if (address && address->sa_family == AF_UNIX)
        return bind(fd, address, len);
    if (!address || address->sa_family != AF_INET || len != sizeof(struct sockaddr_in)) {
        record("rejected-family", 0);
        errno = EACCES;
        return -1;
    }

    struct sockaddr_in local = *(const struct sockaddr_in *)address;
    const unsigned port = ntohs(local.sin_port);
    if (local.sin_addr.s_addr != htonl(INADDR_LOOPBACK) ||
        (port && (port < 26800 || port > 26819))) {
        record("rejected-address", port);
        errno = EACCES;
        return -1;
    }

    int reuse = 1;
    if (setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &reuse, sizeof(reuse)) < 0)
        return -1;
    for (unsigned candidate = port ? port : 26800; candidate <= (port ? port : 26819); candidate++) {
        local.sin_port = htons(candidate);
        if (bind(fd, (const struct sockaddr *)&local, len) == 0) {
            record("bound-loopback", candidate);
            return 0;
        }
        if (errno != EADDRINUSE)
            return -1;
    }
    record("range-exhausted", port);
    errno = EADDRINUSE;
    return -1;
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement; const void *original; } binding = {
    (const void *)assigned_bind, (const void *)bind
};
