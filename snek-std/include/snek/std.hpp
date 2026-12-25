/* snek-std's C++ types, which the C++ header of every crate shares. A crate's header includes it as "snek/std.hpp". It needs
 * C++23, and exceptions. Nothing here is proven: tests check it. */

#ifndef SNEK_STD_HPP_
#define SNEK_STD_HPP_

#if (defined(_MSVC_LANG) && _MSVC_LANG <= 202002L) || (!defined(_MSVC_LANG) && __cplusplus <= 202002L)
#error "snek/std.hpp requires C++23 or later"
#endif

#include "snek/std.h"

#include <concepts>
#include <cstddef>
#include <expected>
#include <functional>
#include <memory>
#include <optional>
#include <span>
#include <stdexcept>
#include <string>
#include <string_view>
#include <tuple>
#include <type_traits>
#include <utility>
#include <variant>

namespace snek {

/** The library refused a borrow or a move, before any of the crate's code ran. What the call takes as `T &&` is still the caller's. */
class error : public ::std::logic_error {
	::snek_status status_;

public:
	error(::snek_status status, const ::std::string &what) : ::std::logic_error(what), status_(status) {}

	/** Why: one of `SNEK_STATUS_…`. */
	::snek_status status() const noexcept { return status_; }
};

/** Owns the handle of a value that stays the library's, and frees it once. It moves and never copies. */
template <class Raw, void (*Free)(Raw *)>
class handle {
	Raw *raw_;

public:
	explicit handle(Raw *raw) noexcept : raw_(raw) {}
	handle(handle &&other) noexcept : raw_(::std::exchange(other.raw_, nullptr)) {}
	handle &operator=(handle other) noexcept {
		::std::swap(raw_, other.raw_);
		return *this;
	}
	~handle() { Free(raw_); }

	/** For the C functions: the handle, which this still owns. */
	Raw *c_raw() const {
		if (raw_ == nullptr) throw error(SNEK_STATUS_MOVED, "the object moved into another");
		return raw_;
	}

	/** For the C functions: the handle, which the caller owns now. */
	Raw *c_release() noexcept { return ::std::exchange(raw_, nullptr); }
};

/** What owns a value that the library compares. It compares as a borrow of it does. */
template <class T>
concept comparable = requires(const T &it) {
	it.c_raw();
	it.as_ref() == it.as_ref();
};

template <comparable T>
bool operator==(const T &one, const T &other) {
	return one.as_ref() == other.as_ref();
}

template <class Signature>
class callback;

/** A function that the library calls during one call only. If it throws, the program ends. */
template <class R, class... A>
class callback<R(A...)> {
	const void *function_;
	R (*call_)(const void *, A...);

public:
	template <class F>
		requires(!::std::same_as<::std::remove_cvref_t<F>, callback> && ::std::is_object_v<::std::remove_reference_t<F>> &&
			::std::is_invocable_r_v<R, F &, A...>)
	callback(F &&function) noexcept
		: function_(::std::addressof(function)), call_([](const void *it, A... args) -> R {
			  auto &f = *static_cast<::std::remove_reference_t<F> *>(const_cast<void *>(it));
			  return ::std::invoke_r<R>(f, ::std::forward<A>(args)...);
		  }) {}

	R operator()(A... args) const { return call_(function_, ::std::forward<A>(args)...); }
};

namespace detail {

/** Throws if a check of the call failed. */
inline void check(::snek_status status, const char *call, const char *(*message)(::snek_status), const char *(*holder)()) {
	if (status == 0) return;
	::std::string what = ::std::string(call) + ": " + message(status);
	const bool is_held = status == SNEK_STATUS_EXCLUSIVE || status == SNEK_STATUS_BORROWED;
	if (const char *by = is_held ? holder() : nullptr) what += ::std::string(", held by ") + by;
	throw error(status, what);
}

} // namespace detail
} // namespace snek

template <::snek::comparable T>
struct std::hash<T> {
	size_t operator()(const T &it) const { return ::std::hash<decltype(it.as_ref())>{}(it.as_ref()); }
};

#endif /* SNEK_STD_HPP_ */
