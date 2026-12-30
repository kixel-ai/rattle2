// What the tests of the C functions and of the C++ classes share.

#include <inttypes.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#ifdef BOUNDARY_CONTRACT
#ifdef __cplusplus
static_assert(std::is_same_v<boundary_Refused, int32_t>);
static_assert(std::is_same_v<boundary_Signal_tag, int32_t>);
#else
_Static_assert(_Generic((boundary_Refused)0, int32_t: 1, default: 0), "Refused must be int32_t");
_Static_assert(_Generic((boundary_Signal_tag)0, int32_t: 1, default: 0), "Signal tag must be int32_t");
#endif
#endif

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

// Use a value only after checking the direct status. In race tests the caller
// examines status itself and gets a zero placeholder when the call fails.
#define VALUE(type, function, ...) \
	__extension__ ({ type result_; CHECK(function(__VA_ARGS__, &result_) == SNEK_STATUS_OK); result_; })
#define TRY_VALUE(type, function, ...) \
	__extension__ ({ type result_ = {0}; status = function(__VA_ARGS__, &result_); result_; })

#define FAILS(call, why) \
	do { \
		status = (call); \
		CHECK(status == why); \
		status = 0; \
	} while (0)

// Whether a call aborts, in a process of its own.
#define ABORTS(call) \
	do { \
		fflush(NULL); \
		pid_t child = fork(); \
		CHECK(child >= 0); \
		if (child == 0) { \
			signal(SIGABRT, SIG_DFL); \
			CHECK(freopen("/dev/null", "w", stderr)); \
			(void)(call); \
			_exit(0); \
		} \
		int how; \
		CHECK(waitpid(child, &how, 0) == child); \
		CHECK(WIFSIGNALED(how) && WTERMSIG(how) == SIGABRT); \
	} while (0)

#ifdef __cplusplus
// Whether a call throws for this reason.
#define THROWS(call, why) \
	do { \
		int thrown = 0; \
		try { \
			(void)(call); \
		} catch (const snek::error &it) { \
			thrown = it.status(); \
			CHECK(strlen(it.what()) > 0); \
		} \
		CHECK(thrown == why); \
	} while (0)
#endif

// What each library has beside the functions of its crate.
#define RUNTIME(lib, contract) \
	do { \
		CHECK(lib##_contract() == contract && strlen(lib##_status_message(SNEK_STATUS_MOVED)) > 0); \
		/* All zeros hold nothing, and nothing is there to release. */ \
		lib##_hold held = {{0}}; \
		CHECK(lib##_hold_release(&held) == SNEK_STATUS_OUTLIVED && !lib##_hold_ptr(&held) && lib##_hold_len(&held) == 0); \
	} while (0)

// A test need not use each of these.
#define HELPER __attribute__((unused)) static

// Where a borrow leads and how many items are there, without a check. The words are private, and only a test may look: at an address to
// tell that nothing was copied, or at bytes that it knows are held.
#define AT(borrow) ((const uint8_t *)(uintptr_t)(borrow)._snek_opaque[0])
#define LEN(borrow) ((size_t)(borrow)._snek_opaque[1])
// Whether a borrow leads to these bytes.
#define SAME(borrow, bytes, count) (AT(borrow) && LEN(borrow) == (count) && memcmp(AT(borrow), bytes, count) == 0)
// The same through a hold, as any other caller has to read them, and one of a list's items.
#ifdef __cplusplus
template <class Borrow>
static bool held_same(const Borrow &borrow, const void *bytes, size_t count) {
	return borrow.with_bytes([&](auto all) { return all.data() && all.size() == count && memcmp(all.data(), bytes, count) == 0; });
}
#define HELD(borrow, bytes, count) held_same(borrow, bytes, count)
template <class Borrow>
static auto held_number(const Borrow &borrow, size_t at) {
	const auto held = borrow.hold();
	return held.span()[at];
}
#else
#define HELD(lib, hold, borrow, bytes, count) \
	({ \
		lib##_hold it_ = {0}; \
		bool same_ = hold(borrow, &it_) == 0 && lib##_hold_len(&it_) == (count) && lib##_hold_ptr(&it_) \
			&& memcmp(lib##_hold_ptr(&it_), bytes, count) == 0; \
		CHECK(lib##_hold_release(&it_) == 0); \
		same_; \
	})
#define NUMBER(lib, hold, item, borrow, at_) \
	({ \
		lib##_hold it_ = {0}; \
		CHECK(hold(borrow, &it_) == 0); \
		item one_ = ((const item *)lib##_hold_ptr(&it_))[at_]; \
		CHECK(lib##_hold_release(&it_) == 0); \
		one_; \
	})
#endif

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
		uint64_t it = 0; \
		status = function(library##_Bytes_view(ptr, len), &it); \
		CHECK(status == 0); \
		return it; \
	}
