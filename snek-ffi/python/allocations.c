// AddressSanitizer calls the hook on every thread. Count only between start and stop on each one.

#include <pthread.h>
#include <stddef.h>
#include <stdlib.h>

int __sanitizer_install_malloc_and_free_hooks(void (*)(const volatile void *, size_t), void (*)(const volatile void *));

static _Thread_local size_t counts[2], least_large;
static _Thread_local int is_active;

static void allocates(const volatile void *place, size_t size) {
	(void)place;
	if (!is_active) return;
	counts[0]++;
	counts[1] += size >= least_large;
}
static void frees(const volatile void *place) { (void)place; }

static void install(void) {
	if (!__sanitizer_install_malloc_and_free_hooks(allocates, frees)) abort();
}

// Allocations for `least` bytes or more are large.
void start(size_t least) {
	static pthread_once_t once = PTHREAD_ONCE_INIT;
	pthread_once(&once, install);
	least_large = least;
	counts[0] = counts[1] = 0;
	is_active = 1;
}
void stop(void) { is_active = 0; }
size_t count(int is_large) { return counts[is_large]; }
