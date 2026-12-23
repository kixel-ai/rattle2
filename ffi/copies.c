// Preloaded, counts the copies of at least a payload's length, by who makes them: our library, or anyone else.

#define _GNU_SOURCE
#include <dlfcn.h>
#include <stddef.h>
#include <string.h>

static size_t least = (size_t)-1;
static int copies[2];

static void count(size_t length, const void *caller) {
	Dl_info info;
	if (length < least) return;
	int is_ours = dladdr(caller, &info) && info.dli_fname && strstr(info.dli_fname, "librattle2_moq") != NULL;
	copies[is_ours]++;
}

// `memmove` too may be the one that the linker finds for a copy. Bytes one at a time, as any call here could come back.
static void *copy(char *to, const char *from, size_t length) {
	if (to < from || to >= from + length) {
		for (size_t at = 0; at < length; at++) ((volatile char *)to)[at] = from[at];
	} else {
		while (length--) ((volatile char *)to)[length] = from[length];
	}
	return to;
}

void *memcpy(void *restrict to, const void *restrict from, size_t length) {
	count(length, __builtin_return_address(0));
	return copy(to, from, length);
}

void *memmove(void *to, const void *from, size_t length) {
	count(length, __builtin_return_address(0));
	return copy(to, from, length);
}

void copies_reset(size_t length) {
	least = length;
	copies[0] = copies[1] = 0;
}

int copies_of(int is_ours) {
	return copies[is_ours];
}
