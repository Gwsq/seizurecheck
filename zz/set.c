// Changes what the program asks mallopt for: MAP= and PAD= in the environment.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
int mallopt(int what, int value) {
    int (*real)(int, int) = (int (*)(int, int))dlsym(RTLD_NEXT, "mallopt");
    if (what == -3 && getenv("MAP")) value = atoi(getenv("MAP"));
    int r = real(what, value);
    if (what == -3 && getenv("PAD")) real(-2, atoi(getenv("PAD")));
    return r;
}
