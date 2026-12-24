/* snek-std's C++ types, which the C++ header of every crate shares. A crate's header includes it as "snek/std.hpp". It needs
 * C++23, and exceptions. Nothing here is proven: tests check it.
 *
 * An allocation that fails while a list crosses ends the program, as it does in Rust. */

#ifndef SNEK_STD_HPP_
#define SNEK_STD_HPP_

#if (defined(_MSVC_LANG) && _MSVC_LANG <= 202002L) || (!defined(_MSVC_LANG) && __cplusplus <= 202002L)
#error "snek/std.hpp requires C++23 or later"
#endif

#include "snek/std.h"

#include <algorithm>
#include <array>
#include <concepts>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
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
#include <vector>

namespace snek {

/** Rust refused a borrow or a move, before any of the crate's code ran. What the call takes as `T &&` is still the caller's, but
 * a buffer that it was given is gone. */
class error : public ::std::logic_error {
	::snek_status status_;

public:
	error(::snek_status status, const ::std::string &what) : ::std::logic_error(what), status_(status) {}

	/** Why: one of `SNEK_STATUS_…`. */
	::snek_status status() const noexcept { return status_; }
};

struct u128 {
	::std::uint64_t lo;
	::std::uint64_t hi;
	friend bool operator==(const u128 &, const u128 &) = default;
};

/** `hi * 2^64 + lo`. */
struct i128 {
	::std::uint64_t lo;
	::std::int64_t hi;
	friend bool operator==(const i128 &, const i128 &) = default;
};

/** A checked borrow of a `T`, `&T` in Rust. Copy it freely. One that Rust returned fails with an error once what lent it moved on.
 * One made of a C++ object must not outlive that object, or the one that it moved into, and assigning to that ends it too. But it
 * may outlive the value: it fails once that dropped or a call took it. */
template <class T>
class ref;

/** As `ref`, but `&mut T`. */
template <class T>
class ref_mut;

namespace detail {

[[noreturn]] inline void fail(const char *why) noexcept {
	::std::fprintf(stderr, "snek: %s\n", why);
	::std::abort();
}

[[noreturn]] inline void refuse(::snek_status status, const char *call, const char *why, const char *holder) {
	::std::string what = ::std::string(call) + ": " + why;
	if (holder != nullptr) what += ::std::string(", held by ") + holder;
	throw error(status, what);
}

template <class Char>
using view_of = ::std::conditional_t<::std::same_as<Char, char>, ::std::string_view, ::std::span<const ::std::uint8_t>>;

template <class Char>
view_of<Char> view(const void *ptr, ::std::size_t len) noexcept {
	return view_of<Char>(static_cast<const Char *>(ptr), len);
}

template <class Char>
view_of<Char> view(const ::snek_buf &raw) noexcept {
	return view<Char>(raw.ptr, raw.len);
}

/** What an empty view or list points at, as a null pointer is `None`. */
template <class T>
const T *or_empty(const T *ptr) noexcept {
	alignas(T) static constexpr ::std::byte empty[sizeof(T)]{};
	return ptr != nullptr ? ptr : reinterpret_cast<const T *>(empty);
}

inline ::snek_buf lower(::std::span<const ::std::uint8_t> it) noexcept {
	return {or_empty(it.data()), it.size(), nullptr};
}

inline ::snek_buf lower(::std::string_view it) noexcept {
	return {or_empty(reinterpret_cast<const ::std::uint8_t *>(it.data())), it.size(), nullptr};
}

inline ::snek_u128 lower(const u128 &it) noexcept {
	return {it.lo, it.hi};
}

inline ::snek_u128 lower(const i128 &it) noexcept {
	return {it.lo, static_cast<::std::uint64_t>(it.hi)};
}

inline const ::snek_vtable &vtable(const ::snek_buf &raw) noexcept {
	const auto &it = **static_cast<const ::snek_vtable *const *>(raw.owner);
	if (it.abi != SNEK_STD_ABI) fail("a buffer is of a library with another ABI");
	return it;
}

/** Frees a handle. */
template <auto Free>
struct freeing {
	template <class T>
	void operator()(T *handle) const noexcept {
		Free(handle);
	}
};

} // namespace detail

/** Bytes or text that it owns: Rust's own allocation, whose copies share it, or one that C++ made. */
template <class Char>
class buffer {
	// Rust's if it has an owner, or else of `new[]`, or null for none.
	::snek_buf raw_{};

public:
	using view_type = detail::view_of<Char>;

