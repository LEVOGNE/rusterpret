#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/socket.h>
#include <unistd.h>

static int fixed_bind(int fd, const struct sockaddr *addr, socklen_t len) {
    if (addr == NULL || (addr->sa_family != AF_INET && addr->sa_family != AF_INET6))
        return bind(fd, addr, len);
    const struct sockaddr_in *v4 = (const struct sockaddr_in *)addr;
    if (len < sizeof(*v4) || addr->sa_family != AF_INET ||
        v4->sin_addr.s_addr != htonl(INADDR_LOOPBACK) || v4->sin_port != htons(27997)) {
        errno = EACCES;
        return -1;
    }
    int result = bind(fd, addr, len);
    if (result == 0) fprintf(stderr, "F8BIND pid=%d address=127.0.0.1:27997\n", getpid());
    return result;
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement; const void *original; } interpose = {
    (const void *)fixed_bind, (const void *)bind
};
