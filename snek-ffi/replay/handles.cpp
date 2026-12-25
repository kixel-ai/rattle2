// What C++ may do with objects, borrows and threads that no recorded call does, and what it may not. That the C functions check
// each call, handles.c tests.
//
// `leak`, `double` and `double-moved` make a mistake that AddressSanitizer has to see, or a test that passes with it says nothing.

#include "boundary.hpp"
#include "lent.hpp"
#include "test.h"

#include <array>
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

static Journal journal_of(uint8_t byte) {
	Journal journal = Journal::new_();
	journal.push(byte);
	return journal;
}

static void moves() {
	Journal journal = journal_of(7);
	(void)std::move(journal).finish();
	THROWS(journal.as_ref().bytes(), SNEK_STATUS_MOVED);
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
		boundary::Reader reader = one.reader();
		THROWS(one.append(std::move(other)), SNEK_STATUS_BORROWED);
		THROWS(std::move(one).finish(), SNEK_STATUS_BORROWED);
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
	THROWS(event.as_ref().which(), SNEK_STATUS_MOVED);

	// Either may be missing.
	Journal seven = journal_of(7);
	CHECK(boundary::joined(std::nullopt, std::nullopt).as_ref().bytes().len == 0);
	CHECK(SAYS(boundary::joined(journal_of(6), seven.as_ref()).as_ref().bytes(), "\6\7"));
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
	CHECK(allocations == 0 && view.ptr == own.data());
	String name = view.clone();
	CHECK(allocations == 2 && larges == 1);
	Bytes body = Bytes::view({(const uint8_t *)own.data(), LARGE}).clone();
	boundary::Vec_u32 levels = boundary::Vec_u32::view(numbers).clone();
	CHECK(allocations == 6 && larges == 3);
	const void *const at_name = name.as_ref().ptr, *const at_body = body.as_ref().ptr, *const at_levels = levels.as_ref().ptr;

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
	COSTS(0, CHECK(lent.get_name().ptr == at_name && lent.get_body().ptr == at_body));
	COSTS(0, CHECK(lent.get_kind().get_levels_levels().value().ptr == at_levels));
	COSTS(3, auto [name_out, body_out, kind_out] = std::move(*message).into_parts();
		name = std::move(name_out), body = std::move(body_out), kind = std::move(kind_out));
	CHECK(name.as_ref().ptr == at_name && body.as_ref().ptr == at_body);
	COSTS(1, levels = std::get<0>(std::move(*kind).into_levels().value()));
	const boundary::Vec_u32_ref all = levels.as_ref();
	CHECK(all.ptr == at_levels && all.len == LARGE && all.ptr[LARGE - 1] == LARGE - 1);
	count_allocations(SIZE_MAX);
}

// A reader keeps its journal borrowed until it drops, and alive even if C++ drops that first.
static void holds() {
	std::optional<Journal> journal = journal_of(7);
	journal->push(8);
	std::optional<boundary::Reader> reader = journal->reader();
	try {
		journal->push(9);
		CHECK(!"it was refused");
	} catch (const snek::error &it) {
		const std::string_view what = it.what();
		CHECK(it.status() == SNEK_STATUS_BORROWED);
		CHECK(what.starts_with("boundary::Journal::push: ") && what.ends_with(", held by boundary_Journal_reader"));
	}
	CHECK(SAYS(journal->as_ref().bytes(), "\7\10"));
	reader.reset();
	journal->push(9);
	reader = journal->reader();
	journal.reset();
	const boundary_option_u8 next = reader->next();
	CHECK(next.some && next.value == 7);
	const Bytes_ref rest = reader->as_ref().rest();
	CHECK(SAYS(rest, "\10\11"));
	reader.reset();
	THROWS(boundary::hash(rest), SNEK_STATUS_OUTLIVED);
}

