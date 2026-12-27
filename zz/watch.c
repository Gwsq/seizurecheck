// Loaded before the program: notes every request that glibc's allocator refuses.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <malloc.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <sys/syscall.h>
extern void *__libc_malloc(size_t), *__libc_calloc(size_t, size_t), *__libc_realloc(void *, size_t), *__libc_memalign(size_t, size_t);
static void note(const char *what, size_t align, size_t size, int err) {
    char b[65536]; int maps = 0, lines = 0, n; long max = 0;
    int f = open("/proc/self/maps", O_RDONLY), o = open("refused-maps.txt", O_CREAT | O_WRONLY | O_APPEND, 0600);
    while (f >= 0 && (n = read(f, b, sizeof b)) > 0) { for (int i = 0; i < n; i++) lines += b[i] == '\n'; if (o >= 0 && write(o, b, n) < 0) break; }
    maps = lines; (void)max; if (f >= 0) close(f); if (o >= 0) close(o);
    void *again = __libc_malloc(size); int e2 = again ? 0 : errno; usleep(1000);
    void *later = __libc_malloc(size); int e3 = later ? 0 : errno;
    n = snprintf(b, sizeof b, "REFUSED %s align %zu size %zu errno %d (%s) mappings %d again %s %d after 1 ms %s %d thread %ld\n", what, align, size, err, strerror(err), maps, again ? "given" : "refused", e2, later ? "given" : "refused", e3, (long)syscall(SYS_gettid));
    if (write(2, b, n) < 0) return; malloc_info(0, stderr); fflush(stderr); free(again); free(later); errno = err;
}
void *malloc(size_t n) { void *p = __libc_malloc(n); if (!p) note("malloc", 0, n, errno); return p; }
void *calloc(size_t a, size_t n) { void *p = __libc_calloc(a, n); if (!p) note("calloc", 0, a * n, errno); return p; }
void *realloc(void *q, size_t n) { void *p = __libc_realloc(q, n); if (!p && n) note("realloc", 0, n, errno); return p; }
void *memalign(size_t a, size_t n) { void *p = __libc_memalign(a, n); if (!p) note("memalign", a, n, errno); return p; }
void *aligned_alloc(size_t a, size_t n) { return memalign(a, n); }
int posix_memalign(void **q, size_t a, size_t n) { void *p = memalign(a, n); if (!p) return ENOMEM; *q = p; return 0; }
// Which of the program's own settings of the allocator count: LEAVE_OUT lists parameters to ignore, e.g. "-3,-1".
#include <stdlib.h>
#include <dlfcn.h>
int mallopt(int what, int value) {
    char want[16]; const char *l = getenv("LEAVE_OUT"); snprintf(want, sizeof want, "%d,", what);
    int skip = l && strstr(l, want); fprintf(stderr, "SETTING %d %d %s\n", what, value, skip ? "left out" : "used");
    if (skip) return 1;
    int (*real)(int, int) = (int (*)(int, int))dlsym(RTLD_NEXT, "mallopt"); return real ? real(what, value) : 0;
}
