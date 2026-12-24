// What C++ may do with objects, borrows and threads that no recorded call does, and what it may not.
//
// `leak`, `double` and `double-handle` make a mistake that AddressSanitizer has to see, or a test that passes with it says nothing.

#include "boundary.hpp"
#include "lent.hpp"
#include "test.hpp"

#include <csignal>
#include <limits>
#include <sys/wait.h>
#include <thread>
#include <unistd.h>

using namespace std::literals;
using boundary::Journal;

#define THROWS(call, why) \
	do { \
		snek_status status = 0; \
		try { \
			(void)(call); \
		} catch (const snek::error &it) { \
			status = it.status(); \
			CHECK(std::strlen(it.what()) > 0); \
		} \
		CHECK(status == why); \
	} while (0)

// Whether a call aborts, in a process of its own.
static void aborts(auto call) {
	std::fflush(nullptr);
	pid_t child = fork();
	CHECK(child >= 0);
	if (child == 0) {
		std::signal(SIGABRT, SIG_DFL);
		CHECK(std::freopen("/dev/null", "w", stderr));
		call();
		_exit(0);
	}
	int how;
	CHECK(waitpid(child, &how, 0) == child);
	CHECK(WIFSIGNALED(how) && WTERMSIG(how) == SIGABRT);
}

// An object moves and never copies, a borrow copies, and neither borrow outlives a temporary.
static_assert(std::is_nothrow_move_constructible_v<Journal> && !std::is_copy_constructible_v<Journal>);
static_assert(std::is_trivially_copyable_v<snek::ref<Journal>> && std::is_trivially_copyable_v<snek::ref_mut<Journal>>);
static_assert(std::is_convertible_v<Journal &, snek::ref_mut<Journal>> && !std::is_convertible_v<const Journal &, snek::ref_mut<Journal>>);
static_assert(!std::is_convertible_v<Journal, snek::ref<Journal>> && !std::is_convertible_v<Journal, snek::ref_mut<Journal>>);
static_assert(std::is_convertible_v<snek::ref_mut<Journal>, snek::ref<Journal>> && !std::is_convertible_v<snek::ref<Journal>, snek::ref_mut<Journal>>);
// The numbers that Rattle's source gives them.
static_assert(int(boundary::Refused::Short) == 3 && int(boundary::Refused::Unknown) == 7);

static bool is(const snek::bytes &one, std::string_view other) {
	return same(one, bytes(other.data(), other.size()));
}

static void moves() {
	Journal journal = Journal::new_();
	journal.push(7);
	CHECK(std::move(journal).finish() == [] {
		Journal it = Journal::new_();
		it.push(7);
		return std::move(it).finish();
	}());
	THROWS(journal.bytes(), SNEK_STATUS_MOVED);
	THROWS(std::move(journal).finish(), SNEK_STATUS_MOVED);
	// There is nothing left to drop.
	journal.drop();
	Journal next = std::move(journal);
	THROWS(next.bytes(), SNEK_STATUS_MOVED);
	THROWS(journal.as_ref(), SNEK_STATUS_MOVED);
	THROWS(journal.drop(), SNEK_STATUS_MOVED);
	journal = Journal::new_();
	journal.push(1);

	// A borrow of a value that is gone finds that out, however it went.
	snek::ref<Journal> borrow = journal;
	journal.drop();
	THROWS(borrow.bytes(), SNEK_STATUS_MOVED);
	journal = Journal::new_();
	borrow = journal;
	(void)std::move(journal).finish();
	THROWS(borrow.bytes(), SNEK_STATUS_MOVED);
	journal = Journal::new_();
	borrow = journal;
	next = Journal::new_();
	next.append(std::move(journal));
	THROWS(borrow.bytes(), SNEK_STATUS_MOVED);

	// A call that is refused takes nothing.
	Journal one = Journal::new_(), other = Journal::new_();
	{
		boundary::Reader reader = one.reader();
		THROWS(one.append(std::move(other)), SNEK_STATUS_BORROWED);
		other.push(7);
		THROWS(std::move(one).finish(), SNEK_STATUS_BORROWED);
		THROWS(one.drop(), SNEK_STATUS_BORROWED);
	}
	one.append(std::move(other));
	CHECK(is(one.bytes(), "\7"));
	THROWS(other.bytes(), SNEK_STATUS_MOVED);
	one.drop();
	THROWS(one.bytes(), SNEK_STATUS_MOVED);
}

