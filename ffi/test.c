// Writes each kind of message through the C header, reads it back, and passes a frame through the cache. Then a value of one crate
// goes into a function of another, where it is.

#include "rattle2_moq.h"
#include "test.h"

static const rattle2_moq_wire_Version version = RATTLE2_MOQ_WIRE_VERSION_LITE07;

static rattle2_moq_Bytes_ref view(const char *text) {
	return rattle2_moq_Bytes_view((const uint8_t *)text, strlen(text));
}

static void comes_back(rattle2_moq_wire_Kind kind, rattle2_moq_wire_Message *message) {
	rattle2_moq_wire_Message *same = rattle2_moq_wire_Message_clone(rattle2_moq_wire_Message_as_ref(message), &status);
	rattle2_moq_Bytes *bytes;
	rattle2_moq_wire_EncodeError write_error;
	CHECK(rattle2_moq_wire_write(version, message, &bytes, &write_error, &status) && status == 0);
	rattle2_moq_wire_Message_free(message);
	rattle2_moq_Bytes_ref lent = rattle2_moq_Bytes_as_ref(bytes, &status);
	rattle2_moq_wire_Read *read;
	rattle2_moq_wire_ReadError read_error;
	CHECK(rattle2_moq_wire_read(version, kind, lent, &read, &read_error, &status) && status == 0);
	size_t consumed;
	rattle2_moq_wire_Read_into_fields(read, &message, &consumed, &status);
	CHECK(status == 0 && consumed == lent.len);
	CHECK(rattle2_moq_wire_Message_eq(rattle2_moq_wire_Message_as_ref(message), rattle2_moq_wire_Message_as_ref(same), &status));
	CHECK(status == 0);
	rattle2_moq_wire_Message_free(same);
	rattle2_moq_wire_Read_free(read);
	rattle2_moq_wire_Message_free(message);
	rattle2_moq_Bytes_free(bytes);
}

// A datagram of these bytes, which move into it.
static rattle2_moq_wire_Message *datagram(rattle2_moq_Bytes *payload) {
	rattle2_moq_wire_Datagram *it =
		rattle2_moq_wire_Datagram_from_fields(3, (rattle2_moq_option_u64){.some = false}, 4, payload, &status);
	rattle2_moq_wire_Message *message = rattle2_moq_wire_Message_new_datagram(it, &status);
	CHECK(status == 0);
	rattle2_moq_wire_Datagram_free(it);
	rattle2_moq_Bytes_free(payload);
	return message;
}

static void messages(void) {
	at = "messages";
	comes_back(RATTLE2_MOQ_WIRE_KIND_GROUP, rattle2_moq_wire_Message_new_group((rattle2_moq_wire_Group){1, UINT64_MAX, 2}));
	comes_back(RATTLE2_MOQ_WIRE_KIND_PROBE,
		rattle2_moq_wire_Message_new_probe((rattle2_moq_wire_Probe){{true, 5}, {.some = false}}));
	comes_back(RATTLE2_MOQ_WIRE_KIND_DATAGRAM, datagram(rattle2_moq_Bytes_clone(view("payload"), &status)));

	rattle2_moq_String_ref text;
	CHECK(rattle2_moq_String_view("expired", 7, &text));
	rattle2_moq_String *reason = rattle2_moq_String_clone(text, &status);
	rattle2_moq_wire_AuthError *refusal = rattle2_moq_wire_AuthError_from_fields(6, reason, &status);
	comes_back(RATTLE2_MOQ_WIRE_KIND_AUTH_ERROR, rattle2_moq_wire_Message_new_auth_error(refusal, &status));
	rattle2_moq_String_free(reason);
	rattle2_moq_wire_AuthError_free(refusal);

	rattle2_moq_wire_Read *read;
	rattle2_moq_wire_ReadError error;
	CHECK(!rattle2_moq_wire_read(version, RATTLE2_MOQ_WIRE_KIND_GROUP, view(""), &read, &error, &status));
	CHECK(status == 0 && error.tag == RATTLE2_MOQ_WIRE_READERROR_SHORT);
}

