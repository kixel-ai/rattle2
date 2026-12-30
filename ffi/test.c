// Writes each kind of message through the C header, reads it back, and passes a frame through the cache. Then a value of one crate
// goes into a function of another, where it is.

#include "snek_moq.h"
#include "test.h"

static const snek_moq_wire_Version version = SNEK_MOQ_WIRE_VERSION_LITE07;

static snek_moq_Bytes_ref view(const char *text) {
	return snek_moq_Bytes_view((const uint8_t *)text, strlen(text));
}

static void comes_back(snek_moq_wire_Kind kind, snek_moq_wire_Message *message) {
	snek_moq_wire_Message *same = VALUE(snek_moq_wire_Message *, snek_moq_wire_Message_clone, VALUE(snek_moq_wire_Message_ref, snek_moq_wire_Message_as_ref, message));
	snek_moq_Bytes *bytes;
	snek_moq_wire_EncodeError write_error;
	CHECK(VALUE(bool, snek_moq_wire_write, version, message, &bytes, &write_error) && status == 0);
	snek_moq_wire_Message_free(message);
	snek_moq_Bytes_ref lent = VALUE(snek_moq_Bytes_ref, snek_moq_Bytes_as_ref, bytes);
	snek_moq_wire_Read *read;
	snek_moq_wire_ReadError read_error;
	CHECK(VALUE(bool, snek_moq_wire_read, version, kind, lent, &read, &read_error) && status == 0);
	size_t consumed;
	CHECK(snek_moq_wire_Read_into_fields(read, &message, &consumed) == SNEK_STATUS_OK);
	CHECK(status == 0 && consumed == LEN(lent));
	CHECK(VALUE(bool, snek_moq_wire_Message_eq, VALUE(snek_moq_wire_Message_ref, snek_moq_wire_Message_as_ref, message), VALUE(snek_moq_wire_Message_ref, snek_moq_wire_Message_as_ref, same)));
	CHECK(status == 0);
	snek_moq_wire_Message_free(same);
	snek_moq_wire_Read_free(read);
	snek_moq_wire_Message_free(message);
	snek_moq_Bytes_free(bytes);
}

// A datagram of these bytes, which move into it.
static snek_moq_wire_Message *datagram(snek_moq_Bytes *payload) {
	snek_moq_wire_Datagram *it =
		VALUE(snek_moq_wire_Datagram *, snek_moq_wire_Datagram_from_fields, 3, (snek_moq_option_u64){.some = false}, 4, payload);
	snek_moq_wire_Message *message = VALUE(snek_moq_wire_Message *, snek_moq_wire_Message_new_datagram, it);
	CHECK(status == 0);
	snek_moq_wire_Datagram_free(it);
	snek_moq_Bytes_free(payload);
	return message;
}

static void messages(void) {
	at = "messages";
	comes_back(SNEK_MOQ_WIRE_KIND_GROUP, snek_moq_wire_Message_new_group((snek_moq_wire_Group){1, UINT64_MAX, 2}));
	comes_back(SNEK_MOQ_WIRE_KIND_PROBE,
		snek_moq_wire_Message_new_probe((snek_moq_wire_Probe){{true, 5}, {.some = false}}));
	comes_back(SNEK_MOQ_WIRE_KIND_DATAGRAM, datagram(VALUE(snek_moq_Bytes *, snek_moq_Bytes_clone, view("payload"))));

	snek_moq_String_ref text;
	CHECK(snek_moq_String_view("expired", 7, &text));
	snek_moq_String *reason = VALUE(snek_moq_String *, snek_moq_String_clone, text);
	snek_moq_wire_AuthError *refusal = VALUE(snek_moq_wire_AuthError *, snek_moq_wire_AuthError_from_fields, 6, reason);
	comes_back(SNEK_MOQ_WIRE_KIND_AUTH_ERROR, VALUE(snek_moq_wire_Message *, snek_moq_wire_Message_new_auth_error, refusal));
	snek_moq_String_free(reason);
	snek_moq_wire_AuthError_free(refusal);

	snek_moq_wire_Read *read;
	snek_moq_wire_ReadError error;
	CHECK(!VALUE(bool, snek_moq_wire_read, version, SNEK_MOQ_WIRE_KIND_GROUP, view(""), &read, &error));
	CHECK(status == 0 && error.tag == SNEK_MOQ_WIRE_READERROR_SHORT);
}

