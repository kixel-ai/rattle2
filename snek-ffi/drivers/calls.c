#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "courier.h"

static void ok(snek_status status) {
	assert(status == SNEK_STATUS_OK);
}

static courier_Bytes_ref view(const courier_Queue *queue) {
	courier_Queue_ref borrow;
	courier_Bytes_ref reply;
	ok(courier_Queue_as_ref(queue, &borrow));
	ok(courier_Queue_view(borrow, &reply));
	return reply;
}

static void show(courier_Bytes_ref bytes) {
	courier_hold held = {{0}};
	ok(courier_Bytes_ref_hold(bytes, &held));
	const uint8_t *ptr = courier_hold_ptr(&held);
	for (size_t i = 0; i < courier_hold_len(&held); i++) printf("%02x", ptr[i]);
	puts("");
	ok(courier_hold_release(&held));
}

static void send(courier_Queue *queue, courier_Bytes_ref bytes) {
	bool sent = false;
	ok(courier_Queue_send(queue, bytes, &sent));
	assert(sent);
}

int main(void) {
	assert(courier_contract() == COURIER_CONTRACT);
	const uint8_t request[] = {0, 255, 17};
	courier_Bytes_ref bytes = courier_Bytes_view(request, sizeof request);
	courier_Queue *q = courier_Queue_new();
	send(q, bytes);
	show(view(q));
	courier_Bytes *owned;
	courier_Bytes_ref reply;
	ok(courier_Queue_take(q, &owned));
	ok(courier_Bytes_as_ref(owned, &reply));
	show(reply);
	show(view(q));
	courier_Bytes_free(owned);

	/* Free must defer destruction until the last hold ends. */
	send(q, bytes);
	reply = view(q);
	courier_hold held = {{0}};
	ok(courier_Bytes_ref_hold(reply, &held));
	assert(courier_Queue_take(q, &owned) == SNEK_STATUS_BORROWED);
	courier_Queue_free(q);
	assert(courier_hold_len(&held) == sizeof request);
	assert(!memcmp(request, courier_hold_ptr(&held), sizeof request));
	ok(courier_hold_release(&held));
	bool equal;
	assert(courier_Bytes_eq(reply, bytes, &equal) == SNEK_STATUS_OUTLIVED);
}
