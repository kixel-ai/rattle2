// Messages of moq-lite that C makes and reads, as no recorded call has them.

#include "moq_wire.h"
#include "test.h"

static const moq_wire_Version version = MOQ_WIRE_VERSION_LITE07;

static moq_wire_Bytes *payload(const char *text) {
	return VALUE(moq_wire_Bytes *, moq_wire_Bytes_clone, moq_wire_Bytes_view((const uint8_t *)text, strlen(text)));
}
static moq_wire_String *text(const char *text) {
	moq_wire_String_ref view;
	CHECK(moq_wire_String_view(text, strlen(text), &view));
	return VALUE(moq_wire_String *, moq_wire_String_clone, view);
}

// Writes a message, reads it back, and has the library compare the two. It gives the one that it read.
static moq_wire_Message *comes_back(moq_wire_Kind kind, moq_wire_Message *message) {
	moq_wire_Message *same = VALUE(moq_wire_Message *, moq_wire_Message_clone, VALUE(moq_wire_Message_ref, moq_wire_Message_as_ref, message));
	moq_wire_Bytes *bytes;
	moq_wire_EncodeError write_error;
	CHECK(VALUE(bool, moq_wire_write, version, message, &bytes, &write_error) && status == 0);
	moq_wire_Message_free(message);
	moq_wire_Bytes_ref lent = VALUE(moq_wire_Bytes_ref, moq_wire_Bytes_as_ref, bytes);
	moq_wire_Read *read;
	moq_wire_ReadError read_error;
	CHECK(VALUE(bool, moq_wire_read, version, kind, lent, &read, &read_error) && status == 0);
	size_t consumed;
	CHECK(moq_wire_Read_into_fields(read, &message, &consumed) == SNEK_STATUS_OK);
	CHECK(status == 0 && consumed == LEN(lent));
	CHECK(VALUE(bool, moq_wire_Message_eq, VALUE(moq_wire_Message_ref, moq_wire_Message_as_ref, message), VALUE(moq_wire_Message_ref, moq_wire_Message_as_ref, same)) && status == 0);
	moq_wire_Read_free(read);
	moq_wire_Bytes_free(bytes);
	moq_wire_Message_free(same);
	return message;
}
int main(void) {
	at = "messages";
	moq_wire_Message *it = comes_back(MOQ_WIRE_KIND_GROUP, moq_wire_Message_new_group((moq_wire_Group){1, UINT64_MAX, 2}));
	moq_wire_option_Group group = VALUE(moq_wire_option_Group, moq_wire_Message_get_group, VALUE(moq_wire_Message_ref, moq_wire_Message_as_ref, it));
	CHECK(status == 0 && group.some && group.value.key == UINT64_MAX);
	moq_wire_Message_free(it);
	it = comes_back(MOQ_WIRE_KIND_PROBE, moq_wire_Message_new_probe((moq_wire_Probe){{true, 5}, {false, 0}}));
	moq_wire_Message_free(it);

	moq_wire_Bytes *bytes = payload("payload");
	moq_wire_Datagram *datagram = VALUE(moq_wire_Datagram *, moq_wire_Datagram_from_fields, 3, (moq_wire_option_u64){.some = false}, 4, bytes);
	it = comes_back(MOQ_WIRE_KIND_DATAGRAM, VALUE(moq_wire_Message *, moq_wire_Message_new_datagram, datagram));
	CHECK(status == 0);
	moq_wire_Datagram_ref lent = VALUE(moq_wire_Datagram_ref, moq_wire_Message_get_datagram, VALUE(moq_wire_Message_ref, moq_wire_Message_as_ref, it));
	CHECK(HELD(moq_wire, moq_wire_Bytes_ref_hold, VALUE(moq_wire_Bytes_ref, moq_wire_Datagram_get_payload, lent), "payload", 7));
	moq_wire_Bytes_free(bytes);
	moq_wire_Datagram_free(datagram);
	moq_wire_Message_free(it);

	moq_wire_String *reason = text("expired");
	moq_wire_AuthError *refusal = VALUE(moq_wire_AuthError *, moq_wire_AuthError_from_fields, 6, reason);
	moq_wire_Message_free(comes_back(MOQ_WIRE_KIND_AUTH_ERROR, VALUE(moq_wire_Message *, moq_wire_Message_new_auth_error, refusal)));
	moq_wire_String_free(reason);
	moq_wire_AuthError_free(refusal);

	// Bytes can be changed where they lie, before they go into a message.
	moq_wire_Bytes *own = payload("frame");
	moq_wire_hold held = {0};
	CHECK(moq_wire_Bytes_mut_hold(VALUE(moq_wire_Bytes_mut, moq_wire_Bytes_as_mut, own), &held) == 0);
	*(uint8_t *)moq_wire_hold_ptr(&held) = 'F';
	CHECK(moq_wire_hold_release(&held) == 0);
	CHECK(HELD(moq_wire, moq_wire_Bytes_ref_hold, VALUE(moq_wire_Bytes_ref, moq_wire_Bytes_as_ref, own), "Frame", 5) && status == 0);
	moq_wire_Bytes_free(own);

	moq_wire_Read *read;
	moq_wire_ReadError error;
	CHECK(!VALUE(bool, moq_wire_read, version, MOQ_WIRE_KIND_GROUP, moq_wire_Bytes_view(NULL, 0), &read, &error));
	CHECK(status == 0 && error.tag == MOQ_WIRE_READERROR_SHORT);
}
