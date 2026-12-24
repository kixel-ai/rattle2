// What the tests of the C functions share.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// What is being tried, for a failure to say.
static const char *at = "the start";
static snek_status status;

#define CHECK(condition) \
	do { \
		if (!(condition)) { \
			fprintf(stderr, "%s: this isn't so: %s (%s:%d, status %d)\n", at, #condition, __FILE__, __LINE__, status); \
			/* What it leaks now says nothing. */ \
			_Exit(1); \
		} \
	} while (0)

// A test need not use each of these.
#define HELPER __attribute__((unused)) static

HELPER snek_buf view(const char *text, size_t len) {
	return (snek_buf){.ptr = (const uint8_t *)text, .len = len};
}
HELPER bool same(snek_buf one, snek_buf other) {
	return one.ptr && other.ptr && one.len == other.len && memcmp(one.ptr, other.ptr, one.len) == 0;
}
HELPER void both(snek_buf one, snek_buf other, void (*release)(snek_buf)) {
	CHECK(same(one, other));
	release(one);
	release(other);
}
HELPER void shows(snek_buf text, void (*release)(snek_buf)) {
	CHECK(text.ptr && text.len > 0);
	release(text);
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