// The payload is large, so that one more copy of it shows.
#define LARGE 5000
static void between_crates(void) {
	at = "between crates";
	// `mux` takes an Annex B unit and gives a new value, of a length and the unit.
	static uint8_t unit[LARGE] = {0, 0, 1, 0x65};
	memset(unit + 4, 7, sizeof unit - 4);
	rattle2_moq_Bytes *prefixed;
	rattle2_moq_mux_NalError nal_error;
	CHECK(rattle2_moq_mux_to_length_prefixed(rattle2_moq_Bytes_view(unit, sizeof unit), &prefixed, &nal_error, &status));
	const rattle2_moq_Bytes_ref made = rattle2_moq_Bytes_as_ref(prefixed, &status);
	CHECK(status == 0 && made.len == sizeof unit + 1);

	// It moves into a message of `wire`, and stays where it is.
	count_allocations(LARGE);
	rattle2_moq_wire_Message *message = datagram(prefixed);
	const rattle2_moq_wire_Datagram_ref inside =
		rattle2_moq_wire_Message_get_datagram(rattle2_moq_wire_Message_as_ref(message), &status);
	const rattle2_moq_Bytes_ref payload = rattle2_moq_wire_Datagram_get_payload(inside, &status);
	CHECK(status == 0 && payload.ptr == made.ptr && payload.len == made.len && larges == 0);

	// What `wire` writes, `slab` takes as it is, and only copies into its slab. That is all of the bytes, so nothing more was
	// allocated for them.
	rattle2_moq_Bytes *bytes;
	rattle2_moq_wire_EncodeError write_error;
	CHECK(rattle2_moq_wire_write(version, message, &bytes, &write_error, &status) && status == 0);
	rattle2_moq_wire_Message_free(message);
	rattle2_moq_slab_Cache *cache = rattle2_moq_slab_Cache_new(1 << 16, 4, 1 << 20);
	const rattle2_moq_option_slab_TrackId track = rattle2_moq_slab_Cache_open(cache, &status);
	CHECK(track.some && status == 0);
	const rattle2_moq_option_slab_GroupId group = rattle2_moq_slab_Cache_begin(cache, track.value, &status);
	CHECK(group.some && status == 0);
	CHECK(rattle2_moq_slab_Cache_push(cache, group.value, view("frame"), &status) && status == 0);
	count_allocations(LARGE);
	CHECK(rattle2_moq_slab_Cache_push(cache, group.value, rattle2_moq_Bytes_as_ref(bytes, &status), &status) && status == 0);
	CHECK(larges == 0);

	const rattle2_moq_slab_Cache_ref lent = rattle2_moq_slab_Cache_as_ref(cache);
	CHECK(SAME(rattle2_moq_slab_Cache_chunk(lent, group.value, 0, &status), "frame", 5) && status == 0);
	// `wire` reads the message where the cache has it. Only the payload is copied, into the message.
	const rattle2_moq_option_slab_Frame frame = rattle2_moq_slab_Cache_frame(lent, group.value, 1, &status);
	CHECK(frame.some && rattle2_moq_slab_Frame_end(frame.value) == rattle2_moq_slab_Frame_first(frame.value) + 1);
	const rattle2_moq_Bytes_ref chunk =
		rattle2_moq_slab_Cache_chunk(lent, group.value, rattle2_moq_slab_Frame_first(frame.value), &status);
	count_allocations(LARGE);
	rattle2_moq_wire_Read *read;
	rattle2_moq_wire_ReadError read_error;
	CHECK(rattle2_moq_wire_read(version, RATTLE2_MOQ_WIRE_KIND_DATAGRAM, chunk, &read, &read_error, &status) && status == 0);
	CHECK(larges == 1);
	rattle2_moq_wire_Read_free(read);
	rattle2_moq_slab_Cache_free(cache);
	rattle2_moq_Bytes_free(bytes);
}

int main(void) {
	messages();
	between_crates();
}
