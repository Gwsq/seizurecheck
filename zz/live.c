/* live.so: live bytes by call stack. Blocks from 16 KiB are followed one by one, of the smaller ones those at one
 * address in 64, which stand for 64 of their size.
 * ZZ_OUT names the output. Every ZZ_EVERY seconds (60) it gets the mean and the highest live bytes of each place,
 * and those of all places at the moment with the most live bytes. Diagnosis only, never merged. */
#define _GNU_SOURCE
#include <errno.h>
#include <malloc.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
extern void *__libc_malloc(size_t), *__libc_calloc(size_t, size_t), *__libc_realloc(void *, size_t), *__libc_memalign(size_t, size_t);
extern void __libc_free(void *); extern void *__libc_stack_end;
#define BIG 16384
#define DEPTH 10
#define SITES (1 << 18)
#define SHARDS 128
#define SLOTS 32768
typedef struct { _Atomic uint64_t key; _Atomic long live, count, top; uintptr_t ip[DEPTH]; } Site;
typedef struct { uintptr_t p; uint32_t site; uint32_t bytes; } Slot;
typedef struct { pthread_mutex_t m; Slot *s; uint32_t used; char pad[40]; } Shard;
static Site *sites; static Shard shards[SHARDS]; static _Atomic int on; static _Atomic long big, lost;
static struct { _Atomic long v; char pad[56]; } small[64];
static __thread uintptr_t lo, hi; static __thread int busy, lane = -1; static _Atomic int lanes;
static int my_lane(void) { if (lane < 0) lane = atomic_fetch_add(&lanes, 1) & 63; return lane; }
static uint32_t site_of(void) {
  /* No pthread_getattr_np here: a block that it takes itself would wait for the lock it holds. The descriptor of a
   * thread lies at the upper end of its stack, and only the frames from here up to it are read. */
  if (!hi) hi = getpid() == gettid() ? (uintptr_t)__libc_stack_end : (uintptr_t)pthread_self();
  lo = (uintptr_t)__builtin_frame_address(0);
  uintptr_t ip[DEPTH] = {0}; uintptr_t f = (uintptr_t)__builtin_frame_address(0); int n = 0; uint64_t h = 1469598103934665603u;
  while (n < DEPTH && f >= lo && f + 16 <= hi && !(f & 7)) { uintptr_t r = ((uintptr_t *)f)[1], up = ((uintptr_t *)f)[0]; if (r < 4096) break; ip[n++] = r; h = (h ^ r) * 1099511628211u; h ^= h >> 29; if (up <= f) break; f = up; }
  if (!h) h = 1;
  for (uint32_t i = 1 + h % (SITES - 1), k = 0; k < 4096; k++, i = i + 1 < SITES ? i + 1 : 1) {
    uint64_t have = atomic_load(&sites[i].key);
    if (have == h) return i;
    if (!have) { uint64_t none = 0; if (atomic_compare_exchange_strong(&sites[i].key, &none, h)) { memcpy(sites[i].ip, ip, sizeof ip); return i; } if (none == h) return i; }
  }
  /* Entry 0 is for the stacks that found no place. */
  atomic_store(&sites[0].key, 1); sites[0].ip[0] = 1; return 0;
}
static uint32_t place(uintptr_t p) { return (uint32_t)((p >> 4) * 0xD6E8FEB86659FD93u >> 40) % SLOTS; }
static Shard *shard(uintptr_t p) { return &shards[((p >> 4) * 0x9E3779B97F4A7C15u >> 50) % SHARDS]; }
#define SHARE 64
static int chosen(uintptr_t p) { return ((p >> 4) * 0xA0761D6478BD642Fu >> 58) == 0; }
static void add(void *q) {
  if (!q || !atomic_load_explicit(&on, memory_order_relaxed)) return;
  long n = malloc_usable_size(q);
  if (n < BIG) { atomic_fetch_add_explicit(&small[my_lane()].v, n, memory_order_relaxed); if (!chosen((uintptr_t)q)) return; }
  if (busy) return;
  uint32_t s = site_of(); uintptr_t p = (uintptr_t)q; Shard *h = shard(p);
  pthread_mutex_lock(&h->m);
  if (h->used > SLOTS * 3 / 4) { pthread_mutex_unlock(&h->m); atomic_fetch_add(&lost, 1); return; }
  uint32_t i = place(p); while (h->s[i].p) i = (i + 1) % SLOTS;
  h->s[i] = (Slot){p, s, (uint32_t)n}; h->used++;
  pthread_mutex_unlock(&h->m);
  int whole = n >= BIG; long b = whole ? n : n * SHARE, l = atomic_fetch_add(&sites[s].live, b) + b; atomic_fetch_add(&sites[s].count, whole ? 1 : SHARE);
  long t = atomic_load(&sites[s].top); while (l > t && !atomic_compare_exchange_weak(&sites[s].top, &t, l)); if (whole) atomic_fetch_add(&big, b);
}
static void gone(void *q) {
  if (!q || !atomic_load_explicit(&on, memory_order_relaxed)) return;
  long n = malloc_usable_size(q);
  if (n < BIG) { atomic_fetch_sub_explicit(&small[my_lane()].v, n, memory_order_relaxed); if (!chosen((uintptr_t)q)) return; }
  uintptr_t p = (uintptr_t)q; Shard *h = shard(p); pthread_mutex_lock(&h->m);
  uint32_t i = place(p); while (h->s[i].p && h->s[i].p != p) i = (i + 1) % SLOTS;
  if (!h->s[i].p) { pthread_mutex_unlock(&h->m); return; }
  Slot o = h->s[i]; h->used--;
  for (uint32_t j = i;;) { j = (j + 1) % SLOTS; if (!h->s[j].p) break; uint32_t k = place(h->s[j].p); if ((i <= j) ? (i < k && k <= j) : (i < k || k <= j)) continue; h->s[i] = h->s[j]; i = j; }
  h->s[i].p = 0; pthread_mutex_unlock(&h->m);
  int whole = o.bytes >= BIG; long b = whole ? o.bytes : (long)o.bytes * SHARE; atomic_fetch_sub(&sites[o.site].live, b); atomic_fetch_sub(&sites[o.site].count, whole ? 1 : SHARE); if (whole) atomic_fetch_sub(&big, b);
}
void *malloc(size_t n) { void *p = __libc_malloc(n); add(p); return p; }
void *calloc(size_t a, size_t b) { void *p = __libc_calloc(a, b); add(p); return p; }
void free(void *p) { gone(p); __libc_free(p); }
void *realloc(void *o, size_t n) { gone(o); void *p = __libc_realloc(o, n); add(p ? p : n ? o : 0); return p; }
void *memalign(size_t a, size_t n) { void *p = __libc_memalign(a, n); add(p); return p; }
void *aligned_alloc(size_t a, size_t n) { return memalign(a, n); }
int posix_memalign(void **q, size_t a, size_t n) { void *p = memalign(a, n); if (!p) return ENOMEM; *q = p; return 0; }
static long rss(void) { char b[128]; FILE *f = fopen("/proc/self/statm", "r"); long a = 0, r = 0; if (f) { if (fgets(b, sizeof b, f)) sscanf(b, "%ld %ld", &a, &r); fclose(f); } return r * 4096; }
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }
static void *watch(void *x) {
  (void)x; sigset_t all; sigfillset(&all); pthread_sigmask(SIG_SETMASK, &all, 0);
  const char *name = getenv("ZZ_OUT"); double every = getenv("ZZ_EVERY") ? atof(getenv("ZZ_EVERY")) : 60, t0 = now(), next = every;
  FILE *f = fopen(name, "w"); if (!f) return 0; setvbuf(f, 0, _IOFBF, 1 << 20);
  { FILE *m = fopen("/proc/self/maps", "r"); char l[512]; while (m && fgets(l, sizeof l, m)) if (strstr(l, " r-xp ") || strstr(l, " 00000000 ")) fprintf(f, "map %s", l); if (m) fclose(m); }
  long *sum = calloc(SITES, 8), *at = calloc(SITES, 8); static char told[SITES]; int used = 0; long samples = 0, most = 0, sr = 0, mr = 0, sb = 0, ss = 0, atr = 0, ats = 0; double when = 0;
  for (;;) {
    usleep(200000); long b = atomic_load(&big), s = 0, r = rss(); for (int i = 0; i < 64; i++) s += atomic_load(&small[i].v);
    double t = now() - t0; samples++; sr += r; sb += b; ss += s; if (r > mr) mr = r; int top = b + s > most; if (top) { most = b + s; when = t; atr = r; ats = s; }
    for (int i = 0; i < SITES; i++) if (sites[i].key) { long l = atomic_load(&sites[i].live); sum[i] += l; if (top) at[i] = l; }
    if (t < next) continue;
    next += every; struct mallinfo2 m = mallinfo2();
    fprintf(f, "MINUTE %.0f rss_mean %ld rss_max %ld big_mean %ld small_mean %ld | most_live %ld at %.1f with rss %ld small %ld | heap_free %ld lost %ld\n", t, sr / samples, mr, sb / samples, ss / samples, most, when, atr, ats, (long)m.fordblks, atomic_load(&lost));
    for (int i = 0; i < SITES; i++) { if (!sites[i].key) continue; long mean = sum[i] / samples, top_ = atomic_exchange(&sites[i].top, atomic_load(&sites[i].live)); if (top_ < 1 << 20) { sum[i] = at[i] = 0; continue; }
      if (!told[i]) { told[i] = 1; fprintf(f, "site %d", i); for (int k = 0; k < DEPTH && sites[i].ip[k]; k++) fprintf(f, " %lx", (long)sites[i].ip[k]); fprintf(f, "\n"); }
      fprintf(f, "s %d %ld %ld %ld %ld\n", i, mean, top_, at[i], atomic_load(&sites[i].count)); sum[i] = at[i] = 0; }
    used = 0; for (int i = 0; i < SITES; i++) used += sites[i].key != 0;
    fprintf(f, "PLACES %d of %d, without a place %ld bytes\n", used, SITES, atomic_load(&sites[0].live)); fflush(f); samples = most = sr = mr = sb = ss = 0;
  }
}
__attribute__((constructor)) static void start(void) {
  /* A wrapper such as time or env only passes the settings on. */
  if (!getenv("ZZ_OUT") || strcmp(program_invocation_short_name, getenv("ZZ_PROG") ? getenv("ZZ_PROG") : "sc")) return;
  unsetenv("LD_PRELOAD");
  int p = PROT_READ | PROT_WRITE, k = MAP_PRIVATE | MAP_ANONYMOUS; sites = mmap(0, SITES * sizeof(Site), p, k, -1, 0);
  for (int i = 0; i < SHARDS; i++) { pthread_mutex_init(&shards[i].m, 0); shards[i].s = mmap(0, SLOTS * sizeof(Slot), p, k, -1, 0); }
  atomic_store(&on, 1); pthread_t t; pthread_create(&t, 0, watch, 0); pthread_detach(t);
}