// A reader keeps its journal borrowed until it drops, and alive even if C++ drops that first.
static void holds() {
	std::optional<Journal> journal = Journal::new_();
	journal->push(7);
	journal->push(8);
	std::optional<boundary::Reader> reader = journal->reader();
	try {
		journal->push(9);
		CHECK(!"it was refused");
	} catch (const snek::error &it) {
		std::string_view what = it.what();
		CHECK(it.status() == SNEK_STATUS_BORROWED);
		CHECK(what.starts_with("boundary::Journal::push: ") && what.ends_with(", held by boundary_Journal_reader"));
	}
	CHECK(is(journal->bytes(), "\7\10"));
	reader->drop();
	journal->push(9);
	reader = journal->reader();
	journal.reset();
	CHECK(reader->next() == 7);
	CHECK(is(reader->rest(), "\10\11"));

	// It has a copy of bytes that C++ lent for the call.
	std::string text = "\6day";
	boundary::Slip slip = boundary::slip(bytes(text.data(), text.size()));
	text.assign(4, '\0');
	auto written = slip.into_written();
	CHECK(written && is(std::get<0>(*written), "day") && std::get<1>(*written).day == 6);
	boundary::Slip blank = boundary::Slip::new_blank();
	CHECK(blank.which() == 0 && !blank.into_written() && !(blank == slip));
}

// What borrows from a page that C++ drops first.
static void lends() {
	std::optional<lent::Page> page = lent::Page::new_(bytes("\1\2\3", 3));
	page->as_mut().push(4);
	CHECK(page->as_ref().raw().raw.ptr == page->as_mut().raw().shared.raw.ptr);
	CHECK(!page->word(5) && !page->tail(5));
	page->push(5);
	CHECK(is(page->bytes(), "\1\2\3\4\5"));
	std::optional<lent::Word> word = page->word(1);
	lent::Word other = word->clone();
	int count = 0;
	CHECK(lent::sum_after(*word, [&] {
		// The call has the word, and the word has the page.
		THROWS(word->drop(), SNEK_STATUS_BORROWED);
		THROWS(page->push(1), SNEK_STATUS_BORROWED);
		page.reset();
		count++;
	}) == 14);
	CHECK(count == 1);
	word->drop();
	CHECK(is(other.bytes(), "\2\3\4\5"));

	page = lent::Page::new_(lent::buf_as_ref(lent::buf_copy(bytes("page", 4))));
	std::optional<lent::Tail> tail = page->tail(1);
	CHECK(is(tail->rest(), "age"));
	THROWS(page->push(1), SNEK_STATUS_BORROWED);
	page.reset();
	// It ends the last borrow of the page, after it copied what it returns.
	CHECK(is(std::move(*tail).finish(), "age"));

	// Each of these ends the borrow, though C++ still has the object.
	page = lent::Page::new_(bytes("page", 4));
	tail = page->tail(1);
	(void)std::move(*tail).finish();
	page->push(1);
	std::optional<lent::Tail> next = page->tail(1);
	next->drop();
	page->drop();
}

