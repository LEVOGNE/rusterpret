#include <stdio.h>
#include <unistd.h>
__attribute__((constructor)) static void seen(void) {
    char name[256]; ssize_t n = readlink("/proc/self/exe", name, 255); if (n < 0) n = 0; name[n] = 0;
    FILE *f = fopen("/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/r41/end/witness.log", "a"); if (f) { fprintf(f, "%s\n", name); fclose(f); }
}