// The payload is large, so that one more copy of it shows.
#define LARGE 5000
static void between_crates(void) {
	at = "between crates";
	// `mux` takes an Annex B unit and gives a new value, of a length and the unit.
	static uint8_t unit[LARGE] = {0, 0, 1, 0x65};
	memset(unit + 4, 7, sizeof unit - 4);
	snek_moq_Bytes *prefixed;
	snek_moq_mux_NalError nal_error;
	CHECK(VALUE(bool, snek_moq_mux_to_length_prefixed, snek_moq_Bytes_view(unit, sizeof unit), &prefixed, &nal_error));
	const snek_moq_Bytes_ref made = VALUE(snek_moq_Bytes_ref, snek_moq_Bytes_as_ref, prefixed);
	CHECK(status == 0 && LEN(made) == sizeof unit + 1);

	// It moves into a message of `wire`, and stays where it is.
	count_allocations(LARGE);
	snek_moq_wire_Message *message = datagram(prefixed);
	const snek_moq_wire_Datagram_ref inside =
		VALUE(snek_moq_wire_Datagram_ref, snek_moq_wire_Message_get_datagram, VALUE(snek_moq_wire_Message_ref, snek_moq_wire_Message_as_ref, message));
	const snek_moq_Bytes_ref payload = VALUE(snek_moq_Bytes_ref, snek_moq_wire_Datagram_get_payload, inside);
	CHECK(status == 0 && AT(payload) == AT(made) && LEN(payload) == LEN(made) && larges == 0);

	// The holder of a `&mut` writes in place, and its lender waits for that.
	snek_moq_Bytes *own = VALUE(snek_moq_Bytes *, snek_moq_Bytes_clone, view("frame"));
	snek_moq_hold held = {0};
	CHECK(snek_moq_Bytes_mut_hold(VALUE(snek_moq_Bytes_mut, snek_moq_Bytes_as_mut, own), &held) == 0 && snek_moq_hold_len(&held) == 5);
	memcpy((uint8_t *)snek_moq_hold_ptr(&held), "F", 1);
	snek_moq_Bytes_ref early;
	CHECK(snek_moq_Bytes_as_ref(own, &early) == SNEK_STATUS_EXCLUSIVE);
	CHECK(snek_moq_hold_release(&held) == 0);
	CHECK(HELD(snek_moq, snek_moq_Bytes_ref_hold, VALUE(snek_moq_Bytes_ref, snek_moq_Bytes_as_ref, own), "Frame", 5));
	snek_moq_Bytes_free(own);

	// No function takes this one, which is lent all the same until its value moves or changes.
	snek_moq_mux_Splitter *splitter = snek_moq_mux_Splitter_new();
	CHECK(snek_moq_mux_Splitter_ref_is_some(VALUE(snek_moq_mux_Splitter_ref, snek_moq_mux_Splitter_as_ref, splitter)));
	snek_moq_mux_Splitter_free(splitter);

	// What `wire` writes, `slab` takes as it is, and only copies into its slab. That is all of the bytes, so nothing more was
	// allocated for them.
	snek_moq_Bytes *bytes;
	snek_moq_wire_EncodeError write_error;
	CHECK(VALUE(bool, snek_moq_wire_write, version, message, &bytes, &write_error) && status == 0);
	snek_moq_wire_Message_free(message);
	snek_moq_slab_Cache *cache = snek_moq_slab_Cache_new(1 << 16, 4, 1 << 20);
	const snek_moq_option_slab_TrackId track = VALUE(snek_moq_option_slab_TrackId, snek_moq_slab_Cache_open, cache);
	CHECK(track.some && status == 0);
	const snek_moq_option_slab_GroupId group = VALUE(snek_moq_option_slab_GroupId, snek_moq_slab_Cache_begin, cache, track.value);
	CHECK(group.some && status == 0);
	CHECK(VALUE(bool, snek_moq_slab_Cache_push, cache, group.value, view("frame")) && status == 0);
	count_allocations(LARGE);
	CHECK(VALUE(bool, snek_moq_slab_Cache_push, cache, group.value, VALUE(snek_moq_Bytes_ref, snek_moq_Bytes_as_ref, bytes)) && status == 0);
	CHECK(larges == 0);

	const snek_moq_slab_Cache_ref lent = VALUE(snek_moq_slab_Cache_ref, snek_moq_slab_Cache_as_ref, cache);
	CHECK(HELD(snek_moq, snek_moq_Bytes_ref_hold, VALUE(snek_moq_Bytes_ref, snek_moq_slab_Cache_chunk, lent, group.value, 0), "frame", 5));
	// A chunk that isn't there leaves nothing of what C had in its room.
	snek_moq_Bytes_ref absent;
	memset(&absent, 0xff, sizeof absent);
	CHECK(snek_moq_slab_Cache_chunk(lent, group.value, 99, &absent) == SNEK_STATUS_OK);
	CHECK(!snek_moq_Bytes_ref_is_some(absent) && memcmp(&absent, &(snek_moq_Bytes_ref){0}, sizeof absent) == 0);
	// `wire` reads the message where the cache has it. Only the payload is copied, into the message.
	const snek_moq_option_slab_Frame frame = VALUE(snek_moq_option_slab_Frame, snek_moq_slab_Cache_frame, lent, group.value, 1);
	CHECK(frame.some && snek_moq_slab_Frame_end(frame.value) == snek_moq_slab_Frame_first(frame.value) + 1);
	const snek_moq_Bytes_ref chunk =
		VALUE(snek_moq_Bytes_ref, snek_moq_slab_Cache_chunk, lent, group.value, snek_moq_slab_Frame_first(frame.value));
	count_allocations(LARGE);
	snek_moq_wire_Read *read;
	snek_moq_wire_ReadError read_error;
	CHECK(VALUE(bool, snek_moq_wire_read, version, SNEK_MOQ_WIRE_KIND_DATAGRAM, chunk, &read, &read_error) && status == 0);
	CHECK(larges == 1);
	snek_moq_wire_Read_free(read);
	snek_moq_slab_Cache_free(cache);
	snek_moq_Bytes_free(bytes);
}

int main(void) {
	messages();
	between_crates();
}
