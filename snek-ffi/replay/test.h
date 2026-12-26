// What the tests of the C functions and of the C++ classes share.

#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// What is being tried, for a failure to say.
static const char *at = "the start";
static snek_status status;

#define CHECK(...) \
	do { \
		if (!(__VA_ARGS__)) { \
			fprintf(stderr, "%s: this isn't so: %s (%s:%d, status %d)\n", at, #__VA_ARGS__, __FILE__, __LINE__, status); \
			/* What it leaks now says nothing. */ \
			_Exit(1); \
		} \
	} while (0)

// What each library has beside the functions of its crate.
#define RUNTIME(lib, contract) \
	do { \
		CHECK(lib##_contract() == contract && strlen(lib##_status_message(SNEK_STATUS_MOVED)) > 0 && !lib##_status_holder()); \
		/* Nothing ends what no value lent. */ \
		lib##_hold_room held; \
		memset(&held, 0xff, sizeof held); \
		lib##_hold(NULL, 0, false, &status, &held); \
		lib##_release(NULL, 0, false, &held); \
		CHECK(status == 0); \
	} while (0)

// A test need not use each of these.
#define HELPER __attribute__((unused)) static

// Whether a borrow leads to these bytes.
#define SAME(borrow, bytes, count) ((borrow).ptr && (borrow).len == (count) && memcmp((borrow).ptr, bytes, count) == 0)

HELPER bool same_wide(snek_u128 one, snek_u128 other) {
	return one.lo == other.lo && one.hi == other.hi;
}
// Of AddressSanitizer's runtime, whose own header not every compiler comes with.
#ifdef __cplusplus
extern "C"
#endif
int __sanitizer_install_malloc_and_free_hooks(
	void (*)(const volatile void *, size_t), void (*)(const volatile void *));
// Between these, what this thread allocates may leak.
#ifdef __cplusplus
extern "C" {
#endif
void __lsan_disable(void);
void __lsan_enable(void);
#ifdef __cplusplus
}
#endif
// How many times anyone allocated, and how many of those were for `least` bytes or more.
static size_t allocations, larges, least_large;
HELPER void allocates(const volatile void *place, size_t size) {
	(void)place;
	allocations++;
	larges += size >= least_large;
}
HELPER void frees(const volatile void *place) { (void)place; }
// Counts from now on, on one thread only.
HELPER void count_allocations(size_t least) {
	static bool is_counting;
	least_large = least;
	allocations = larges = 0;
	if (!is_counting) CHECK(__sanitizer_install_malloc_and_free_hooks(allocates, frees));
	is_counting = true;
}
HELPER float float_of(uint32_t bits) {
	float it;
	memcpy(&it, &bits, sizeof it);
	return it;
}
HELPER double double_of(uint64_t bits) {
	double it;
	memcpy(&it, &bits, sizeof it);
	return it;
}
HELPER uint32_t bits_of_float(float it) {
	uint32_t bits;
	memcpy(&bits, &it, sizeof bits);
	return bits;
}
HELPER uint64_t bits_of_double(double it) {
	uint64_t bits;
	memcpy(&bits, &it, sizeof bits);
	return bits;
}

// The cases of a function, each a line with its name, the input and what the interpreter answered.
HELPER void cases(const char *folder, const char *name, uint64_t (*answer)(const uint8_t *, size_t)) {
	char path[4096], *line = NULL;
	size_t size = 0, count = 0, own = strlen(name);
	at = name;
	snprintf(path, sizeof path, "%s/cases.txt", folder);
	FILE *file = fopen(path, "r");
	CHECK(file);
	while (getline(&line, &size, file) > 0) {
		if (strncmp(line, name, own) != 0 || line[own] != ' ') continue;
		const char *hex = line + own + 1;
		size_t len = strcspn(hex, " ") / 2;
		uint8_t *bytes = (uint8_t *)malloc(len + 1);
		CHECK(bytes);
		for (size_t i = 0; i < len; i++) CHECK(sscanf(hex + 2 * i, "%2hhx", &bytes[i]) == 1);
		CHECK(hex[2 * len] == ' ' && answer(bytes, len) == strtoull(hex + 2 * len, NULL, 10));
		free(bytes);
		count++;
	}
	CHECK(count > 0);
	free(line), fclose(file);
}
// `function` of a library, as `cases` calls it.
#define ANSWERS(function, library) \
	static uint64_t function##_of(const uint8_t *ptr, size_t len) { \
		uint64_t it = function(library##_Bytes_view(ptr, len), &status); \
		CHECK(status == 0); \
		return it; \
	}
