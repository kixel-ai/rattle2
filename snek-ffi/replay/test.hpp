// What the tests of the C++ headers share.

#pragma once

#include <array>
#include <bit>
#include <cinttypes>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <fstream>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

// What is being tried, for a failure to say.
static const char *at = "the start";

#define CHECK(...) \
	do { \
		if (!(__VA_ARGS__)) { \
			std::fprintf(stderr, "%s: this isn't so: %s (%s:%d)\n", at, #__VA_ARGS__, __FILE__, __LINE__); \
			/* What it leaks now says nothing. */ \
			std::_Exit(1); \
		} \
	} while (0)

/** Has a test end with a message if something throws. */
int run(auto test) {
	try {
		test();
		return 0;
	} catch (const std::exception &it) {
		std::fprintf(stderr, "%s: %s\n", at, it.what());
		std::_Exit(1);
	}
}

inline std::string_view text(const char *it, std::size_t len) {
	return {it, len};
}
inline std::span<const std::uint8_t> bytes(const char *it, std::size_t len) {
	return {reinterpret_cast<const std::uint8_t *>(it), len};
}
inline bool same(std::string_view one, std::string_view other) {
	return one == other;
}
inline bool same(std::span<const std::uint8_t> one, std::span<const std::uint8_t> other) {
	return one.size() == other.size() && std::equal(one.begin(), one.end(), other.begin());
}

/** What an answer leads to, if it is a borrow. */
auto copied(auto it) {
	if constexpr (requires { it.unchecked(); }) {
		auto all = it.unchecked();
		return std::vector(all.begin(), all.end());
	} else if constexpr (requires { it.view(); }) {
		auto all = it.view();
		return std::vector(all.begin(), all.end());
	} else {
		return it;
	}
}

/** An initializer list moves nothing. */
template <class T>
std::vector<T> list(auto &&...items) {
	std::vector<T> all;
	all.reserve(sizeof...(items));
	(all.push_back(std::forward<decltype(items)>(items)), ...);
	return all;
}

/** The first cases of a file, which the interpreter answered in another. The crates' own tests try all of them. */
void cases(const std::string &folder, const char *name, auto answer) {
	at = name;
	std::ifstream given(folder + "/cases.txt"), wanted(folder + "/" + name + ".txt");
	std::string line, number;
	int count = 0;
	for (; count < 64 && std::getline(given, line); count++) {
		CHECK(std::getline(wanted, number));
		std::vector<std::uint8_t> bytes;
		for (std::size_t i = 0; i + 1 < line.size(); i += 2) {
			bytes.push_back(static_cast<std::uint8_t>(std::stoul(line.substr(i, 2), nullptr, 16)));
		}
		CHECK(answer(std::span<const std::uint8_t>(bytes)) == std::stoull(number));
	}
	CHECK(count > 0);
}

// What each library has for text and buffers of its own.
#define LIBRARY(name) \
	do { \
		at = #name "'s buffers"; \
		snek::text words = name::buf_copy(std::string_view("text")); \
		snek::bytes all = name::buf_copy(std::span<const std::uint8_t>(std::array<std::uint8_t, 2>{1, 2})); \
		snek::ref<snek::text> lent = name::str_as_ref(words); \
		CHECK(name::ref_bytes(lent) == words && lent.size() == 4 && lent.unchecked() == words.view()); \
		CHECK(name::ref_bytes(name::buf_as_ref(all)) == all && name::buf_as_ref(all).size() == 2); \
	} while (0)
