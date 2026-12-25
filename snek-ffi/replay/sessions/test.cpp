// As test.c, from C++.

#include "sessions.hpp"
#include "test.h"

int main() {
	at = "streams";
	auto lite = sessions::lite_Endpoint::new_(1 << 20, 1 << 12, 16);
	auto ietf = sessions::ietf_Endpoint::new_(1 << 20, 1 << 12, 16, false);
	CHECK(ietf.accept(false).some);
	const auto one = lite.accept(true), other = ietf.accept(true);
	static_assert(std::is_same_v<decltype(one), decltype(other)>);
	CHECK(one.some && other.some && one.value == other.value);
	const auto start = sessions::Bytes::view({(const uint8_t *)"\3", 1});
	CHECK(ietf.recv(one.value, start) == 1 && lite.recv(other.value, start) == 1);
}
