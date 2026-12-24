// What C may do with handles, borrows and threads that no recorded call does, and what it may not.
//
// `leak` and `double` make a mistake that AddressSanitizer has to see, or a test that passes with it says nothing.

#include "boundary.h"
#include "lent.h"
#include "test.h"

#include <pthread.h>
#include <signal.h>
#include <sys/wait.h>
#include <unistd.h>

#define TEXT(text) view(text, sizeof(text) - 1)
#define FAILS(call, why) \
	do { \
		status = 0; \
		(void)(call); \
		CHECK(status == why); \
		status = 0; \
	} while (0)

// Whether a call aborts, in a process of its own.
#define ABORTS(call) \
	do { \
		fflush(NULL); \
		pid_t child = fork(); \
		CHECK(child >= 0); \
		if (child == 0) { \
			signal(SIGABRT, SIG_DFL); \
			CHECK(freopen("/dev/null", "w", stderr)); \
			(void)(call); \
			_exit(0); \
		} \
		int how; \
		CHECK(waitpid(child, &how, 0) == child); \
		CHECK(WIFSIGNALED(how) && WTERMSIG(how) == SIGABRT); \
	} while (0)

static void moves(void) {
	boundary_Journal *journal = boundary_Journal_new();
	boundary_Journal_push(journal, 7, &status);
	(void)boundary_Journal_finish(journal, &status);
	CHECK(status == 0);
	FAILS(boundary_Journal_bytes(journal, &status), SNEK_STATUS_MOVED);
	FAILS(boundary_Journal_finish(journal, &status), SNEK_STATUS_MOVED);
	CHECK(strlen(boundary_status_message(SNEK_STATUS_MOVED)) > 0);
	boundary_Journal_drop(journal, &status);
	CHECK(status == 0);
	ABORTS(boundary_Journal_push(journal, 7, NULL));
	boundary_Journal_free(journal);

	// A call that is refused takes nothing.
	boundary_Journal *one = boundary_Journal_new();
	boundary_Journal *other = boundary_Journal_new();
	boundary_Reader *reader = boundary_Journal_reader(one, &status);
	FAILS(boundary_Journal_append(one, other, &status), SNEK_STATUS_BORROWED);
	boundary_Journal_push(other, 7, &status);
	CHECK(status == 0);
	boundary_Reader_free(reader);
	boundary_Journal_free(one);
	boundary_Journal_free(other);
}

// A reader keeps its journal borrowed until it drops, and alive even if C frees its handle.
static void holds(void) {
	boundary_Journal *journal = boundary_Journal_new();
	boundary_Journal_push(journal, 7, &status);
	boundary_Journal_push(journal, 8, &status);
	boundary_Reader *reader = boundary_Journal_reader(journal, &status);
	CHECK(status == 0);
	FAILS(boundary_Journal_push(journal, 9, &status), SNEK_STATUS_BORROWED);
	boundary_Journal_push(journal, 9, &status);
	CHECK(strcmp(boundary_status_holder(), "boundary_Journal_reader") == 0);
	status = 0;
	FAILS(boundary_Journal_finish(journal, &status), SNEK_STATUS_BORROWED);
	snek_buf bytes = boundary_Journal_bytes(journal, &status);
	CHECK(same(bytes, TEXT("\7\10")));
	boundary_buf_free(bytes);
	boundary_Reader_drop(reader, &status);
	boundary_Reader_free(reader);
	boundary_Journal_push(journal, 9, &status);
	CHECK(status == 0);

	reader = boundary_Journal_reader(journal, &status);
	boundary_Journal_free(journal);
	boundary_option_u8 next = boundary_Reader_next(reader, &status);
	CHECK(next.some && next.value == 7);
	snek_buf rest = boundary_Reader_rest(reader, &status);
	CHECK(same(rest, TEXT("\10\11")));
	boundary_buf_free(rest);
	boundary_Reader_free(reader);

	// It has a copy of bytes that C lent for the call.
	char text[] = "\6day";
	boundary_Slip *slip = boundary_slip(view(text, 4));
	memset(text, 0, sizeof text);
	boundary_option_tuple_bytes_Stamp written = boundary_Slip_into_written(slip, &status);
	CHECK(written.some && same(written.value._0, TEXT("day")) && written.value._1.day == 6);
	boundary_buf_free(written.value._0);
	boundary_Slip_free(slip);
	boundary_Slip *blank = boundary_Slip_new_blank();
	CHECK(boundary_Slip_which(blank, &status) == 0 && !boundary_Slip_into_written(blank, &status).some);
	boundary_Slip_free(blank);
}

