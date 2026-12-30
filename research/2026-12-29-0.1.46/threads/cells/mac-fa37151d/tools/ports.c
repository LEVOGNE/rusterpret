#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <stddef.h>
#include <limits.h>
#include <string.h>
#include <unistd.h>

static int private_unix_socket(const struct sockaddr_un *address, socklen_t len) {
    size_t off = offsetof(struct sockaddr_un, sun_path);
    if (len <= off || len > sizeof(*address)) return 0;
    const char *path = address->sun_path;
    size_t path_len = strnlen(path, len - off);
    const char *library = getenv("P33_PORT_GUARD");
    const char *end = library ? strrchr(library, '/') : NULL;
    if (!end || path_len == 0 || path_len > sizeof(address->sun_path)) return 0;
    if (memchr(path, '/', path_len) || (path_len == 1 && path[0] == '.') ||
        (path_len == 2 && memcmp(path, "..", 2) == 0)) return 0;
    char cwd[PATH_MAX];
    if (!getcwd(cwd, sizeof(cwd))) return 0;
    size_t root_len = (size_t)(end - library);
    return strncmp(cwd, library, root_len) == 0 && (cwd[root_len] == '/' || cwd[root_len] == 0);
}

static int assigned_bind(int fd, const struct sockaddr *address, socklen_t len) {
    if (address && address->sa_family == AF_UNIX &&
        private_unix_socket((const struct sockaddr_un *)address, len)) {
        return bind(fd, address, len);
    }
    if (!address || address->sa_family != AF_INET || len < sizeof(struct sockaddr_in)) {
        errno = EACCES;
        return -1;
    }
    struct sockaddr_in local = *(const struct sockaddr_in *)address;
    if (ntohl(local.sin_addr.s_addr) != INADDR_LOOPBACK) {
        errno = EACCES;
        return -1;
    }
    const int first = 28260, last = 28279;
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