	buffer() noexcept = default;

	/** A copy of what `T` views. */
	template <class T>
		requires(!::std::same_as<T, buffer> && ::std::convertible_to<const T &, view_type>)
	buffer(const T &from) {
		view_type it = from;
		if (it.empty()) return;
		auto *copy = new ::std::uint8_t[it.size()];
		::std::memcpy(copy, it.data(), it.size());
		raw_ = {copy, it.size(), nullptr};
	}

	buffer(const buffer &other) {
		if (other.raw_.owner == nullptr) {
			*this = buffer(other.view());
			return;
		}
		raw_ = other.raw_;
		raw_.owner = detail::vtable(raw_).share(raw_.owner);
	}

	buffer(buffer &&other) noexcept : raw_(::std::exchange(other.raw_, {})) {}

	buffer &operator=(buffer other) noexcept {
		::std::swap(raw_, other.raw_);
		return *this;
	}

	~buffer() {
		if (raw_.owner != nullptr) {
			detail::vtable(raw_).free(raw_.owner);
		} else {
			delete[] raw_.ptr;
		}
	}

	view_type view() const noexcept { return detail::view<Char>(raw_); }
	operator view_type() const noexcept { return view(); }
	::std::size_t size() const noexcept { return raw_.len; }
	bool empty() const noexcept { return raw_.len == 0; }

	friend bool operator==(const buffer &a, const buffer &b) noexcept {
		return a.size() == b.size() && (a.empty() || ::std::memcmp(a.raw_.ptr, b.raw_.ptr, a.size()) == 0);
	}

	/** For the C functions: takes over a buffer that one returned. */
	static buffer adopt(::snek_buf raw) noexcept {
		buffer it;
		it.raw_ = raw;
		return it;
	}

	/** For the C functions: what this has, which it still owns. */
	const ::snek_buf &raw() const noexcept { return raw_; }

	/** For the C functions: what a call that takes a buffer by value gets. This then no longer has Rust's, and still has C++'s,
	 * which the call copies. */
	::snek_buf give() noexcept {
		return raw_.owner != nullptr ? ::std::exchange(raw_, {}) : detail::lower(view());
	}
};

/** A `Vec<u8>`. */
using bytes = buffer<::std::uint8_t>;

/** A `String`. Rust checks that what C++ makes is UTF-8, and ends the program if it isn't. */
using text = buffer<char>;

/** Bytes or text that a call keeps: a view, which Rust copies, or a buffer that moves in, which it takes with no copy if Rust made
 * it. */
template <class Char>
class input {
	buffer<Char> own_;
	::snek_buf view_{};

public:
	template <class T>
		requires ::std::convertible_to<const T &, detail::view_of<Char>>
	input(const T &from) : view_(detail::lower(detail::view_of<Char>(from))) {}

	input(buffer<Char> &&from) noexcept : own_(::std::move(from)) {}

	/** For the C functions: what the call gets. */
	::snek_buf give() noexcept { return view_.ptr != nullptr ? view_ : own_.give(); }
};

template <>
class ref<bytes> {
	::snek_bytes_ref raw_;

public:
	explicit ref(::snek_bytes_ref raw) noexcept : raw_(raw) {}

	::std::size_t size() const noexcept { return raw_.raw.len; }

	/** The bytes, with no copy and no check: read them only while nothing uses what lent them. `ref_bytes` of each library
	 * checks that, and copies them. */
	::std::span<const ::std::uint8_t> unchecked() const noexcept {
		return detail::view<::std::uint8_t>(raw_.raw.ptr, raw_.raw.len);
	}

	::snek_bytes_ref raw() const noexcept { return raw_; }
};

template <>
class ref<text> {
	::snek_str_ref raw_;

public:
	explicit ref(::snek_str_ref raw) noexcept : raw_(raw) {}

	::std::size_t size() const noexcept { return raw_.bytes.raw.len; }

	/** As that of `ref<bytes>`. */
	::std::string_view unchecked() const noexcept {
		return detail::view<char>(raw_.bytes.raw.ptr, raw_.bytes.raw.len);
	}

	/** The same borrow, as bytes. */
	operator ref<bytes>() const noexcept { return ref<bytes>(raw_.bytes); }

	::snek_str_ref raw() const noexcept { return raw_; }
};

template <>
class ref_mut<bytes> : public ref<bytes> {
public:
	explicit ref_mut(::snek_bytes_mut raw) noexcept : ref(raw.shared) {}

