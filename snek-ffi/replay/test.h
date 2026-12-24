// What the tests of the C functions share.

#include <inttypes.h>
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

// The first cases of a file, which the interpreter answered in another. The crates' own tests try all of them.
#define CASES 64
HELPER void cases(const char *folder, const char *name, uint64_t (*answer)(snek_buf)) {
	char path[4096], *line[2] = {NULL, NULL};
	size_t size[2] = {0, 0}, count = 0;
	FILE *files[2];
	at = name;
	snprintf(path, sizeof path, "%s/cases.txt", folder);
	CHECK((files[0] = fopen(path, "r")));
	snprintf(path, sizeof path, "%s/%s.txt", folder, name);
	CHECK((files[1] = fopen(path, "r")));
	for (; count < CASES && getline(&line[0], &size[0], files[0]) > 0; count++) {
		CHECK(getline(&line[1], &size[1], files[1]) > 0);
		size_t len = strcspn(line[0], "\n") / 2;
		uint8_t *bytes = malloc(len + 1);
		CHECK(bytes);
		for (size_t i = 0; i < len; i++) CHECK(sscanf(line[0] + 2 * i, "%2hhx", &bytes[i]) == 1);
		CHECK(answer((snek_buf){.ptr = bytes, .len = len}) == strtoull(line[1], NULL, 10));
		free(bytes);
	}
	CHECK(count > 0);
	for (int i = 0; i < 2; i++) free(line[i]), fclose(files[i]);
}
// The same function with a checked borrow, which this makes a plain one of.
HELPER uint64_t (*borrowing)(snek_bytes_arg, snek_status *);
HELPER uint64_t with_view(snek_buf bytes) {
	uint64_t it = borrowing((snek_bytes_arg){.is_view = true, .view = bytes}, &status);
	CHECK(status == 0);
	return it;
}
HELPER void cases_ref(const char *folder, const char *name, uint64_t (*answer)(snek_bytes_arg, snek_status *)) {
	borrowing = answer;
	cases(folder, name, with_view);
}

// What each library has for text and buffers of its own.
#define LIBRARY(name) \
	do { \
		CHECK(strlen(name##_status_message(SNEK_STATUS_MOVED)) > 0 && !name##_status_holder()); \
		snek_buf one = name##_buf_copy(view("text", 4)), other = name##_buf_clone(one); \
		both(name##_ref_bytes(name##_str_as_ref(one).bytes, &status), name##_ref_bytes(name##_buf_as_ref(other), &status), name##_buf_free); \
		CHECK(status == 0); \
		name##_buf_free(one); \
		name##_buf_free(other); \
	} while (0)
