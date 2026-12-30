// The library of `cut`, written by hand for what no proven crate exports yet: a function that cuts a borrow from bytes that Go can
// lend it. `api.json` is its `Api`, as the collector would have it. No value of it is ever made, so nothing may call the rest.
#include "cut.h"

#include <stdlib.h>

uint64_t cut_contract(void) { return CUT_CONTRACT; }
void cut_abi_127a10a9cc8bebee(void) {}

snek_status cut_after(cut_Bytes_ref bytes, size_t count, cut_Bytes_ref *out) {
	if (!out) return SNEK_STATUS_NULL_OUT;
	if (count > cut_Bytes_ref_len(bytes)) abort();
	bytes._snek_opaque[0] += count;
	bytes._snek_opaque[1] -= count;
	*out = bytes;
	return SNEK_STATUS_OK;
}

snek_status cut_Bytes_ref_hold(cut_Bytes_ref self, cut_hold *held) {
	(void)self, (void)held;
	abort();
}

snek_status cut_Bytes_mut_hold(cut_Bytes_mut self, cut_hold *held) {
	(void)self, (void)held;
	abort();
}

const void *cut_hold_ptr(const cut_hold *held) {
	(void)held;
	abort();
}

size_t cut_hold_len(const cut_hold *held) {
	(void)held;
	abort();
}

snek_status cut_hold_release(cut_hold *held) {
	(void)held;
	abort();
}

void cut_Bytes_free(cut_Bytes *self) {
	(void)self;
	abort();
}

snek_status cut_Bytes_as_ref(const cut_Bytes *self, cut_Bytes_ref *out) {
	(void)self, (void)out;
	abort();
}

snek_status cut_Bytes_as_mut(cut_Bytes *self, cut_Bytes_mut *out) {
	(void)self, (void)out;
	abort();
}
