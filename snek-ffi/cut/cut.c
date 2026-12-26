// The library of `cut`, written by hand for what no proven crate exports yet: a function that cuts a borrow from bytes that Go can
// lend it. `api.json` is its `Api`, as the collector would have it. No value of it is ever made, so nothing may call the rest.
#include "cut.h"

#include <stdlib.h>

uint64_t cut_contract(void) { return CUT_CONTRACT; }

cut_Bytes_ref cut_after(cut_Bytes_ref bytes, size_t count, snek_status *status) {
	if (count > bytes.len) abort();
	*status = 0;
	bytes.ptr += count;
	bytes.len -= count;
	return bytes;
}

void cut_hold(const void *node, uint64_t epoch, bool is_mut, snek_status *status, cut_hold_room *held) {
	(void)node, (void)epoch, (void)is_mut, (void)status, (void)held;
	abort();
}

void cut_release(const void *node, uint64_t epoch, bool is_mut, cut_hold_room *held) {
	(void)node, (void)epoch, (void)is_mut, (void)held;
	abort();
}

void cut_Bytes_free(cut_Bytes *self) {
	(void)self;
	abort();
}

cut_Bytes_ref cut_Bytes_as_ref(const cut_Bytes *self, snek_status *status) {
	(void)self, (void)status;
	abort();
}

cut_Bytes_mut cut_Bytes_as_mut(cut_Bytes *self, snek_status *status) {
	(void)self, (void)status;
	abort();
}