static void borrows() {
	std::optional<Journal> journal = Journal::new_();
	journal->push(7);
	snek::ref<snek::bytes> all = journal->as_ref().bytes();
	CHECK(all.size() == 1 && all.unchecked()[0] == 7);
	CHECK(boundary::hash(all) == boundary::hash(bytes("\7", 1)));
	journal->push(8);
	THROWS(boundary::ref_bytes(all), SNEK_STATUS_OUTLIVED);
	THROWS(boundary::hash(all), SNEK_STATUS_OUTLIVED);
	// Rust has the first buffer even so, and frees it.
	snek::bytes first = boundary::buf_copy(bytes("first", 5));
	THROWS(boundary::extended(std::move(first), all), SNEK_STATUS_OUTLIVED);
	CHECK(first.empty());

	// C++ writes through this one, and Rust reads it.
	snek::ref_mut<snek::bytes> place = journal->as_mut().bytes_mut();
	place.unchecked()[1] = 9;
	CHECK(is(boundary::ref_bytes(place), "\7\11"));
	CHECK(place.raw().shared.raw.ptr == place.unchecked().data());
	// A `&` isn't a `&mut`, even if C++ says so.
	snek::ref_mut<Journal> shared(boundary_Journal_mut{journal->as_ref().raw()});
	THROWS(shared.push(1), SNEK_STATUS_LENT);
	all = journal->as_ref().bytes();
	journal.reset();
	THROWS(boundary::ref_bytes(all), SNEK_STATUS_OUTLIVED);

	boundary::Column column = boundary::Column::try_from_u32(3).value();
	CHECK(column.into_u32() == 3);
	Journal five = Journal::new_();
	five.push(5);
	auto [inside, same_column] = boundary::Shelf::from_parts(std::move(five), column).into_parts();
	CHECK(is(inside.bytes(), "\5") && same_column.into_u32() == 3);

	// Which overload a call takes says whether it copies.
	boundary::Bag bag = boundary::bag();
	CHECK(boundary::put(bag, bytes("thing", 5)) == 1);
	snek::bytes copy = boundary::last(bag).value();
	snek::ref<snek::bytes> last = boundary::last(bag.as_ref()).value();
	CHECK(is(copy, "thing") && last.unchecked().data() != copy.view().data());
	// These bytes are in the bag that it changes.
	THROWS(boundary::put(bag, last), SNEK_STATUS_EXCLUSIVE);
	CHECK(boundary::put(bag, copy) == 2);
	THROWS(boundary::ref_bytes(last), SNEK_STATUS_OUTLIVED);
}

// One call at a time uses what isn't `Sync`, on any thread, and lends a part of it that is.
static void alone() {
	std::optional<lent::Tally> tally = lent::Tally::new_(lent::Page::new_(bytes("page", 4)));
	const auto nothing = [] {};
	const auto beside = [&] {
		THROWS(tally->add(nothing), SNEK_STATUS_BORROWED);
		std::thread([&] { THROWS(tally->add(nothing), SNEK_STATUS_BORROWED); }).join();
	};
	CHECK(tally->add(beside) == 1 && tally->as_ref().add(beside) == 2);
	snek::ref<lent::Page> page = tally->page();
	CHECK(tally->add(nothing) == 3 && is(lent::ref_bytes(page.bytes()), "page"));
	// This one lasts until the next use of the tally, and ends the one before.
	snek::ref<lent::Page> renewed = tally->renewed();
	THROWS(page.bytes(), SNEK_STATUS_OUTLIVED);
	CHECK(lent::ref_bytes(renewed.bytes()).empty());
	page = tally->page();
	THROWS(renewed.bytes(), SNEK_STATUS_OUTLIVED);
	CHECK(lent::ref_bytes(page.bytes()).empty());
	renewed = tally->as_mut().renewed();
	page = tally->as_ref().page();
	THROWS(renewed.bytes(), SNEK_STATUS_OUTLIVED);
	tally->drop();
	THROWS(page.bytes(), SNEK_STATUS_OUTLIVED);
}