// What borrows from a page that C++ drops first, and from a list.
static void lends() {
	std::optional<lent::Page> page = lent::Page::new_(BYTES(lent, "\1\2\3"));
	page->push(4);
	CHECK(!page->tail(5) && SAYS(page->as_ref().bytes(), "\1\2\3\4"));
	page->push(5);
	std::optional<lent::Tail> tail = page->tail(1);
	const lent::Tail other = tail->as_ref().clone();
	int count = 0;
	CHECK(lent::sum_after(std::move(*tail), [&] {
		// The call has the tail, and the tail has the page.
		THROWS(tail->as_ref().rest(), SNEK_STATUS_MOVED);
		THROWS(page->push(1), SNEK_STATUS_BORROWED);
		page.reset();
		count++;
	}) == 14 && count == 1);
	tail.reset();
	CHECK(SAYS(other.as_ref().rest(), "\2\3\4\5"));

	lent::Vec_Mark marks = lent::Vec_Mark::new_(1);
	marks.push(lent::Mark_new(3)), marks.push(lent::Mark_new(4));
	const lent::Marks all = lent::Marks::of(marks);
	THROWS(marks.push(lent::Mark_new(5)), SNEK_STATUS_BORROWED);
	CHECK(all.as_ref().sum() == 7 && marks.as_ref().len == 2);
	lent::Bytes bytes = lent::Bytes::zeroed(2);
	bytes.as_mut().ptr[0] = 1;
	CHECK(SAYS(bytes.as_ref(), "\1\0"));
	uint8_t own[2] = {1, 2};
	CHECK(lent::Bytes::view_mut(own).ptr == own);
}

static void borrows() {
	std::optional<Journal> journal = journal_of(7);
	Bytes_ref bytes = journal->as_ref().bytes();
	CHECK(SAYS(bytes, "\7") && boundary::hash(bytes) == boundary::hash(BYTES(boundary, "\7")));
	journal->push(8);
	THROWS(boundary::hash(bytes), SNEK_STATUS_OUTLIVED);

	// C++ writes through this one, and Rust reads it, until something else uses the journal.
	boundary::Bytes_mut place = journal->bytes_mut();
	place.ptr[1] = 9;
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
	CHECK(tally->as_ref().add(nothing) == 2 && SAYS(page.bytes(), "page"));
	const lent::Page_ref renewed = tally->renewed();
	THROWS(page.bytes(), SNEK_STATUS_OUTLIVED);
	CHECK(renewed.bytes().len == 0);
	tally.reset();
	THROWS(renewed.bytes(), SNEK_STATUS_OUTLIVED);
}

static void values() {
	CHECK(!boundary::Column_try_from_u32(1000));
	auto refused = boundary::Code_try_from_bytes(BYTES(boundary, "\1\2\3"));
	CHECK(!refused && refused.error().tag == BOUNDARY_NOCODE_LENGTH && refused.error().length._0 == 3);
	const boundary_Code code = boundary::Code_try_from_array_u8_2({{2, 9}}).value();
	CHECK(boundary::Code_into_tuple_u8_u8(code)._1 == 7);

	// Equal values are one in a set, of what Rust owns as of plain ones.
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
	CHECK(kept->as_ref().len > 0 && given.as_ref().len > 0);

	fflush(nullptr);
	const pid_t child = fork();
	CHECK(child >= 0);
	if (child == 0) {
		std::signal(SIGABRT, SIG_DFL);
		CHECK(freopen("/dev/null", "w", stderr));
		(void)boundary::count_if(BYTES(boundary, "\1"), [](uint8_t) -> bool { throw std::runtime_error("no"); });
		_exit(0);
	}
	int how;
	CHECK(waitpid(child, &how, 0) == child);
	CHECK(WIFSIGNALED(how) && WTERMSIG(how) == SIGABRT);
}

static void threads() {
	boundary::Counter counter = boundary::Counter::new_();
	CHECK(counter.as_ref().add(1) == 1);
	// One that isn't `Sync` can go to another thread.
	std::thread([counter = std::move(counter)] { CHECK(counter.as_ref().add(2) == 3); }).join();
}

int main(int argc, char **argv) {
	const std::string_view mode = argc == 2 ? argv[1] : "";
	if (mode == "leak") {
		CHECK(Journal::new_().c_release());
	} else if (mode == "double") {
		const Journal journal = Journal::new_();
		(void)Journal(journal.c_raw());
	} else if (mode == "double-moved") {
		Bytes bytes = Bytes::zeroed(2);
		(void)boundary::Event::new_data(std::move(bytes));
		(void)Bytes(bytes.c_raw());
	} else {
		at = "moves", moves();
		at = "stays", stays();
		at = "holds", holds();
		at = "lends", lends();
		at = "borrows", borrows();
		at = "alone", alone();
		at = "values", values();
		at = "callbacks", callbacks();
		at = "threads", threads();
	}
}
