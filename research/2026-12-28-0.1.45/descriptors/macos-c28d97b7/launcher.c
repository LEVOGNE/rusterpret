#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

int main(int argc, char **argv) {
    const char *library = getenv("P33_PORT_GUARD");
    const char *binary = getenv("P33_DEBUG_BINARY");
    if (argc < 1 || !library || !binary || !getenv("P33_BIND_LOG")) return 124;
    if (setenv("DYLD_INSERT_LIBRARIES", library, 1) != 0) return 125;
    argv[0] = (char *)binary;
    execv(binary, argv);
    perror("execv");
    return 126;
}
