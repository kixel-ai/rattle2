// What C++ may do with objects, borrows and threads that no recorded call does, and what it may not. That the C functions check
// each call, handles.c tests.

#include "boundary.hpp"
#include "lent.hpp"
#include "slab.hpp"
#include "test.h"

#include <array>
#include <atomic>
#include <csignal>
#include <sys/wait.h>
#include <thread>
#include <unistd.h>
#include <unordered_set>
#include <vector>

using boundary::Bytes, boundary::Bytes_ref, boundary::Journal, boundary::Journal_ref, boundary::String;

#define BYTES(library, text) library::Bytes::view({(const uint8_t *)text, sizeof(text) - 1})
#define SAYS(borrow, text) SAME(borrow, text, sizeof(text) - 1)
#define THROWS(call, why) \
	do { \
		int thrown = 0; \
		try { \
			(void)(call); \
		} catch (const snek::error &it) { \
			thrown = it.status(); \
			CHECK(strlen(it.what()) > 0); \
		} \
		CHECK(thrown == why); \
	} while (0)

// What owns a value moves and never copies, and a borrow copies. Neither is made of the other, or of anything of C++'s, unless a
// call says so.
static_assert(std::is_nothrow_move_constructible_v<Journal> && !std::is_copy_constructible_v<Journal>);
static_assert(std::is_trivially_copyable_v<Journal_ref> && !std::is_convertible_v<Journal &, Journal_ref>);
static_assert(!std::is_convertible_v<Bytes_ref, Bytes> && !std::is_constructible_v<Bytes, Bytes_ref>);
static_assert(!std::is_constructible_v<String, const char *> && !std::is_constructible_v<String, std::string>);
// Only the library makes an owner of a raw handle, a `&mut` has one holder, and nothing borrows from what ends at once. Text that stays
// can be viewed.
static_assert(!std::is_constructible_v<Journal, boundary_Journal *> && !std::is_constructible_v<Bytes, boundary_Bytes *>);
static_assert(!std::is_copy_constructible_v<boundary::Bytes_mut> && !std::is_copy_assignable_v<boundary::Bytes_mut>);
static_assert(std::is_nothrow_move_constructible_v<boundary::Bytes_mut> && std::is_nothrow_move_assignable_v<boundary::Bytes_mut>);
static_assert(!std::is_copy_constructible_v<Bytes_ref::guard> && !std::is_move_constructible_v<Bytes_ref::guard>);
template <class T>
concept can_lend = requires(T &&it) { std::forward<T>(it).as_ref(); };
template <class T>
concept can_lend_mut = requires(T &&it) { std::forward<T>(it).as_mut(); };
static_assert(can_lend<Journal &> && can_lend<const Journal &> && !can_lend<Journal> && !can_lend<const Journal>);
static_assert(can_lend_mut<Bytes &> && !can_lend_mut<Bytes> && !can_lend_mut<const Bytes &>);
template <class Owner, class T>
concept can_view = requires(T &&it) { Owner::view(std::forward<T>(it)); };
static_assert(can_view<String, std::string &> && can_view<String, std::string_view> && can_view<String, const char (&)[5]>);
static_assert(can_view<String, const char *> && can_view<String, const char *&>);
static_assert(!can_view<String, std::string> && !can_view<Bytes, std::vector<uint8_t>> && can_view<Bytes, std::vector<uint8_t> &>);
static_assert(!can_view<boundary::Vec_u32, std::vector<uint32_t>> && can_view<boundary::Vec_u32, std::span<const uint32_t>>);
template <class T>
concept can_view_mut = requires(T &&it) { Bytes::view_mut(std::forward<T>(it)); };
static_assert(can_view_mut<std::vector<uint8_t> &> && !can_view_mut<std::vector<uint8_t>> && !can_view_mut<const std::vector<uint8_t> &>);
template <class T>
concept opens = requires(T &&it) { std::forward<T>(it).span(); };
static_assert(opens<Bytes_ref::guard &> && !opens<Bytes_ref::guard>);

// That a call aborts, in a process of its own.
template <typename F>
static void aborts(F call) {
	fflush(nullptr);
	const pid_t child = fork();
	CHECK(child >= 0);
	if (child == 0) {
		std::signal(SIGABRT, SIG_DFL);
		CHECK(freopen("/dev/null", "w", stderr));
		call();
		_exit(0);
	}
	int how;
	CHECK(waitpid(child, &how, 0) == child);
	CHECK(WIFSIGNALED(how) && WTERMSIG(how) == SIGABRT);
}