static void buffers() {
	std::optional<snek::text> buf = boundary::buf_copy("n\303\251 7"sv);
	// Rust's buffer has one allocation, and C++'s copies its own.
	snek::text clone = *buf, own = "n\303\251 7"sv, other = own;
	CHECK(clone.view().data() == buf->view().data() && other.view().data() != own.view().data());
	CHECK(clone == own && other == own && !(snek::text() == own) && snek::text() == snek::text(""sv));
	snek::ref<snek::text> text = boundary::str_as_ref(*buf);
	CHECK(boundary::first_digit(text) == 7 && boundary::first_digit("7"sv) == 7);
	CHECK(boundary::ref_bytes(text) == own && text.unchecked() == own.view());
	buf.reset();
	THROWS(boundary::ref_bytes(text), SNEK_STATUS_OUTLIVED);
	// Any library frees any other's.
	CHECK(boundary::hash(lent::buf_copy(bytes("other", 5)).view()) == boundary::hash(bytes("other", 5)));

	// A null view is as empty as any.
	CHECK(boundary::hash(std::span<const uint8_t>()) == boundary::hash(bytes("", 0)));
	CHECK(!boundary::first_digit(std::string_view()));
	CHECK(boundary::Event::new_data(snek::bytes()).which() == 1);

	// What a call keeps: a view and a buffer of C++'s are copied, and one of Rust's moves in.
	snek::bytes rust = boundary::buf_copy(bytes("ab", 2)), cpp = bytes("ab", 2);
	const uint8_t *at_first = rust.view().data();
	auto kept = [](boundary::Event event) { return std::move(event).into_data().value(); };
	CHECK(kept(boundary::Event::new_data(std::move(rust))).view().data() == at_first && rust.empty());
	CHECK(is(kept(boundary::Event::new_data(std::move(cpp))), "ab"));
	CHECK(is(kept(boundary::Event::new_data(bytes("ab", 2))), "ab"));
	CHECK(is(boundary::extended(boundary::buf_copy(bytes("ab", 2)), bytes("c", 1)), "abc"));

	aborts([] { (void)boundary::first_digit("\377"sv); });
	snek::text bad = "\377"sv;
	aborts([&] { (void)boundary::str_as_ref(bad); });
	aborts([&] { (void)boundary::buf_as_ref(cpp); });
}

static void values() {
	CHECK(!boundary::Column::try_from_u32(1000));
	auto refused = boundary::Code::try_from_bytes(bytes("\1\2\3", 3));
	CHECK(!refused && std::get<boundary::NoCode_Length>(refused.error())._0 == 3);
	CHECK(refused.error() == refused.error() && !refused.error().debug().empty());
	refused = boundary::Code::try_from_array_u8_2({9, 2});
	const auto &order = std::get<boundary::NoCode_Order>(refused.error());
	CHECK(order.low == 9 && order.high == 2);
	boundary::Code code = boundary::Code::try_from_array_u8_2({2, 9}).value();
	CHECK(code.into_tuple_u8_u8() == std::tuple(2, 7) && code.gap() == 7);
	CHECK(boundary::Refused_debug(boundary::Refused::Short) == snek::text("Short"sv));
	aborts([] { (void)boundary::Refused_debug(static_cast<boundary::Refused>(4)); });

	boundary::Event event = boundary::Event::new_data(bytes("ab", 2));
	CHECK(event.which() == 1 && event.as_ref().which() == 1);
	CHECK(event.as_mut().raw().shared.raw.ptr == event.as_ref().raw().raw.ptr);
	// It isn't that variant, and is gone.
	CHECK(!std::move(event).into_noted());
	THROWS(event.which(), SNEK_STATUS_MOVED);
	event = boundary::Event::new_closed();
	event.drop();
	THROWS(event.as_ref().which(), SNEK_STATUS_MOVED);

	CHECK((snek::u128{1, 2} == snek::u128{1, 2}) && !(snek::i128{1, -2} == snek::i128{1, 2}));
	auto wide = boundary::Wide{1, {std::numeric_limits<uint64_t>::max(), 0}};
	auto same_wide = wide;
	wide.grow();
	CHECK(!(wide == same_wide));
}

