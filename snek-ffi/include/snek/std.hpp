/* The C++ types that the C++ header of every crate shares. A crate's header includes it as "snek/std.hpp". It needs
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
#include <ranges>
#include <exception>
#include <stdexcept>
#include <string>
#include <string_view>
#include <tuple>
#include <type_traits>
#include <utility>
#include <variant>

#ifdef __clang__
#define SNEK_LIFETIMEBOUND [[clang::lifetimebound]]
#else
#define SNEK_LIFETIMEBOUND
#endif

namespace snek {

namespace detail {
struct factory {
	template<class Owner, class Raw>
	static Owner adopt(Raw *raw) noexcept { return Owner(raw); }
};
}

/** The library refused a borrow or a move, before any of the crate's code ran. What the call takes as `T &&` is still the caller's. */
class error : public ::std::logic_error {
	::snek_status status_;

public:
	error(::snek_status status, const ::std::string &what) : ::std::logic_error(what), status_(status) {}

	/** Why: one of `SNEK_STATUS_…`. */
	::snek_status status() const noexcept { return status_; }
};

/** Owns the handle of a value that stays the library's, and frees it once. It moves and never copies. */
template <class Owner, class Raw, void (*Free)(Raw *)>
class handle {
	Raw *raw_;

	friend Owner;
	explicit handle(Raw *raw) noexcept : raw_(raw) {}

public:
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

/** Pins the lender until scope exit, including on exception. A caller view still needs its backing storage. */
template<class T, class Hold, auto Release, auto Pointer, auto Length>
class hold_guard {
	Hold held_{};
public:
	template<class Token, class Acquire>
	hold_guard(Token token, Acquire acquire) {
		if (auto status = acquire(token, &held_)) throw error(status, "cannot hold borrow");
	}
	hold_guard(const hold_guard &) = delete;
	hold_guard &operator=(const hold_guard &) = delete;
	~hold_guard() { (void)Release(&held_); }
	::std::span<T> span() const & SNEK_LIFETIMEBOUND {
		return {static_cast<T *>(const_cast<void *>(Pointer(&held_))), Length(&held_)};
	}
	::std::span<T> span() const && = delete;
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

/** A function that the library calls during one call only. The trampoline reports exceptions after the native call returns. */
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

// Each invocation has its own status, even when callers share a callback.
template<class F>
struct invocation {
	const F &function;
	::snek_status status = 0;
	template<class... Args>
	decltype(auto) invoke(Args... args) {
		if (status) throw status;
		return function(::std::move(args)...);
	}
	void failed() noexcept {
		if (status) return;
		try { throw; }
		catch (const error &e) { status = e.status() ? e.status() : SNEK_STATUS_CALLBACK; }
		catch (...) { status = SNEK_STATUS_CALLBACK; }
	}
};

template<class Owner, class Check>
auto transfer(Owner &owner, Check check) {
	if (auto status = check(owner.c_raw())) throw error(status, "invalid callback return");
	return owner.c_release();
}

/** Throws if a check of the call failed. */
inline void check(::snek_status status, const char *call, const char *(*message)(::snek_status)) {
	if (status == 0) return;
	::std::string what = ::std::string(call) + ": " + message(status);
	throw error(status, what);
}

} // namespace detail
} // namespace snek

template <::snek::comparable T>
struct std::hash<T> {
	size_t operator()(const T &it) const { return ::std::hash<decltype(it.as_ref())>{}(it.as_ref()); }
};

#endif /* SNEK_STD_HPP_ */