static Journal journal_of(uint8_t byte) {
	Journal journal = Journal::new_();
	journal.push(byte);
	return journal;
}

// What borrows a whole value ends with it, as what borrows a part does.
static void misuse() {
	std::optional<Journal> journal = journal_of(7);
	const Journal_ref whole = journal->as_ref();
	journal.reset();
	THROWS(whole.bytes(), SNEK_STATUS_OUTLIVED);
	std::optional<boundary::Counter> counter = boundary::Counter::new_();
	const boundary::Counter_ref alone = counter->as_ref();
	counter.reset();
	THROWS(alone.add(1), SNEK_STATUS_OUTLIVED);
	// A hold ends with its scope, also if that throws.
	Journal held = journal_of(7);
	try {
		const Bytes_ref::guard open = held.as_ref().bytes().hold();
		held.push(8);
	} catch (const snek::error &it) {
		CHECK(it.status() == SNEK_STATUS_BORROWED);
	}
	held.push(8);
}

static void moves() {
	Journal journal = journal_of(7);
	(void)std::move(journal).finish();
	THROWS(journal.as_ref(), SNEK_STATUS_MOVED);
	THROWS(std::move(journal).finish(), SNEK_STATUS_MOVED);
	THROWS(journal.push(7), SNEK_STATUS_MOVED);
	// One that moved into another has nothing.
	journal = journal_of(7);
	Journal next = std::move(journal);
	THROWS(journal.push(7), SNEK_STATUS_MOVED);
	THROWS(journal.as_ref(), SNEK_STATUS_MOVED);
	next.push(8);
	journal = std::move(next);
	CHECK(SAYS(journal.as_ref().bytes(), "\7\10"));

	// A call that is refused takes nothing.
	Journal one = Journal::new_(), other = Journal::new_();
	{
		const Bytes_ref none = one.as_ref().bytes();
		const Bytes_ref::guard held = none.hold();
		THROWS(one.append(std::move(other)), SNEK_STATUS_BORROWED);
		THROWS(std::move(one).finish(), SNEK_STATUS_BORROWED);
		try {
			one.push(9);
			CHECK(!"it was refused");
		} catch (const snek::error &it) {
			CHECK(std::string_view(it.what()).starts_with("boundary::Journal::push: "));
		}
	}
	{
		// What is held outlives the object that owned it. LeakSanitizer sees that the release frees it.
		std::optional<Journal> held_one = journal_of(5);
		const Bytes_ref lent = held_one->as_ref().bytes();
		lent.with_bytes([&](std::span<const uint8_t> all) {
			held_one.reset();
			CHECK(all.size() == 1 && all[0] == 5);
		});
		THROWS(boundary::hash(lent), SNEK_STATUS_OUTLIVED);
	}
	other.push(7);
	one.append(std::move(other));
	CHECK(SAYS(one.as_ref().bytes(), "\7"));
	THROWS(one.append(std::move(other)), SNEK_STATUS_MOVED);

	// Bytes, text and lists move as any other does.
	Bytes bytes = BYTES(boundary, "ab").clone();
	const Bytes_ref lent = bytes.as_ref();
	boundary::Event event = boundary::Event::new_data(std::move(bytes));
	THROWS(bytes.as_ref(), SNEK_STATUS_MOVED);
	THROWS(boundary::Event::new_data(std::move(bytes)), SNEK_STATUS_MOVED);
	THROWS(boundary::hash(lent), SNEK_STATUS_OUTLIVED);
	// It isn't that variant, and stays.
	CHECK(!std::move(event).into_noted());
	CHECK(event.as_ref().which() == BOUNDARY_EVENT_KIND_DATA);
	bytes = std::move(event).into_data().value();
	CHECK(SAYS(bytes.as_ref(), "ab"));
	THROWS(event.as_ref(), SNEK_STATUS_MOVED);

	// Either may be missing.
	Journal seven = journal_of(7);
	const Journal neither = boundary::joined(std::nullopt, std::nullopt), both = boundary::joined(journal_of(6), seven.as_ref());
	CHECK(neither.as_ref().bytes().size() == 0 && SAYS(both.as_ref().bytes(), "\6\7"));
}

