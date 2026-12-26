// AddressSanitizer calls the hook on every thread. Count only between start and stop on each one.

#include <pthread.h>
#include <stddef.h>
#include <stdlib.h>

int __sanitizer_install_malloc_and_free_hooks(void (*)(const volatile void *, size_t), void (*)(const volatile void *));

struct measurement {
	size_t counts[2], least_large;
};
static _Thread_local struct measurement current;
// First access to current can itself call malloc. Give the hook its address only once it exists.
static pthread_key_t active;

static void allocates(const volatile void *place, size_t size) {
	(void)place;
	struct measurement *m = pthread_getspecific(active);
	if (!m) return;
	m->counts[0]++;
	m->counts[1] += size >= m->least_large;
}
static void frees(const volatile void *place) { (void)place; }

static void install(void) {
	if (pthread_key_create(&active, NULL)) abort();
	if (!__sanitizer_install_malloc_and_free_hooks(allocates, frees)) abort();
}

// Allocations for `least` bytes or more are large.
void start(size_t least) {
	static pthread_once_t once = PTHREAD_ONCE_INIT;
	pthread_once(&once, install);
	current = (struct measurement){.least_large = least};
	if (pthread_setspecific(active, &current)) abort();
}
void stop(void) {
	if (pthread_setspecific(active, NULL)) abort();
}
size_t count(int is_large) { return current.counts[is_large]; }
