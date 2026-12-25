/* snek-std's C types, which the C header of every crate shares, so that a program can have
 * two libraries. A crate's header includes it as "snek/std.h". It declares types alone, and needs only the headers of a
 * freestanding C11. Nothing else is shared: a handle or a borrow of one library is no other's. */

#ifndef SNEK_STD_H_
#define SNEK_STD_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** A u128, or an i128's bits: lo holds its low 64 bits and hi its high 64. */
typedef struct snek_u128 {
	uint64_t lo;
	uint64_t hi;
} snek_u128;

/** Why a call failed a check of a handle or a borrow, before it ran any of the crate's code: a borrow or move that Rust's
 * borrow checker would refuse. A function that can fail one takes a status last, through which it writes the failure, and then
 * returns a zeroed value to ignore. Passed null, it aborts with the message instead, which <library>_status_message also gives.
 * It writes nothing if it doesn't fail, so start with 0. No status is 4, 5 or 7. */
typedef int32_t snek_status;
enum {
	SNEK_STATUS_MOVED = 1,
	SNEK_STATUS_EXCLUSIVE = 2,
	SNEK_STATUS_BORROWED = 3,
	SNEK_STATUS_OUTLIVED = 6,
};

#ifdef __cplusplus
}
#endif

#endif /* SNEK_STD_H_ */
