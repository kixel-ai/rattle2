// Counts what anyone allocates, with the hooks of AddressSanitizer's runtime. Python calls this with the GIL, on one thread.

#include <stddef.h>

int __sanitizer_install_malloc_and_free_hooks(void (*)(const volatile void *, size_t), void (*)(const volatile void *));

static size_t counts[2], least_large = (size_t)-1;

static void allocates(const volatile void *place, size_t size) {
	(void)place;
	counts[0]++;
	counts[1] += size >= least_large;
}
static void frees(const volatile void *place) { (void)place; }

// Counts from now on. Those for `least` bytes or more are large.
void start(size_t least) {
	static int is_installed;
	if (!is_installed) is_installed = __sanitizer_install_malloc_and_free_hooks(allocates, frees);
	least_large = least;
	counts[0] = counts[1] = 0;
}
size_t count(int is_large) { return counts[is_large]; }
