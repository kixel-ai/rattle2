// A stream that a session of moq-lite gives goes into a session of moq-transport as it is: the header has one type of it.

#include "sessions.h"
#include "test.h"

int main(void) {
	at = "streams";
	sessions_lite_Endpoint *lite = sessions_lite_Endpoint_new(1 << 20, 1 << 12, 16);
	sessions_ietf_Endpoint *ietf = sessions_ietf_Endpoint_new(1 << 20, 1 << 12, 16, false);
	// Each gives its third stream the same name. The one of moq-lite has opened two by itself, and the other one.
	CHECK(VALUE(sessions_option_edge_Stream, sessions_ietf_Endpoint_accept, ietf, false).some);
	const sessions_option_edge_Stream one = VALUE(sessions_option_edge_Stream, sessions_lite_Endpoint_accept, lite, true);
	const sessions_option_edge_Stream other = VALUE(sessions_option_edge_Stream, sessions_ietf_Endpoint_accept, ietf, true);
	CHECK(status == 0 && one.some && other.some);
	CHECK(sessions_edge_Stream_eq(one.value, other.value));
	CHECK(sessions_edge_Stream_serial(one.value) == sessions_edge_Stream_serial(other.value));

	// The session of moq-transport takes the start of a message on it, and has no copy of the stream.
	const sessions_Bytes_ref start = sessions_Bytes_view((const uint8_t *)"\3", 1);
	count_allocations(0);
	const sessions_Bytes_ref asked = VALUE(sessions_Bytes_ref, sessions_ietf_Endpoint_bytes, VALUE(sessions_ietf_Endpoint_ref, sessions_ietf_Endpoint_as_ref, ietf), one.value);
	CHECK(status == 0 && allocations == 0);
	const sessions_Bytes_ref own = VALUE(sessions_Bytes_ref, sessions_ietf_Endpoint_bytes, VALUE(sessions_ietf_Endpoint_ref, sessions_ietf_Endpoint_as_ref, ietf), other.value);
	CHECK(status == 0 && AT(asked) == AT(own) && LEN(asked) == LEN(own));
	CHECK(VALUE(size_t, sessions_ietf_Endpoint_recv, ietf, one.value, start) == 1 && status == 0);
	// And the other way around.
	CHECK(VALUE(size_t, sessions_lite_Endpoint_recv, lite, other.value, start) == 1 && status == 0);
	CHECK(LEN(VALUE(sessions_Bytes_ref, sessions_lite_Endpoint_bytes, VALUE(sessions_lite_Endpoint_ref, sessions_lite_Endpoint_as_ref, lite), other.value)) == 0 && status == 0);
	sessions_ietf_Endpoint_free(ietf);
	sessions_lite_Endpoint_free(lite);
}
