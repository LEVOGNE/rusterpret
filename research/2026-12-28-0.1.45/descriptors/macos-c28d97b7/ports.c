#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>

static int assigned_bind(int fd, const struct sockaddr *address, socklen_t len) {
    if (!address || address->sa_family != AF_INET || len < sizeof(struct sockaddr_in)) {
        errno = EACCES;
        return -1;
    }
    struct sockaddr_in local = *(const struct sockaddr_in *)address;
    if (ntohl(local.sin_addr.s_addr) != INADDR_LOOPBACK) {
        errno = EACCES;
        return -1;
    }
    const int first = 22320, last = 22339;
    int requested = ntohs(local.sin_port);
    if (requested && (requested < first || requested > last)) {
        errno = EACCES;
        return -1;
    }
    int reuse = 1;
    if (setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &reuse, sizeof(reuse)) < 0) return -1;
    const char *path = getenv("P33_BIND_LOG");
    for (int port = requested ? requested : first; port <= (requested ? requested : last); ++port) {
        local.sin_port = htons(port);
        if (bind(fd, (const struct sockaddr *)&local, len) == 0) {
            if (!path) _exit(120);
            int log = open(path, O_WRONLY | O_APPEND | O_CREAT | O_CLOEXEC, 0600);
            if (log < 0) _exit(121);
            if (dprintf(log, "%d loopback 127.0.0.1 requested=%d bound=%d\n", getpid(), requested, port) < 0) _exit(122);
            close(log);
            return 0;
        }
        if (errno != EADDRINUSE) return -1;
    }
    errno = EADDRINUSE;
    return -1;
}

__attribute__((used)) static const struct {
    const void *replacement;
    const void *original;
} link_bind __attribute__((section("__DATA,__interpose"))) = { assigned_bind, bind };