#define LARGE 50021
#define COSTS(count, ...) \
	do { \
		allocations = larges = 0; \
		__VA_ARGS__; \
		CHECK(allocations == (count) && larges == 0); \
	} while (0)
// What goes from one call into another stays where it is, and costs what it costs C.
static void stays() {
	const std::string own(LARGE, 'x');
	std::vector<uint32_t> numbers(LARGE);
	for (uint32_t n = 0; n < LARGE; n++) numbers[n] = n;
	// Handles share what tells that a borrow has ended. Enough of them are ready after this.
	{
		std::vector<Journal> ready;
		for (int n = 0; n < 64; n++) ready.push_back(Journal::new_());
	}
	count_allocations(LARGE);

	const boundary::String_ref view = String::view(own).value();
	CHECK(allocations == 0 && (const void *)AT(view) == own.data());
	String name = view.clone();
	CHECK(allocations == 2 && larges == 1);
	Bytes body = Bytes::view({(const uint8_t *)own.data(), LARGE}).clone();
	boundary::Vec_u32 levels = boundary::Vec_u32::view(numbers).clone();
	CHECK(allocations == 6 && larges == 3);
	const void *const at_name = AT(name.as_ref()), *const at_body = AT(body.as_ref()), *const at_levels = AT(levels.as_ref());

	// A message of them, through a call of the crate's and back.
	boundary::Vec_Sample samples = boundary::Vec_Sample::new_(0);
	std::optional<boundary::Kind> kind;
	COSTS(1, kind = boundary::Kind::new_levels(std::move(levels), {1, true}));
	std::optional<boundary::Message> message;
	COSTS(1, message = boundary::Message::from_fields(std::move(name), {{1, 2, 3, 4}}, std::move(body), std::move(samples),
				 std::move(*kind), {.some = false, .value = {}}));
	// A callback gets it for good, and gives it back.
	const auto same = [](boundary::Message it, boundary_Column) -> std::expected<boundary::Message, String> { return it; };
	COSTS(2, message = boundary::sent(std::move(*message), same));
	const boundary::Message_ref lent = message->as_ref();
	COSTS(0, CHECK(AT(lent.get_name()) == at_name && AT(lent.get_body()) == at_body));
	COSTS(0, CHECK(AT(lent.get_kind().get_levels_levels().value()) == at_levels));
	COSTS(3, auto [name_out, body_out, kind_out] = std::move(*message).into_parts();
		name = std::move(name_out), body = std::move(body_out), kind = std::move(kind_out));
	CHECK(AT(name.as_ref()) == at_name && AT(body.as_ref()) == at_body);
	COSTS(1, levels = std::get<0>(std::move(*kind).into_levels().value()));
	const boundary::Vec_u32_ref all = levels.as_ref();
	CHECK(AT(all) == at_levels && all.size() == LARGE && held_number(all, LARGE - 1) == LARGE - 1);
	count_allocations(SIZE_MAX);
}

// What a call borrows from a page, and from a list.
static void lends() {
	lent::Page page = lent::Page::new_(BYTES(lent, "\1\2\3"));
	page.push(4);
	CHECK(SAYS(page.as_ref().bytes(), "\1\2\3\4"));
	int count = 0;
	CHECK(lent::sum_after(page.as_ref(), [&] {
		// The call has the page.
		THROWS(page.push(1), SNEK_STATUS_BORROWED);
		count++;
	}) == 10 && count == 1);
	page.push(5);
	lent_Scale scale{.count = 4, .factor = 2};
	lent::Scale_count(scale, page.as_ref());
	CHECK(scale.count == 9 && scale.factor == 2);
	const lent::Tally whole = lent::Tally::new_(std::move(page));
	THROWS(page.as_ref(), SNEK_STATUS_MOVED);
	CHECK(scale.count == 9);
	const boundary::String_ref text = boundary::String::view("text").value();
	const boundary::String copied = text.clone();
	CHECK(text == copied.as_ref() && std::hash<boundary::String_ref>()(text) == std::hash<boundary::String_ref>()(copied.as_ref()));

	lent::Vec_Mark marks = lent::Vec_Mark::new_(1);
	marks.push(lent::Mark_new(3)), marks.push(lent::Mark_new(4));
	const lent::Vec_Mark_ref all = marks.as_ref();
	CHECK(lent::marked(all) == 7 && all.size() == 2);
	lent::Vec_Mark others = all.clone();
	CHECK(others.pop().some && others.pop().some && !others.pop().some);
	others.push(all.get(1));
	CHECK(lent::marked(others.as_ref()) == 4);
	CHECK(lent::taken(std::move(marks)) == 7);
	THROWS(lent::marked(all), SNEK_STATUS_OUTLIVED);
	lent::Bytes bytes = lent::Bytes::zeroed(2);
	bytes.as_mut().with_bytes([](std::span<uint8_t> all) { all[0] = 1; });
	CHECK(SAYS(bytes.as_ref(), "\1\0"));
	CHECK(bytes.as_ref().clone() == bytes && !(bytes.as_ref() == BYTES(lent, "\1")));
	uint8_t own[2] = {1, 2};
	CHECK(AT(lent::Bytes::view_mut(own)) == own);
}

