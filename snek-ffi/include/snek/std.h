/* The C types that the C header of every crate shares, so that a program can have
 * two libraries. A crate's header includes it as "snek/std.h". It declares types and one macro, and needs only the headers of a
 * freestanding C11. Nothing else is shared: a handle or a borrow of one library is no other's. */

#ifndef SNEK_STD_H_
#define SNEK_STD_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** The alignment of a type, in C11 and in C++11. */
#ifdef __cplusplus
#define SNEK_ALIGNOF(T) alignof(T)
#else
#define SNEK_ALIGNOF(T) _Alignof(T)
#endif

#ifdef __cplusplus
#define SNEK_ALIGNAS(T) alignas(T)
#else
#define SNEK_ALIGNAS(T) _Alignas(T)
#endif

/** A non-null, maximally aligned address for an empty caller-owned view. It is never dereferenced. */
static inline const void *snek_empty_ptr(void) {
	SNEK_ALIGNAS(max_align_t) static const unsigned char empty = 0;
	return &empty;
}

/** A u128, or an i128's bits: lo holds its low 64 bits and hi its high 64. */
typedef struct snek_u128 {
	uint64_t lo;
	uint64_t hi;
} snek_u128;

/** Checked calls return SNEK_STATUS_OK on success. Supply a distinct, writable pointer for each output.
 * On failure, read no output. The library's status_message describes the error. */
typedef int32_t snek_status;
enum {
	SNEK_STATUS_OK = 0,
	SNEK_STATUS_MOVED = 1,
	SNEK_STATUS_EXCLUSIVE = 2,
	SNEK_STATUS_BORROWED = 3,
	SNEK_STATUS_OUTLIVED = 6,
	SNEK_STATUS_CALLBACK = 8, /* A C++ callback threw after the call began. */
	SNEK_STATUS_NULL_OUT = 9, /* The pointer for an output, or for a hold, was null. */
};

#ifdef __cplusplus
}
#endif

#endif /* SNEK_STD_H_ */
