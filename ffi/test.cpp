// As test.c, from C++.

#include "snek_moq.hpp"
#include "test.h"

using snek_moq::Bytes;
using snek_moq::wire_Message;

static const auto version = SNEK_MOQ_WIRE_VERSION_LITE07;

static void comes_back(snek_moq_wire_Kind kind, wire_Message message) {
	const wire_Message same = message.as_ref().clone();
	const Bytes bytes = snek_moq::wire_write(version, std::move(message)).value();
	auto [again, consumed] = snek_moq::wire_read(version, kind, bytes.as_ref()).value().into_fields();
	CHECK(consumed == bytes.as_ref().size() && again == same);
}

static wire_Message datagram(Bytes payload) {
	return wire_Message::new_datagram(
		snek_moq::wire_Datagram::from_fields(3, {.some = false, .value = 0}, 4, std::move(payload)));
}

// An empty list says so without a look at its items.
template <class... T>
static void counts() {
	const auto count = [](const auto &none) { CHECK(none.as_ref().size() == 0); };
	(count(T::new_(1)), ...);
}

int main() {
	at = "messages";
	comes_back(SNEK_MOQ_WIRE_KIND_GROUP, wire_Message::new_group({1, UINT64_MAX, 2}));
	comes_back(SNEK_MOQ_WIRE_KIND_PROBE, wire_Message::new_probe({{true, 5}, {false, 0}}));
	comes_back(SNEK_MOQ_WIRE_KIND_DATAGRAM, datagram(Bytes::view({(const uint8_t *)"payload", 7}).clone()));
	comes_back(SNEK_MOQ_WIRE_KIND_AUTH_ERROR,
		wire_Message::new_auth_error(
			snek_moq::wire_AuthError::from_fields(6, snek_moq::String::view("expired").value().clone())));
	const auto read = snek_moq::wire_read(version, SNEK_MOQ_WIRE_KIND_GROUP, Bytes::view({}));
	CHECK(!read && read.error().tag == SNEK_MOQ_WIRE_READERROR_SHORT);

	// No recorded call borrows one.
	const auto splitter = snek_moq::mux_Splitter::new_();
	const snek_moq::mux_Splitter_ref lent = splitter.as_ref(), again(lent);
	CHECK(AT(again) == AT(lent));

	at = "lists";
	counts<snek_moq::Vec_String, snek_moq::Vec_Tuple_String_String, snek_moq::Vec_mux_Frame, snek_moq::Vec_mux_Range,
		snek_moq::Vec_mux_Sei, snek_moq::Vec_wire_Interest, snek_moq::Vec_wire_Property, snek_moq::Vec_wire_Range,
		snek_moq::Vec_wire_Retune, snek_moq::Vec_wire_RouteHop>();
	const uint64_t numbers[] = {1, 2, 3};
	CHECK(snek_moq::Vec_u64::view(numbers).size() == 3);
	CHECK(snek_moq::String::view("four").value().size() == 4);
	Bytes own = Bytes::view({(const uint8_t *)"frame", 5}).clone(), other = own.as_ref().clone();
	{
		snek_moq::Bytes_mut place = other.as_mut(), moved = own.as_mut();
		place = std::move(moved);
		snek_moq::Bytes_mut last = std::move(place);
		CHECK(last.size() == 5);
		last.with_bytes([](std::span<uint8_t> it) { it[0] = 'F'; });
	}
	CHECK(SAME(own.as_ref(), "Frame", 5) && SAME(other.as_ref(), "frame", 5));

	at = "between crates";
	static uint8_t unit[5000] = {0, 0, 1, 0x65};
	memset(unit + 4, 7, sizeof unit - 4);
	Bytes prefixed = snek_moq::mux_to_length_prefixed(Bytes::view(unit)).value();
	const uint8_t *place = AT(prefixed.as_ref());
	count_allocations(sizeof unit);
	wire_Message message = datagram(std::move(prefixed));
	CHECK(AT(message.as_ref().get_datagram()->get_payload()) == place && larges == 0);

	const Bytes bytes = snek_moq::wire_write(version, std::move(message)).value();
	auto cache = snek_moq::slab_Cache::new_(1 << 16, 4, 1 << 20);
	const auto group = cache.begin(cache.open().value).value;
	CHECK(cache.push(group, Bytes::view({(const uint8_t *)"frame", 5})));
	count_allocations(sizeof unit);
	CHECK(cache.push(group, bytes.as_ref()) && larges == 0);
	CHECK(SAME(*cache.as_ref().chunk(group, 0), "frame", 5));
	const auto chunk = cache.as_ref().chunk(group, 1).value();
	CHECK(chunk.size() == bytes.as_ref().size());
	count_allocations(sizeof unit);
	CHECK(snek_moq::wire_read(version, SNEK_MOQ_WIRE_KIND_DATAGRAM, chunk).has_value() && larges == 1);
}
