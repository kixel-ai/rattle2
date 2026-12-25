// Package heap says what the C heap holds and gets, which has every value of the library's.
package heap

/*
#include <stdatomic.h>
#include <stdbool.h>
#include <stddef.h>
static atomic_size_t count, larges, least;
static bool counts;
// Whether this thread is the one that counts, as the hooks see every thread.
static _Thread_local bool is_mine;
// Only a build with AddressSanitizer has these, which Go doesn't have on a Mac.
#ifdef __APPLE__
static size_t used(void) { return 0; }
static void start(void) {}
#else
extern size_t __sanitizer_get_current_allocated_bytes(void) __attribute__((weak));
extern int __sanitizer_install_malloc_and_free_hooks(
	void (*)(const volatile void *, size_t), void (*)(const volatile void *)) __attribute__((weak));
static size_t used(void) {
	return __sanitizer_get_current_allocated_bytes ? __sanitizer_get_current_allocated_bytes() : 0;
}
static void allocates(const volatile void *place, size_t size) {
	(void)place;
	if (!is_mine) return;
	count++;
	if (size >= least) larges++;
}
static void frees(const volatile void *place) { (void)place; }
static void start(void) {
	if (!counts && __sanitizer_install_malloc_and_free_hooks) counts = __sanitizer_install_malloc_and_free_hooks(allocates, frees) != 0;
}
#endif
static void reset(size_t large) { start(), least = large, count = larges = 0, is_mine = true; }
static void stop(void) { is_mine = false; }
static size_t counted(void) { return count; }
static size_t counted_large(void) { return larges; }
static bool is_counting(void) { return counts; }
#cgo noescape reset
#cgo nocallback reset
*/
import "C"

import "runtime"

// Used is how many bytes are allocated, or 0 without AddressSanitizer.
func Used() int {
	return int(C.used())
}

// Count says how often `run` allocated on its own thread, and how often `large` bytes or more, if there is AddressSanitizer to see it.
func Count(large int, run func()) (all, larges int, is_counted bool) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	C.reset(C.size_t(large))
	defer C.stop()
	run()
	return int(C.counted()), int(C.counted_large()), bool(C.is_counting())
}
