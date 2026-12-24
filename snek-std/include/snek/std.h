/* snek-std's C types, which the C header of every crate shares, so that two libraries in one program agree on them. A
 * crate's header includes it as "snek/std.h". It declares types alone, and needs only the headers of a freestanding C11. */

#ifndef SNEK_STD_H_
#define SNEK_STD_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** The number of the ABI of these types: their layouts, and that of a buffer owner's vtable. Each library's
 * <library>_std_abi returns the one that it was built with. */
#define SNEK_STD_ABI 1

/** Bytes. Returned to C, a buffer that C owns: free it once, through any library's <library>_buf_free, or pass it back to
 * Rust by value, with ptr and len narrowed to any range of its bytes. Passed by value, one whose owner is set is Rust's from
 * then on, taken without a copy, and one whose owner is NULL is a view that Rust reads during the call and never frees. In a
 * value passed by pointer, or an array's item, either is only read, but for a `&mut self` receiver, which Rust writes back:
 * that frees the owned buffers it held. A null ptr is None. */
typedef struct snek_buf {
	const uint8_t *ptr;
	size_t len;
	void *owner;
} snek_buf;

/** What the owner of a buffer points at first: the functions of the library that made it, which free it, make a second owner
 * of the same bytes, and view all of its bytes. Each may be called from any thread. A library of another ABI reads only
 * abi. */
typedef struct snek_vtable {
	uint32_t abi;
	void (*free)(void *owner);
	void *(*share)(void *owner);
	snek_buf (*view)(void *owner);
} snek_vtable;

/** A u128, or an i128's bits: lo holds its low 64 bits and hi its high 64. */
typedef struct snek_u128 {
	uint64_t lo;
	uint64_t hi;
} snek_u128;

/** Why a call failed a check of a handle, before it ran any of the crate's code: a borrow or move that Rust's borrow checker
 * would refuse. A function that can fail one takes a status last, through which it writes the failure, and then returns a
 * zeroed value to ignore. Passed null, it aborts with the message instead, which <library>_status_message also gives. It
 * writes nothing if it doesn't fail, so start with 0. */
typedef int32_t snek_status;
enum {
	SNEK_STATUS_MOVED = 1,
	SNEK_STATUS_EXCLUSIVE = 2,
	SNEK_STATUS_BORROWED = 3,
	SNEK_STATUS_THREAD = 4,
	SNEK_STATUS_LENT = 5,
	SNEK_STATUS_OUTLIVED = 6,
	SNEK_STATUS_NOT_SEND = 7,
};

/** A borrow that C holds between calls, `&T` or `&mut T`: a value with nothing to free, which every use checks against what
 * lent it, failing with SNEK_STATUS_OUTLIVED once that was borrowed exclusively, moved out or freed since. Only Rust reads
 * its fields, but for ptr and len of text and bytes. Copy it freely: a copy is the same borrow. */
typedef struct snek_ref {
	const void *ptr;
	size_t len;
	const void *node;
	uint64_t epoch_and_kind;
} snek_ref;

/** A borrow of a `[u8]`. Copy it freely, but never make one of raw fields. */
typedef struct snek_bytes_ref {
	snek_ref raw;
} snek_bytes_ref;

/** A borrow of a `str`, whose bytes are UTF-8: only <library>_str_as_ref, which checks them once, and a _ref function that
 * returns a `str` make one. Its bytes is the same borrow as a `[u8]`. */
typedef struct snek_str_ref {
	snek_bytes_ref bytes;
} snek_str_ref;

/** An exclusive borrow of a `[u8]`, which only a _ref function that returns a `&mut [u8]` makes. Its shared is the same borrow
 * as a `&[u8]`. */
typedef struct snek_bytes_mut {
	snek_bytes_ref shared;
} snek_bytes_mut;

/** A `&[u8]` for one call: view if is_view, which the caller keeps alive and unchanged until the call returns, or else a
 * checked borrow. Rust never frees either, even if view has an owner. */
typedef struct snek_bytes_arg {
	bool is_view;
	union {
		snek_buf view;
		snek_bytes_ref loan;
	};
} snek_bytes_arg;

/** A `&str` for one call, as snek_bytes_arg is a `&[u8]`. Rust checks that a view is UTF-8, and aborts if it isn't. */
typedef struct snek_str_arg {
	bool is_view;
	union {
		snek_buf view;
		snek_str_ref loan;
	};
} snek_str_arg;

/** What a free on another thread calls, if any, once it queued a drop for the thread that passed it: see
 * <library>_thread_wake. drop releases data once, and either function may be null. */
typedef struct snek_wake {
	void (*wake)(void *data);
	void (*drop)(void *data);
	void *data;
} snek_wake;

#ifdef __cplusplus
}
#endif

#endif /* SNEK_STD_H_ */