// What C++ makes of parts, and takes apart again.
static void parts() {
	boundary::Signal signal = boundary::Signal_Level{2};
	auto noted = boundary::Event::new_noted(Journal::new_(), signal);
	auto [journal, same_signal] = std::move(noted).into_noted().value();
	CHECK(journal.bytes().empty() && std::get<boundary::Signal_Level>(same_signal)._0 == 2);

	boundary::Slip slip = boundary::Slip::new_written(bytes("here", 4), {true, 4});
	CHECK(boundary::slip_number(slip) == boundary::hash(bytes("here", 4)) * 31 + 5);

	// It has copies of them, so they can go first.
	std::optional<std::vector<lent::Mark>> marks = list<lent::Mark>(lent::Mark::new_(3), lent::Mark::new_(4));
	lent::Marks all = lent::Marks::of(*marks);
	lent::Mark mark = marks->at(0).clone();
	marks.reset();
	CHECK(all.sum() == 7);
	all.drop();
	THROWS(all.sum(), SNEK_STATUS_MOVED);

	// Either may be missing.
	Journal seven = Journal::new_();
	seven.push(7);
	CHECK(boundary::joined(std::nullopt, nullptr).bytes().empty());
	std::optional<Journal> first = Journal::new_();
	first->push(6);
	CHECK(is(boundary::joined(std::move(first), &seven).bytes(), "\6\7"));
	// A list moves its objects only if the call goes through.
	auto shelf = [] { return boundary::Shelf::from_parts(Journal::new_(), boundary::Column::try_from_u32(3).value()); };
	auto shelves = list<boundary::Shelf>(shelf(), shelf());
	shelves[0].drop();
	shelves[0] = shelf();
	(void)std::move(shelves[1]).into_parts();
	THROWS(boundary::last_shelf(std::move(shelves)), SNEK_STATUS_MOVED);
	CHECK(shelves.size() == 2);
	shelves[1] = shelf();
	CHECK(boundary::last_shelf(std::move(shelves)));
	THROWS(shelves[0].drop(), 0);
	THROWS(boundary::last_shelf(std::move(shelves)), SNEK_STATUS_MOVED);
}

static void callbacks() {
	int calls = 0;
	const auto is_even = [&](uint8_t it) { return ++calls, it % 2 == 0; };
	CHECK(boundary::count_if(bytes("\1\2\4", 3), is_even) == 2 && calls == 3);
	// It gets its bytes for good, and may keep them.
	snek::bytes kept;
	snek::bytes given = boundary::piped(bytes("ab", 2), [&](snek::bytes it) {
		kept = it;
		return it;
	});
	CHECK(!kept.empty() && !given.empty());
	aborts([] { (void)boundary::count_if(bytes("\1", 1), [](uint8_t) -> bool { throw std::runtime_error("no"); }); });
}

static void threads() {
	boundary::Counter counter = boundary::Counter::new_();
	CHECK(counter.add(1) == 1);
	// One that isn't `Sync` can go to another thread.
	std::thread([counter = std::move(counter)] { CHECK(counter.add(2) == 3); }).join();
}

int main(int argc, char **argv) {
	std::string_view mode = argc == 2 ? argv[1] : "";
	return run([&] {
		if (mode == "leak") {
			(void)new Journal(Journal::new_());
		} else if (mode == "double") {
			snek::bytes buf = boundary::buf_copy(bytes("freed twice", 11));
			(void)snek::bytes::adopt(buf.raw());
		} else if (mode == "double-handle") {
			Journal journal = Journal::new_();
			(void)Journal(journal.raw());
		} else {
			LIBRARY(lent);
			at = "moves", moves();
			at = "holds", holds();
			at = "lends", lends();
			at = "borrows", borrows();
			at = "alone", alone();
			at = "buffers", buffers();
			at = "values", values();
			at = "parts", parts();
			at = "callbacks", callbacks();
			at = "threads", threads();
		}
	});
}
