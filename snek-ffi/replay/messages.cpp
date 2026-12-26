// Messages of moq-lite that C++ makes and reads, as no recorded call has them.

#include "moq_wire.hpp"
#include "test.h"

using moq_wire::Message;

// Writes a message, reads it back, and has the library compare the two. It gives the one that it read.
static Message comes_back(moq_wire_Kind kind, Message message) {
	const auto version = MOQ_WIRE_VERSION_LITE07;
	const Message same = message.as_ref().clone();
	const moq_wire::Bytes bytes = moq_wire::write(version, std::move(message)).value();
	moq_wire::Read read = moq_wire::read(version, kind, bytes.as_ref()).value();
	auto [again, consumed] = std::move(read).into_fields();
	CHECK(consumed == bytes.as_ref().len && again == same);
	return std::move(again);
}
int main() {
	at = "messages";
	const Message group = comes_back(MOQ_WIRE_KIND_GROUP, moq_wire::Message::new_group({1, UINT64_MAX, 2}));
	CHECK(group.as_ref().get_group().value.key == UINT64_MAX);

	moq_wire::Bytes payload = moq_wire::Bytes::view({(const uint8_t *)"payload", 7}).clone();
	auto datagram = moq_wire::Datagram::from_fields(3, {.some = false, .value = 0}, 4, std::move(payload));
	const Message it = comes_back(MOQ_WIRE_KIND_DATAGRAM, Message::new_datagram(std::move(datagram)));
	CHECK(SAME(it.as_ref().get_datagram()->get_payload(), "payload", 7));

	auto refusal = moq_wire::AuthError::from_fields(6, moq_wire::String::view("expired").value().clone());
	(void)comes_back(MOQ_WIRE_KIND_AUTH_ERROR, Message::new_auth_error(std::move(refusal)));

	const auto read = moq_wire::read(MOQ_WIRE_VERSION_LITE07, MOQ_WIRE_KIND_GROUP, moq_wire::Bytes::view({}));
	CHECK(!read && read.error().tag == MOQ_WIRE_READERROR_SHORT);
}
