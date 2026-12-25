// As test.c, from C++.

#include "rattle2_moq.hpp"
#include "test.h"

using rattle2_moq::Bytes;
using rattle2_moq::wire_Message;

static const auto version = RATTLE2_MOQ_WIRE_VERSION_LITE07;

static void comes_back(rattle2_moq_wire_Kind kind, wire_Message message) {
	const wire_Message same = message.as_ref().clone();
	const Bytes bytes = rattle2_moq::wire_write(version, std::move(message)).value();
	auto [again, consumed] = rattle2_moq::wire_read(version, kind, bytes.as_ref()).value().into_fields();
	CHECK(consumed == bytes.as_ref().len && again == same);
}

static wire_Message datagram(Bytes payload) {
	return wire_Message::new_datagram(
		rattle2_moq::wire_Datagram::from_fields(3, {.some = false, .value = 0}, 4, std::move(payload)));
}

int main() {
	at = "messages";
	comes_back(RATTLE2_MOQ_WIRE_KIND_GROUP, wire_Message::new_group({1, UINT64_MAX, 2}));
	comes_back(RATTLE2_MOQ_WIRE_KIND_PROBE, wire_Message::new_probe({{true, 5}, {false, 0}}));
	comes_back(RATTLE2_MOQ_WIRE_KIND_DATAGRAM, datagram(Bytes::view({(const uint8_t *)"payload", 7}).clone()));
	comes_back(RATTLE2_MOQ_WIRE_KIND_AUTH_ERROR,
		wire_Message::new_auth_error(
			rattle2_moq::wire_AuthError::from_fields(6, rattle2_moq::String::view("expired").value().clone())));
	const auto read = rattle2_moq::wire_read(version, RATTLE2_MOQ_WIRE_KIND_GROUP, Bytes::view({}));
	CHECK(!read && read.error().tag == RATTLE2_MOQ_WIRE_READERROR_SHORT);

	// No recorded call borrows one.
	const auto splitter = rattle2_moq::mux_Splitter::new_();
	const rattle2_moq::mux_Splitter_ref lent = splitter.as_ref(), again(lent);
	CHECK(again.ptr == lent.ptr);

	at = "between crates";
	static uint8_t unit[5000] = {0, 0, 1, 0x65};
	memset(unit + 4, 7, sizeof unit - 4);
	Bytes prefixed = rattle2_moq::mux_to_length_prefixed(Bytes::view(unit)).value();
	const uint8_t *place = prefixed.as_ref().ptr;
	count_allocations(sizeof unit);
	wire_Message message = datagram(std::move(prefixed));
	CHECK(message.as_ref().get_datagram()->get_payload().ptr == place && larges == 0);

	const Bytes bytes = rattle2_moq::wire_write(version, std::move(message)).value();
	auto cache = rattle2_moq::slab_Cache::new_(1 << 16, 4, 1 << 20);
	const auto group = cache.begin(cache.open().value).value;
	CHECK(cache.push(group, Bytes::view({(const uint8_t *)"frame", 5})));
	count_allocations(sizeof unit);
	CHECK(cache.push(group, bytes.as_ref()) && larges == 0);
	CHECK(SAME(*cache.as_ref().chunk(group, 0), "frame", 5));
	const auto chunk = cache.as_ref().chunk(group, 1).value();
	CHECK(chunk.len == bytes.as_ref().len);
	count_allocations(sizeof unit);
	CHECK(rattle2_moq::wire_read(version, RATTLE2_MOQ_WIRE_KIND_DATAGRAM, chunk).has_value() && larges == 1);
}