static lent_Page *page;
static lent_Word *word;
static void let_go(void *data) {
	snek_status status = 0;
	// The call has the word, and the word has the page.
	lent_Word_drop(word, &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	status = 0;
	lent_Page_push(page, 1, &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	lent_Page_free(page);
	++*(int *)data;
}
// What borrows from a page that C frees first.
static void lends(void) {
	page = lent_Page_new_ref((snek_bytes_arg){.is_view = true, .view = TEXT("\1\2\3")}, &status);
	lent_Page_push_ref(lent_Page_as_mut(page), 4, &status);
	CHECK(!lent_Page_word(page, 5, &status) && !lent_Page_tail(page, 5, &status) && status == 0);
	// One that wasn't made holds nothing.
	lent_Page_push(page, 5, &status);
	CHECK(status == 0);
	word = lent_Page_word(page, 1, &status);
	lent_Word *other = lent_Word_clone(word, &status);
	int count = 0;
	snek_buf all = lent_Page_bytes(page, &status);
	CHECK(same(all, TEXT("\1\2\3\4\5")));
	lent_buf_free(all);
	CHECK(lent_sum_after(word, let_go, &count, &status) == 14 && status == 0 && count == 1);
	lent_Word_drop(word, &status);
	CHECK(status == 0);
	lent_Word_free(word);
	snek_buf bytes = lent_Word_bytes(other, &status);
	CHECK(same(bytes, TEXT("\2\3\4\5")));
	lent_buf_free(bytes);
	lent_Word_free(other);

	page = lent_Page_new(TEXT("page"));
	lent_Tail *tail = lent_Page_tail(page, 1, &status);
	bytes = lent_Tail_rest(tail, &status);
	CHECK(same(bytes, TEXT("age")));
	lent_buf_free(bytes);
	FAILS(lent_Page_push(page, 1, &status), SNEK_STATUS_BORROWED);
	lent_Page_free(page);
	// It ends the last borrow of the page, after it copied what it returns.
	bytes = lent_Tail_finish(tail, &status);
	CHECK(status == 0 && same(bytes, TEXT("age")));
	lent_buf_free(bytes);
	lent_Tail_free(tail);

	// It ends the borrow, though C still has its handle.
	page = lent_Page_new(TEXT("page"));
	tail = lent_Page_tail(page, 1, &status);
	lent_buf_free(lent_Tail_finish(tail, &status));
	lent_Page_push(page, 1, &status);
	CHECK(status == 0);
	lent_Tail_free(tail);
	tail = lent_Page_tail(page, 1, &status);
	lent_Tail_drop(tail, &status);
	lent_Page_drop(page, &status);
	CHECK(status == 0);
	lent_Tail_free(tail);
	lent_Page_free(page);
}

static void borrows(void) {
	boundary_Journal *journal = boundary_Journal_new();
	boundary_Journal_push(journal, 7, &status);
	snek_bytes_ref bytes = boundary_Journal_bytes_ref(boundary_Journal_as_ref(journal), &status);
	CHECK(bytes.raw.len == 1 && *(const uint8_t *)bytes.raw.ptr == 7);
	CHECK(boundary_hash_ref((snek_bytes_arg){.is_view = false, .loan = bytes}, &status) == boundary_hash(TEXT("\7")));
	CHECK(status == 0);
	boundary_Journal_push(journal, 8, &status);
	FAILS(boundary_ref_bytes(bytes, &status), SNEK_STATUS_OUTLIVED);

	// C writes through this one, and Rust reads it.
	snek_bytes_mut place = boundary_Journal_bytes_mut_ref(boundary_Journal_as_mut(journal), &status);
	CHECK(status == 0);
	((uint8_t *)place.shared.raw.ptr)[1] = 9;
	snek_buf copy = boundary_ref_bytes(place.shared, &status);
	CHECK(same(copy, TEXT("\7\11")));
	boundary_buf_free(copy);
	FAILS(boundary_Journal_push_ref((boundary_Journal_mut){boundary_Journal_as_ref(journal)}, 1, &status), SNEK_STATUS_LENT);
	bytes = boundary_Journal_bytes_ref(boundary_Journal_as_ref(journal), &status);
	boundary_Journal_free(journal);
	FAILS(boundary_ref_bytes(bytes, &status), SNEK_STATUS_OUTLIVED);

	boundary_Column column;
	CHECK(boundary_Column_try_from_u32(3, &column));
	CHECK(boundary_Column_into_u32(&column) == 3);
	boundary_Journal *inside = boundary_Journal_new();
	boundary_Journal_push(inside, 5, &status);
	boundary_Shelf *shelf = boundary_Shelf_from_parts(inside, column, &status);
	CHECK(status == 0);
	boundary_Journal_free(inside);
	boundary_Shelf_into_parts(shelf, &inside, &column, &status);
	CHECK(status == 0);
	copy = boundary_Journal_bytes(inside, &status);
	CHECK(same(copy, TEXT("\5")));
	boundary_buf_free(copy);
	boundary_Journal_free(inside);
	boundary_Shelf_free(shelf);
}

static lent_Tally *tally;
static void nothing(void *data) { ++*(int *)data; }
static void *refused(void *data) {
	snek_status status = 0;
	(void)lent_Tally_add(tally, nothing, data, &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	return NULL;
}
static void beside(void *data) {
	snek_status status = 0;
	(void)refused(data);
	(void)lent_Tally_page_ref(lent_Tally_as_ref(tally), &status);
	CHECK(status == SNEK_STATUS_BORROWED && strstr(lent_status_holder(), "lent_Tally_add"));
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, refused, data) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
	++*(int *)data;
}
// One call at a time uses what isn't `Sync`, on any thread, and lends a part of it that is.
static void alone(void) {
	page = lent_Page_new(TEXT("page"));
	tally = lent_Tally_new(page, &status);
	CHECK(status == 0);
	lent_Page_free(page);
	int count = 0;
	CHECK(lent_Tally_add(tally, beside, &count, &status) == 1 && status == 0 && count == 1);
	CHECK(lent_Tally_add_ref(lent_Tally_as_ref(tally), beside, &count, &status) == 2 && status == 0 && count == 2);

	lent_Page_ref lent = lent_Tally_page_ref(lent_Tally_as_ref(tally), &status);
	CHECK(lent_Tally_add(tally, nothing, &count, &status) == 3);
	snek_bytes_ref bytes = lent_Page_bytes_ref(lent, &status);
	snek_buf copy = lent_ref_bytes(bytes, &status);
	CHECK(status == 0 && same(copy, TEXT("page")));
	lent_buf_free(copy);
	FAILS(lent_Page_push_ref((lent_Page_mut){lent}, 1, &status), SNEK_STATUS_LENT);
	// This one lasts until the next use of the tally, and ends the one before.
	lent_Page_ref renewed = lent_Tally_renewed_ref(lent_Tally_as_mut(tally), &status);
	FAILS(lent_Page_bytes_ref(lent, &status), SNEK_STATUS_OUTLIVED);
	FAILS(lent_ref_bytes(bytes, &status), SNEK_STATUS_OUTLIVED);
	bytes = lent_Page_bytes_ref(renewed, &status);
	CHECK(status == 0 && bytes.raw.len == 0);
	CHECK(lent_Tally_add(tally, nothing, &count, &status) == 4 && status == 0);
	FAILS(lent_Page_bytes_ref(renewed, &status), SNEK_STATUS_OUTLIVED);
	FAILS(lent_ref_bytes(bytes, &status), SNEK_STATUS_OUTLIVED);
	lent = lent_Tally_page_ref(lent_Tally_as_ref(tally), &status);
	lent_Tally_drop(tally, &status);
	CHECK(status == 0);
	FAILS(lent_Page_bytes_ref(lent, &status), SNEK_STATUS_OUTLIVED);
	lent_Tally_free(tally);
	FAILS(lent_Page_bytes_ref(lent, &status), SNEK_STATUS_OUTLIVED);
}

static void buffers(void) {
	snek_buf buf = boundary_buf_copy(TEXT("n\303\251 7"));
	snek_buf clone = boundary_buf_clone(buf);
	snek_str_ref text = boundary_str_as_ref(buf);
	boundary_option_u32 digit = boundary_first_digit_ref((snek_str_arg){.is_view = false, .loan = text}, &status);
	CHECK(status == 0 && digit.some && digit.value == 7);
	snek_bytes_ref bytes = boundary_buf_as_ref(buf);
	boundary_buf_free(buf);
	FAILS(boundary_ref_bytes(bytes, &status), SNEK_STATUS_OUTLIVED);
	CHECK(same(clone, TEXT("n\303\251 7")));
	// Any library frees any other's.
	lent_buf_free(clone);
	ABORTS(boundary_first_digit(TEXT("\377")));
	snek_buf bad = boundary_buf_copy(TEXT("\377"));
	ABORTS(boundary_str_as_ref(bad));
	boundary_buf_free(bad);
}

static void values(void) {
	boundary_Column column;
	CHECK(!boundary_Column_try_from_u32(1000, &column));
	boundary_Code code;
	boundary_NoCode why;
	CHECK(!boundary_Code_try_from_bytes(TEXT("\1\2\3"), &code, &why));
	CHECK(why.tag == BOUNDARY_NOCODE_LENGTH && why.length._0 == 3);
	CHECK(boundary_NoCode_eq(&why, &why));
	shows(boundary_NoCode_debug(&why), boundary_buf_free);
	CHECK(boundary_Code_try_from_bytes_ref((snek_bytes_arg){.is_view = true, .view = TEXT("\2\11")}, &code, &why, &status));
	CHECK(!boundary_Code_try_from_array_u8_2((boundary_array_u8_2){{9, 2}}, &code, &why));
	CHECK(why.tag == BOUNDARY_NOCODE_ORDER && why.order.low == 9 && why.order.high == 2);
	CHECK(boundary_Code_try_from_array_u8_2((boundary_array_u8_2){{2, 9}}, &code, &why));
	uint8_t low, gap;
	boundary_Code_into_tuple_u8_u8(&code, &low, &gap);
	CHECK(low == 2 && gap == 7);
	// The numbers that Rattle's source gives them.
	CHECK(BOUNDARY_REFUSED_SHORT == 3 && BOUNDARY_REFUSED_UNKNOWN == 7);
	boundary_Refused none = (boundary_Refused)4;
	ABORTS(boundary_Refused_eq(&none, &none));

	boundary_Event *event = boundary_Event_new_data(TEXT("ab"));
	CHECK(boundary_Event_which(event, &status) == 1);
	CHECK(boundary_Event_which_ref(boundary_Event_as_ref(event), &status) == 1);
	boundary_Event_drop(event, &status);
	FAILS(boundary_Event_which(event, &status), SNEK_STATUS_MOVED);
	boundary_Event_free(event);
	event = boundary_Event_new_data(TEXT("ab"));
	// It isn't that variant, and is gone.
	CHECK(!boundary_Event_into_noted(event, &status).some && status == 0);
	FAILS(boundary_Event_which(event, &status), SNEK_STATUS_MOVED);
	boundary_Event_free(event);
}

// What C makes of parts, and takes apart again.
static void parts(void) {
	boundary_Journal *journal = boundary_Journal_new();
	boundary_Signal signal = {.tag = BOUNDARY_SIGNAL_LEVEL, .level = {2}};
	boundary_Event *event = boundary_Event_new_noted(journal, signal, &status);
	CHECK(status == 0);
	boundary_Journal_free(journal);
	boundary_option_tuple_Journal_Signal noted = boundary_Event_into_noted(event, &status);
	CHECK(noted.some && noted.value._1.tag == BOUNDARY_SIGNAL_LEVEL && noted.value._1.level._0 == 2);
	boundary_Journal_free(noted.value._0);
	boundary_Event_free(event);
	event = boundary_Event_new_data(TEXT("ab"));
	snek_buf data = boundary_Event_into_data(event, &status);
	CHECK(same(data, TEXT("ab")));
	boundary_buf_free(data);
	boundary_Event_free(event);

	boundary_Slip *slip = boundary_Slip_new_written(TEXT("here"), (boundary_Stamp){true, 4});
	CHECK(boundary_slip_number(slip, &status) == boundary_hash(TEXT("here")) * 31 + 5);
	boundary_Slip_free(slip);

	// It has copies of them, so they can go first.
	const lent_Mark *marks[] = {lent_Mark_new(3), lent_Mark_new(4)};
	lent_Marks *all = lent_Marks_of((lent_vec_Mark){.ptr = (void *)marks, .len = 2}, &status);
	lent_Mark *mark = lent_Mark_clone(marks[0], &status);
	lent_Mark_free((lent_Mark *)marks[0]);
	lent_Mark_free((lent_Mark *)marks[1]);
	CHECK(lent_Marks_sum(all, &status) == 7 && status == 0);
	// The array is C's own, so this frees nothing.
	lent_vec_Mark_free((lent_vec_Mark){.ptr = (void *)marks, .len = 2});
	lent_Marks_drop(all, &status);
	FAILS(lent_Marks_sum(all, &status), SNEK_STATUS_MOVED);
	lent_Marks_free(all);
	lent_Mark_free(mark);
}

// One that isn't `Sync` can go to another thread.
static void *elsewhere(void *counter) {
	snek_status status = 0;
	CHECK(boundary_Counter_add(counter, 2, &status) == 3 && status == 0);
	boundary_Counter_free(counter);
	return NULL;
}
static void threads(void) {
	boundary_Counter *counter = boundary_Counter_new();
	CHECK(boundary_Counter_add(counter, 1, &status) == 1);
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, elsewhere, counter) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
}

int main(int argc, char **argv) {
	const char *mode = argc == 2 ? argv[1] : "";
	at = mode;
	if (strcmp(mode, "leak") == 0) {
		CHECK(boundary_Journal_new());
	} else if (strcmp(mode, "double") == 0) {
		snek_buf buf = boundary_buf_copy(TEXT("freed twice"));
		boundary_buf_free(buf);
		boundary_buf_free(buf);
	} else if (strcmp(mode, "double-handle") == 0) {
		boundary_Journal *journal = boundary_Journal_new();
		boundary_Journal_free(journal);
		boundary_Journal_free(journal);
	} else {
		LIBRARY(lent);
		CHECK(lent_contract() == LENT_CONTRACT && lent_std_abi() == SNEK_STD_ABI);
		at = "moves", moves();
		at = "holds", holds();
		at = "lends", lends();
		at = "borrows", borrows();
		at = "alone", alone();
		at = "buffers", buffers();
		at = "values", values();
		at = "parts", parts();
		at = "threads", threads();
	}
	return 0;
}
