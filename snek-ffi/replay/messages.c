// Messages of moq-lite that C makes and reads, as no recorded call has them.

#include "moq_wire.h"
#include "test.h"

#define TEXT(text) view(text, sizeof(text) - 1)

// Writes a message, reads it back, and has Rust compare the two.
static void comes_back(moq_wire_Kind kind, moq_wire_Message message) {
	const moq_wire_Version version = MOQ_WIRE_VERSION_LITE07;
	snek_buf bytes;
	moq_wire_EncodeError write_error;
	CHECK(moq_wire_write(version, message, &bytes, &write_error));
	moq_wire_Read read;
	moq_wire_ReadError read_error;
	CHECK(moq_wire_read(version, kind, view((const char *)bytes.ptr, bytes.len), &read, &read_error));
	CHECK(read.consumed == bytes.len);
	CHECK(moq_wire_Message_eq(&read.message, &message));
	moq_wire_Read_free(&read);
	moq_wire_buf_free(bytes);
}
int main(void) {
	at = "messages";
	comes_back(MOQ_WIRE_KIND_GROUP, (moq_wire_Message){.tag = MOQ_WIRE_MESSAGE_GROUP, .group = {{1, UINT64_MAX, 2}}});
	comes_back(MOQ_WIRE_KIND_PROBE, (moq_wire_Message){.tag = MOQ_WIRE_MESSAGE_PROBE, .probe = {{{true, 5}, {false, 0}}}});
	comes_back(MOQ_WIRE_KIND_DATAGRAM,
		(moq_wire_Message){.tag = MOQ_WIRE_MESSAGE_DATAGRAM, .datagram = {{3, {false, 0}, 4, TEXT("payload")}}});
	comes_back(MOQ_WIRE_KIND_AUTH_ERROR,
		(moq_wire_Message){.tag = MOQ_WIRE_MESSAGE_AUTH_ERROR, .auth_error = {{6, TEXT("expired")}}});
	moq_wire_Read read;
	moq_wire_ReadError error;
	CHECK(!moq_wire_read(MOQ_WIRE_VERSION_LITE07, MOQ_WIRE_KIND_GROUP, TEXT(""), &read, &error));
	CHECK(error.tag == MOQ_WIRE_READERROR_SHORT);
}
