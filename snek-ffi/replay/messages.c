// Messages of moq-lite that C makes and reads, as no recorded call has them.

#include "moq_wire.h"
#include "test.h"

static const moq_wire_Version version = MOQ_WIRE_VERSION_LITE07;

static moq_wire_Bytes *payload(const char *text) {
	return moq_wire_Bytes_clone(moq_wire_Bytes_view((const uint8_t *)text, strlen(text)), &status);
}
static moq_wire_String *text(const char *text) {
	moq_wire_String_ref view;
	CHECK(moq_wire_String_view(text, strlen(text), &view));
	return moq_wire_String_clone(view, &status);
}

// Writes a message, reads it back, and has the library compare the two. It gives the one that it read.
static moq_wire_Message *comes_back(moq_wire_Kind kind, moq_wire_Message *message) {
	moq_wire_Message *same = moq_wire_Message_clone(moq_wire_Message_as_ref(message), &status);
	moq_wire_Bytes *bytes;
	moq_wire_EncodeError write_error;
	CHECK(moq_wire_write(version, message, &bytes, &write_error, &status) && status == 0);
	moq_wire_Message_free(message);
	moq_wire_Bytes_ref lent = moq_wire_Bytes_as_ref(bytes, &status);
	moq_wire_Read *read;
	moq_wire_ReadError read_error;
	CHECK(moq_wire_read(version, kind, lent, &read, &read_error, &status) && status == 0);
	size_t consumed;
	moq_wire_Read_into_fields(read, &message, &consumed, &status);
	CHECK(status == 0 && consumed == lent.len);
	CHECK(moq_wire_Message_eq(moq_wire_Message_as_ref(message), moq_wire_Message_as_ref(same), &status) && status == 0);
	moq_wire_Read_free(read);
	moq_wire_Bytes_free(bytes);
	moq_wire_Message_free(same);
	return message;
}
int main(void) {
	at = "messages";
	moq_wire_Message *it = comes_back(MOQ_WIRE_KIND_GROUP, moq_wire_Message_new_group((moq_wire_Group){1, UINT64_MAX, 2}));
	moq_wire_option_Group group = moq_wire_Message_get_group(moq_wire_Message_as_ref(it), &status);
	CHECK(status == 0 && group.some && group.value.key == UINT64_MAX);
	moq_wire_Message_free(it);
	it = comes_back(MOQ_WIRE_KIND_PROBE, moq_wire_Message_new_probe((moq_wire_Probe){{true, 5}, {false, 0}}));
	moq_wire_Message_free(it);

	moq_wire_Bytes *bytes = payload("payload");
	moq_wire_Datagram *datagram = moq_wire_Datagram_from_fields(3, (moq_wire_option_u64){.some = false}, 4, bytes, &status);
	it = comes_back(MOQ_WIRE_KIND_DATAGRAM, moq_wire_Message_new_datagram(datagram, &status));
	CHECK(status == 0);
	moq_wire_Datagram_ref lent = moq_wire_Message_get_datagram(moq_wire_Message_as_ref(it), &status);
	CHECK(SAME(moq_wire_Datagram_get_payload(lent, &status), "payload", 7));
	moq_wire_Bytes_free(bytes);
	moq_wire_Datagram_free(datagram);
	moq_wire_Message_free(it);

	moq_wire_String *reason = text("expired");
	moq_wire_AuthError *refusal = moq_wire_AuthError_from_fields(6, reason, &status);
	moq_wire_Message_free(comes_back(MOQ_WIRE_KIND_AUTH_ERROR, moq_wire_Message_new_auth_error(refusal, &status)));
	moq_wire_String_free(reason);
	moq_wire_AuthError_free(refusal);

	moq_wire_Read *read;
	moq_wire_ReadError error;
	CHECK(!moq_wire_read(version, MOQ_WIRE_KIND_GROUP, moq_wire_Bytes_view(NULL, 0), &read, &error, &status));
	CHECK(status == 0 && error.tag == MOQ_WIRE_READERROR_SHORT);
}