static void borrows() {
	std::optional<Journal> journal = journal_of(7);
	Bytes_ref bytes = journal->as_ref().bytes();
	CHECK(SAYS(bytes, "\7") && boundary::hash(bytes) == boundary::hash(BYTES(boundary, "\7")));
	journal->push(8);
	THROWS(boundary::hash(bytes), SNEK_STATUS_OUTLIVED);

	// C++ writes through this one, and the library reads it, until something else uses the journal.
	boundary::Bytes_mut place = journal->bytes_mut();
	{
		const boundary::Bytes_mut::guard held = place.hold();
		held.span()[1] = 9;
		THROWS(boundary::reverse(place), SNEK_STATUS_BORROWED);
	}
	boundary::reverse(place);
	CHECK(SAYS(place, "\11\7"));
	bytes = journal->as_ref().bytes();
	THROWS(boundary::reverse(place), SNEK_STATUS_OUTLIVED);
	journal.reset();
	THROWS(boundary::hash(bytes), SNEK_STATUS_OUTLIVED);

	// One of a part lasts as long as the whole.
	boundary::Shelf shelf = boundary::Shelf::from_fields(journal_of(5), boundary::Column_try_from_u32(3).value());
	Journal_ref inside = shelf.as_ref().get_journal();
	boundary::Vec_Shelf shelves = boundary::Vec_Shelf::new_(1);
	shelves.push(std::move(shelf));
	THROWS(inside.bytes(), SNEK_STATUS_OUTLIVED);
	inside = shelves.as_ref().get(0).get_journal();
	CHECK(SAYS(inside.bytes(), "\5"));
	(void)shelves.pop();
	THROWS(inside.bytes(), SNEK_STATUS_OUTLIVED);

	// Something empty isn't nothing, and C++ has no address for it.
	CHECK(boundary::hash(Bytes::view({})) == boundary::hash(BYTES(boundary, "")));
	boundary::Bag bag = boundary::bag();
	CHECK(!boundary::last(bag.as_ref()) && boundary::put(bag, Bytes::view({})) == 1 && boundary::last(bag.as_ref()));
	CHECK(String::view({}) && !String::view("\377"));
	std::vector<uint8_t> own = {1, 2, 3};
	boundary::reverse(Bytes::view_mut(own));
	CHECK(own == std::vector<uint8_t>({3, 2, 1}));
}

// One call at a time uses what isn't `Sync`, on any thread, and lends a part of it that is.
static void alone() {
	std::optional<lent::Tally> tally = lent::Tally::new_(lent::Page::new_(BYTES(lent, "page")));
	const auto nothing = [] {};
	const auto beside = [&] {
		THROWS(tally->as_ref().add(nothing), SNEK_STATUS_BORROWED);
		std::thread([&] { THROWS(tally->as_ref().add(nothing), SNEK_STATUS_BORROWED); }).join();
	};
	CHECK(tally->as_ref().add(beside) == 1);
	const lent::Page_ref page = tally->as_ref().page();
	CHECK(SAYS(page.bytes(), "page"));
	CHECK(tally->as_ref().add(nothing) == 2);
	THROWS(page.bytes(), SNEK_STATUS_OUTLIVED);
	const lent::Page_ref renewed = tally->renewed();
	CHECK(renewed.bytes().size() == 0);
	tally.reset();
	THROWS(renewed.bytes(), SNEK_STATUS_OUTLIVED);
}