	/** The bytes to write, with no check: use them only while nothing else uses what lent them. */
	::std::span<::std::uint8_t> unchecked() const noexcept {
		auto it = ref::unchecked();
		return {const_cast<::std::uint8_t *>(it.data()), it.size()};
	}

	::snek_bytes_mut raw() const noexcept { return {ref::raw()}; }
};

/** Bytes or text that a call only reads: a view, or a checked borrow. */
template <class Char>
class argument {
	using raw_type = ::std::conditional_t<::std::same_as<Char, char>, ::snek_str_arg, ::snek_bytes_arg>;
	raw_type raw_{};

public:
	template <class T>
		requires ::std::convertible_to<const T &, detail::view_of<Char>>
	argument(const T &from) {
		raw_.is_view = true;
		raw_.view = detail::lower(detail::view_of<Char>(from));
	}

	argument(ref<buffer<Char>> from) noexcept { raw_.loan = from.raw(); }

	raw_type raw() const noexcept { return raw_; }
};

template <class Signature>
class callback;

/** A function that Rust calls during one call only. If it throws, the program ends. */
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

/** The value of a buffer that Rust gave, or a copy of one that it only lent. */
template <class Char>
buffer<Char> lift(const ::snek_buf &raw, bool takes) {
	return takes ? buffer<Char>::adopt(raw) : buffer<Char>(view<Char>(raw));
}

template <class T>
T lift(const ::snek_u128 &raw) noexcept {
	return {raw.lo, static_cast<decltype(T::hi)>(raw.hi)};
}

template <class C, ::std::size_t N>
C lower_array(const ::std::array<::std::uint8_t, N> &it) noexcept {
	C raw{};
	::std::copy(it.begin(), it.end(), raw.items);
	return raw;
}

template <::std::size_t N, class C>
::std::array<::std::uint8_t, N> lift_array(const C &raw) noexcept {
	::std::array<::std::uint8_t, N> it{};
	::std::copy_n(raw.items, N, it.begin());
	return it;
}

/** The C list of items that are the same in C. */
template <class C>
C block(const auto &items) noexcept {
	return {or_empty(::std::data(items)), ::std::size(items), nullptr};
}

/** What the arguments of one call point at. */
class arena {
	::std::vector<::std::unique_ptr<::std::byte[]>> all_;

public:
	/** The C list of `items`, each lowered. */
	template <class C, class Items, class Lower>
	C list(const Items &items, Lower lower) {
		using T = ::std::remove_const_t<::std::remove_pointer_t<decltype(C::ptr)>>;
		static_assert(::std::is_trivially_copyable_v<T> && alignof(T) <= __STDCPP_DEFAULT_NEW_ALIGNMENT__);
		// It is never null, as that is `None`.
		auto &place = all_.emplace_back(::std::make_unique<::std::byte[]>(items.size() * sizeof(T) + 1));
		auto *all = reinterpret_cast<T *>(place.get());
		::std::size_t at = 0;
		for (auto &&it : items) ::new (all + at++) T(lower(it));
		return {all, items.size(), nullptr};
	}
};

/** Frees the array of a C list, but not the items, which C++ took over. */
template <class C>
void spend(C raw, bool takes, void (*free)(C)) noexcept {
	raw.len = 0;
	if (takes) free(raw);
}

/** The items of a C list, whose array it frees if `takes`. */
template <class T, class C, class Lift>
::std::vector<T> lift_list(const C &raw, bool takes, void (*free)(C), Lift lift) noexcept {
	::std::vector<T> all;
	if constexpr (::std::same_as<const T *, decltype(C::ptr)>) {
		all.assign(raw.ptr, raw.ptr + raw.len);
	} else {
		all.reserve(raw.len);
		for (::std::size_t i = 0; i < raw.len; i++) all.push_back(lift(raw.ptr[i]));
	}
	spend(raw, takes, free);
	return all;
}

/** As `lift_list`, of exactly `N` items. */
template <class T, ::std::size_t N, class C, class Lift>
::std::array<T, N> lift_items(const C &raw, bool takes, void (*free)(C), Lift lift) noexcept {
	if (raw.len != N) fail("an array has another length");
	auto all = [&]<::std::size_t... I>(::std::index_sequence<I...>) {
		return ::std::array<T, N>{lift(raw.ptr[I])...};
	}(::std::make_index_sequence<N>());
	spend(raw, takes, free);
	return all;
}

} // namespace detail
} // namespace snek

#endif /* SNEK_STD_HPP_ */
