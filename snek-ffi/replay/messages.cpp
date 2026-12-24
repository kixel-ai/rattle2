// Messages of moq-lite that C++ makes and reads, as no recorded call has them.

#include "moq_wire.hpp"
#include "test.hpp"

using namespace std::literals;

// Writes a message, reads it back, and has Rust compare the two.
static moq_wire::Message comes_back(moq_wire::Kind kind, const moq_wire::Message &message) {
	const auto version = moq_wire::Version::Lite07;
	snek::bytes bytes = moq_wire::write(version, message).value();
	moq_wire::Read read = moq_wire::read(version, kind, bytes.view()).value();
	CHECK(read.consumed == bytes.size());
	CHECK(read.message == message);
	return read.message;
}
int main() {
	return run([] {
		at = "messages";
		comes_back(moq_wire::Kind::Group, moq_wire::Message_Group{{1, UINT64_MAX, 2}});
		comes_back(moq_wire::Kind::Probe, moq_wire::Message_Probe{{5, std::nullopt}});
		comes_back(moq_wire::Kind::Datagram, moq_wire::Message_Datagram{{3, std::nullopt, 4, bytes("payload", 7)}});
		comes_back(moq_wire::Kind::AuthError, moq_wire::Message_AuthError{{6, "expired"sv}});
		// Something empty isn't nothing.
		moq_wire::Setup setup{};
		setup.path = snek::text();
		auto same_setup = comes_back(moq_wire::Kind::Setup, moq_wire::Message_Setup{setup});
		CHECK(std::get<moq_wire::Message_Setup>(same_setup)._0.path == snek::text());
		auto read = moq_wire::read(moq_wire::Version::Lite07, moq_wire::Kind::Group, bytes("", 0));
		CHECK(std::holds_alternative<moq_wire::ReadError_Short>(read.error()));
	});
}