static void values() {
	CHECK(!boundary::Column_try_from_u32(1000));
	auto refused = boundary::Code_try_from_bytes(BYTES(boundary, "\1\2\3"));
	CHECK(!refused && refused.error().tag == BOUNDARY_NOCODE_LENGTH && refused.error().length._0 == 3);
	const boundary_Code code = boundary::Code_try_from_array_u8_2({{2, 9}}).value();
	CHECK(boundary::Code_into_tuple_u8_u8(code)._1 == 7);

	// Equal values are one in a set, of what the library owns as of plain ones.
	std::unordered_set<boundary_Stamp> stamps = {{true, 4}, {true, 4}, {true, 5}};
	CHECK(stamps.size() == 2 && stamps.contains({true, 5}) && !stamps.contains({false, 5}));
	std::unordered_set<String> names;
	names.insert(String::view("one").value().clone());
	names.insert(String::view("one").value().clone());
	names.insert(String::view("two").value().clone());
	CHECK(names.size() == 2 && names.contains(String::view("two").value().clone()));
	CHECK(!(BYTES(boundary, "a") == BYTES(boundary, "b")));
}

static void callbacks() {
	int calls = 0;
	const auto is_even = [&](uint8_t it) { return ++calls, it % 2 == 0; };
	CHECK(boundary::count_if(BYTES(boundary, "\1\2\4"), is_even) == 2 && calls == 3);
	// It gets its bytes for good, and may keep them.
	std::optional<Bytes> kept;
	const Bytes given = boundary::piped(BYTES(boundary, "ab"), [&](Bytes it) {
		Bytes other = it.as_ref().clone();
		kept = std::move(it);
		return other;
	});
	CHECK(kept->as_ref().size() > 0 && given.as_ref().size() > 0);

	// One that throws is called no more, and its caller hears of it once the library is done.
	calls = 0;
	const auto refuses = [&](uint8_t) -> bool {
		calls++;
		throw std::runtime_error("no");
	};
	THROWS(boundary::count_if(BYTES(boundary, "\1\2\3"), refuses), SNEK_STATUS_CALLBACK);
	CHECK(calls == 1);
	// An error of the library keeps its status. What the call had made is freed, which LeakSanitizer sees.
	Journal gone = journal_of(1);
	(void)std::move(gone).finish();
	THROWS(boundary::count_if(BYTES(boundary, "\1"), [&](uint8_t) { return gone.push(1), true; }), SNEK_STATUS_MOVED);
	THROWS(boundary::piped(BYTES(boundary, "ab"), [](Bytes) -> Bytes { throw 7; }), SNEK_STATUS_CALLBACK);
	// So does one that gives what it no longer has, or what is lent still.
	THROWS(boundary::piped(BYTES(boundary, "ab"), [&](Bytes it) {
		kept = std::move(it);
		return it;
	}), SNEK_STATUS_MOVED);
	std::optional<Bytes_ref::guard> open;
	THROWS(boundary::piped(BYTES(boundary, "ab"), [&](Bytes it) {
		open.emplace(static_cast<const boundary_Bytes_ref &>(it.as_ref()), boundary_Bytes_ref_hold);
		return it;
	}), SNEK_STATUS_BORROWED);
	CHECK(open->span().size() > 0);
	open.reset();
	// An error that has no variant for 0 crosses too, and what isn't `Sync` is checked as anything else is.
	using lent::Tally;
	using Given = std::expected<Tally, lent_Refused>;
	const auto tally = [] { return Tally::new_(lent::Page::new_(BYTES(lent, "ab"))); };
	CHECK(lent::handed(tally(), [](Tally it) -> Given { return it; }).value() == 2);
	CHECK(lent::handed(tally(), [](Tally) -> Given { return std::unexpected(LENT_REFUSED_UNKNOWN); }).error() == LENT_REFUSED_UNKNOWN);
	THROWS(lent::handed(tally(), [](Tally) -> Given { throw 7; }), SNEK_STATUS_CALLBACK);
	THROWS(lent::handed(tally(), [](Tally it) -> Given {
		// It stays an empty shell, as C's functions leave the handle.
		size_t count = 0;
		CHECK(lent_ended(it.c_raw(), &count) == SNEK_STATUS_OK && count == 2);
		return it;
	}), SNEK_STATUS_MOVED);
	CHECK(lent::ended(std::nullopt) == 0 && lent::ended(tally()) == 2);
	// The same function still works.
	CHECK(boundary::count_if(BYTES(boundary, "\1\2\4"), is_even) == 2);
}

