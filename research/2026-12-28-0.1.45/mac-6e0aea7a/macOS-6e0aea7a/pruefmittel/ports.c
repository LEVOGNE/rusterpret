#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>

static int assigned_bind(int fd, const struct sockaddr *address, socklen_t len) {
    if (address && address->sa_family == AF_UNIX) return bind(fd, address, len);
    if (!address || address->sa_family != AF_INET || len < sizeof(struct sockaddr_in)) {
        fprintf(stderr, "AZ5-bind denied family\n");
        errno = EACCES;
        return -1;
    }
    struct sockaddr_in local = *(const struct sockaddr_in *)address;
    if (ntohl(local.sin_addr.s_addr) != INADDR_LOOPBACK) {
        fprintf(stderr, "AZ5-bind denied non-loopback\n");
        errno = EACCES;
        return -1;
    }
    int first = atoi(getenv("AZ5_BIND_FIRST")), last = atoi(getenv("AZ5_BIND_LAST"));
    int requested = ntohs(local.sin_port);
    if (requested && (requested < first || requested > last)) {
        fprintf(stderr, "AZ5-bind denied port=%d\n", requested);
        errno = EACCES;
        return -1;
    }
    int reuse = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &reuse, sizeof(reuse));
    for (int port = requested ? requested : first; port <= (requested ? requested : last); ++port) {
        local.sin_port = htons(port);
        if (bind(fd, (struct sockaddr *)&local, len) == 0) {
            fprintf(stderr, "AZ5-bind pid=%d requested=%d port=%d\n", getpid(), requested, port);
            const char *path = getenv("AZ5_BIND_LOG");
            if (path) {
                int log = open(path, O_WRONLY | O_APPEND | O_CREAT, 0600);
                if (log >= 0) {
                    dprintf(log, "%d\t%d\t%d\n", getpid(), requested, port);
                    close(log);
                }
            }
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