// An empty list says so without a look at its items.
template <class... T>
static void counts() {
	const auto count = [](const auto &none) { CHECK(none.as_ref().size() == 0); };
	(count(T::new_(1)), ...);
}

// A `&mut` goes from one variable to another, and only its last holder has the bytes.
template <class Bytes, class Mut>
static void changes() {
	Bytes own = Bytes::view({(const uint8_t *)"frame", 5}).clone(), other = own.as_ref().clone();
	Mut place = other.as_mut(), moved = own.as_mut();
	place = std::move(moved);
	Mut last = std::move(place);
	CHECK(last.size() == 5 && place.size() == 0);
	last.with_bytes([](std::span<uint8_t> it) { it[0] = 'F'; });
	CHECK(own.as_ref().with_bytes([](auto it) { return it[0]; }) == 'F' && other.as_ref().size() == 5);
	const auto held = own.as_ref().hold();
	CHECK(held.span().size() == 5);
}

// C++ has no address for an empty span either.
static void views() {
	counts<boundary::Vec_Acked, boundary::Vec_Sample, boundary::Vec_Shelf, boundary::Vec_Stamp, boundary::Vec_String,
		boundary::Vec_tuple_u16_bool, boundary::Vec_Wide>();
	CHECK(boundary::String::view("four").value().size() == 4);
	changes<Bytes, boundary::Bytes_mut>();
	changes<lent::Bytes, lent::Bytes_mut>();
	changes<slab::Bytes, slab::Bytes_mut>();
	const boundary::Vec_u32_ref none = boundary::Vec_u32::view({});
	CHECK(AT(none) && (uintptr_t)AT(none) % alignof(uint32_t) == 0 && none.size() == 0);
	const boundary::Vec_u32 copied = none.clone();
	CHECK(copied.as_ref() == none);
	const boundary::Bytes_mut nothing = Bytes::view_mut({});
	CHECK(AT(nothing) && nothing.size() == 0);
	boundary::reverse(nothing);
	aborts([] { (void)boundary::Vec_u32_ref(boundary_Vec_u32_view(nullptr, 4)).clone(); });
	aborts([] { boundary::reverse(boundary::Bytes_mut(boundary_Bytes_view_mut(nullptr, 4))); });

	// A call that changes C++'s own bytes has them alone.
	std::vector<uint8_t> own = {1, 2, 3, 4};
	const std::span<uint8_t> all = own;
	using Own = lent::Bytes;
	THROWS(lent::exchange(Own::view_mut(own), Own::view_mut(own)), SNEK_STATUS_EXCLUSIVE);
	THROWS(lent::exchange(Own::view_mut(all.first(3)), Own::view_mut(all.last(2))), SNEK_STATUS_EXCLUSIVE);
	THROWS(lent::copied(Own::view_mut(own), Own::view(own)), SNEK_STATUS_BORROWED);
	THROWS(lent::same(Own::view(own)), SNEK_STATUS_OUTLIVED);
	CHECK(own == std::vector<uint8_t>({1, 2, 3, 4}));
	lent::exchange(Own::view_mut(all.first(2)), Own::view_mut(all.last(2)));
	CHECK(own == std::vector<uint8_t>({3, 4, 1, 2}));
	lent::copied(Own::view_mut(all.first(2)), Own::view(all.last(2)));
	CHECK(own == std::vector<uint8_t>({1, 2, 1, 2}));
	const Own kept = Own::view(own).clone();
	CHECK(lent::same(kept.as_ref()) == kept.as_ref());
	// A moved `&mut` leads nowhere.
	boundary::Bytes_mut place = Bytes::view_mut(own);
	const boundary::Bytes_mut taken = std::move(place);
	CHECK(taken.size() == 4 && place.size() == 0 && !AT(place));

	std::string text = "text";
	const boundary::String_ref shown = String::view(text).value();
	text[1] = '\xff';
	THROWS(shown.clone(), SNEK_STATUS_OUTLIVED);
	THROWS(shown.hold(), SNEK_STATUS_OUTLIVED);
}

// What borrows is an object too, which keeps its lender as it was, and the lender's memory after it.
static void keeps() {
	std::optional<Journal> journal = journal_of(7);
	journal->push(8);
	std::optional<boundary::Reader> reader = journal->reader();
	static_assert(!std::is_copy_constructible_v<boundary::Reader>);
	THROWS(journal->push(9), SNEK_STATUS_BORROWED);
	CHECK(reader->next().value == 7);
	Bytes_ref rest = reader->as_ref().rest();
	CHECK(SAYS(rest, "\10"));
	// One that moves goes on where it was.
	boundary::Reader moved = std::move(*reader);
	THROWS(reader->next(), SNEK_STATUS_MOVED);
	CHECK(moved.next().value == 8 && !moved.next().some);
	reader = std::move(moved);
	reader.reset();
	CHECK(boundary::hash(rest) == boundary::hash(BYTES(boundary, "\10")));
	journal->push(9);
	THROWS(boundary::hash(rest), SNEK_STATUS_OUTLIVED);
	reader = journal->reader();
	rest = reader->as_ref().rest();
	journal.reset();
	CHECK(SAYS(rest, "\7\10\11"));
	THROWS(reader->next(), SNEK_STATUS_OUTLIVED);
	THROWS(reader->as_ref().rest(), SNEK_STATUS_OUTLIVED);

	Bytes bytes = BYTES(boundary, "\4ab").clone();
	boundary::Slip slip = boundary::slip(bytes);
	{
		const boundary::Slip other = slip.as_ref().clone();
		CHECK(boundary::slip_number(std::move(slip)) > 0);
		THROWS(slip.as_ref().which(), SNEK_STATUS_MOVED);
		THROWS(bytes.as_mut(), SNEK_STATUS_BORROWED);
		CHECK(SAYS(other.as_ref().get_written_to().value(), "ab"));
	}
	CHECK(bytes.as_mut().size() == 3);
	const boundary::Slip blank = boundary::Slip::new_blank();
	CHECK(!blank.as_ref().get_written_to());
}

// Threads use what borrows while another ends its lender.
static void outlives() {
	for (int n = 0; n < 200; n++) {
		Journal journal = journal_of(1);
		for (uint8_t byte = 2; byte <= 40; byte++) journal.push(byte);
		Bytes bytes = BYTES(boundary, "\4ab").clone();
		boundary::Reader reader = journal.reader();
		const boundary::Slip slip = boundary::slip(bytes);
		std::atomic<bool> go = false;
		const auto runs = [&go](auto body) {
			return std::thread([&go, body = std::move(body)]() mutable {
				while (!go) std::this_thread::yield();
				try {
					body();
				} catch (const snek::error &it) {
					CHECK(it.status() == SNEK_STATUS_OUTLIVED);
				}
			});
		};
		std::vector<std::thread> all;
		all.push_back(runs([&] {
			for (uint8_t byte = 1; byte <= 40; byte++) CHECK(reader.next().value == byte);
			CHECK(!reader.next().some);
		}));
		for (int it = 0; it < 2; it++) {
			all.push_back(runs([&] {
				for (int i = 0; i < 20; i++) {
					const boundary::Slip other = slip.as_ref().clone();
					CHECK(other.as_ref().get_written_to()->size() == 2);
				}
			}));
		}
		all.push_back(runs([journal = std::move(journal), bytes = std::move(bytes)]() mutable {
			const Journal ended = std::move(journal);
			const Bytes gone = std::move(bytes);
		}));
		go = true;
		for (auto &it : all) it.join();
	}
}

static void threads() {
	boundary::Counter counter = boundary::Counter::new_();
	CHECK(counter.as_ref().add(1) == 1);
	// One that isn't `Sync` can go to another thread.
	std::thread([counter = std::move(counter)] { CHECK(counter.as_ref().add(2) == 3); }).join();
}

int main(void) {
	at = "moves", moves();
	at = "misuse", misuse();
	at = "stays", stays();
	at = "lends", lends();
	at = "borrows", borrows();
	at = "alone", alone();
	at = "values", values();
	at = "callbacks", callbacks();
	at = "views", views();
	at = "threads", threads();
	at = "keeps", keeps();
	at = "outlives", outlives();
}
