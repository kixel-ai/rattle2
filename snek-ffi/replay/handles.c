// What C may do with handles, borrows and threads that no recorded call does, and what it may not.

#include "boundary.h"
#include "lent.h"
#include "test.h"

#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdatomic.h>
#include <sys/wait.h>
#include <unistd.h>

#define BYTES(library, text) library##_Bytes_view((const uint8_t *)text, sizeof(text) - 1)
#define SAYS(borrow, text) SAME(borrow, text, sizeof(text) - 1)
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

static boundary_Journal *journal_of(uint8_t byte) {
	boundary_Journal *journal = boundary_Journal_new();
	boundary_Journal_push(journal, byte, &status);
	CHECK(status == 0);
	return journal;
}

static void moves(void) {
	boundary_Journal *journal = journal_of(7);
	(void)boundary_Journal_finish(journal, &status);
	CHECK(status == 0);
	FAILS(boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status), SNEK_STATUS_MOVED);
	FAILS(boundary_Journal_finish(journal, &status), SNEK_STATUS_MOVED);
	FAILS(boundary_Journal_push(journal, 7, &status), SNEK_STATUS_MOVED);
	CHECK(strlen(boundary_status_message(SNEK_STATUS_MOVED)) > 0);
	ABORTS(boundary_Journal_push(journal, 7, NULL));
	ABORTS(boundary_Journal_push(NULL, 7, &status));
	boundary_Journal_free(journal);
	boundary_Journal_free(NULL);

	// A call that is refused takes nothing.
	boundary_Journal *one = boundary_Journal_new(), *other = boundary_Journal_new();
	boundary_Bytes_ref none = boundary_Journal_bytes(boundary_Journal_as_ref(one), &status);
	boundary_hold_room held;
	boundary_hold(none.node, none.epoch, false, &status, &held);
	CHECK(status == 0);
	FAILS(boundary_Journal_append(one, other, &status), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_append(other, other, &status), SNEK_STATUS_BORROWED);
	boundary_Journal_push(other, 7, &status);
	CHECK(status == 0);
	boundary_release(none.node, none.epoch, false, &held);
	boundary_Journal_free(one);
	boundary_Journal_free(other);

	// Bytes, text and lists move as any other does.
	boundary_Bytes *bytes = boundary_Bytes_clone(BYTES(boundary, "ab"), &status);
	boundary_Bytes_ref lent = boundary_Bytes_as_ref(bytes, &status);
	boundary_Event *event = boundary_Event_new_data(bytes, &status);
	CHECK(status == 0);
	FAILS(boundary_Bytes_as_ref(bytes, &status), SNEK_STATUS_MOVED);
	FAILS(boundary_Event_new_data(bytes, &status), SNEK_STATUS_MOVED);
	FAILS(boundary_hash(lent, &status), SNEK_STATUS_OUTLIVED);
	boundary_Bytes_free(bytes);
	// It isn't that variant, and stays.
	boundary_Journal *journal_out;
	boundary_Signal signal;
	CHECK(!boundary_Event_into_noted(event, &journal_out, &signal, &status) && status == 0);
	CHECK(boundary_Event_which(boundary_Event_as_ref(event), &status) == BOUNDARY_EVENT_KIND_DATA);
	bytes = boundary_Event_into_data(event, &status);
	CHECK(status == 0 && SAYS(boundary_Bytes_as_ref(bytes, &status), "ab"));
	FAILS(boundary_Event_which(boundary_Event_as_ref(event), &status), SNEK_STATUS_MOVED);
	boundary_Event_free(event);
	boundary_Bytes_free(bytes);
}

#define LARGE 50021
#define COSTS(count, call) \
	do { \
		allocations = larges = 0; \
		call; \
		CHECK(status == 0 && allocations == (count) && larges == 0); \
	} while (0)
// What goes from one call into another stays where it is, and costs one handle, as the header says.
static void stays(void) {
	char *own = malloc(LARGE);
	uint32_t *numbers = malloc(LARGE * sizeof *numbers);
	CHECK(own && numbers);
	memset(own, 'x', LARGE);
	for (uint32_t n = 0; n < LARGE; n++) numbers[n] = n;
	boundary_String_ref view;
	CHECK(boundary_String_view(own, LARGE, &view));
	// Handles share what tells that a borrow has ended. Enough of them are ready after this.
	boundary_Journal *ready[64];
	for (int n = 0; n < 64; n++) ready[n] = boundary_Journal_new();
	for (int n = 0; n < 64; n++) boundary_Journal_free(ready[n]);
	count_allocations(LARGE);

	boundary_String *name = boundary_String_clone(view, &status);
	CHECK(status == 0 && allocations == 2 && larges == 1);
	boundary_Bytes *body = boundary_Bytes_clone(boundary_Bytes_view((uint8_t *)own, LARGE), &status);
	boundary_Vec_u32 *levels = boundary_Vec_u32_clone(boundary_Vec_u32_view(numbers, LARGE), &status);
	CHECK(status == 0 && allocations == 6 && larges == 3);
	const void *const at_name = boundary_String_as_ref(name, &status).ptr;
	const void *const at_body = boundary_Bytes_as_ref(body, &status).ptr;
	const void *const at_levels = boundary_Vec_u32_as_ref(levels, &status).ptr;

	// A message of them, through a call of the crate's and back.
	boundary_Vec_Sample *samples = boundary_Vec_Sample_new(0);
	boundary_Kind *kind;
	COSTS(1, kind = boundary_Kind_new_levels(levels, (boundary_tuple_u8_bool){1, true}, &status));
	boundary_Message *message;
	COSTS(1, message = boundary_Message_from_fields(name, (boundary_array_u8_4){{1, 2, 3, 4}}, body, samples, kind,
				 (boundary_option_tuple_u16_Column){.some = false}, &status));
	boundary_Message_ref lent = boundary_Message_as_ref(message);
	COSTS(0, CHECK(boundary_Message_get_name(lent, &status).ptr == at_name));
	COSTS(0, CHECK(boundary_Message_get_body(lent, &status).ptr == at_body));
	COSTS(0, CHECK(boundary_Kind_get_levels_levels(boundary_Message_get_kind(lent, &status), &status).ptr == at_levels));
	boundary_String *name_out;
	boundary_Bytes *body_out;
	boundary_Kind *kind_out;
	COSTS(3, boundary_Message_into_parts(message, &name_out, &body_out, &kind_out, &status));
	CHECK(boundary_String_as_ref(name_out, &status).ptr == at_name);
	CHECK(boundary_Bytes_as_ref(body_out, &status).ptr == at_body);
	boundary_Vec_u32 *levels_out;
	boundary_tuple_u8_bool pair;
	COSTS(1, CHECK(boundary_Kind_into_levels(kind_out, &levels_out, &pair, &status)));
	boundary_Vec_u32_ref all = boundary_Vec_u32_as_ref(levels_out, &status);
	CHECK(all.ptr == at_levels && all.len == LARGE && all.ptr[LARGE - 1] == LARGE - 1);

	count_allocations(SIZE_MAX);
	boundary_String_free(name), boundary_String_free(name_out);
	boundary_Bytes_free(body), boundary_Bytes_free(body_out);
	boundary_Vec_u32_free(levels), boundary_Vec_u32_free(levels_out);
	boundary_Vec_Sample_free(samples);
	boundary_Kind_free(kind), boundary_Kind_free(kind_out);
	boundary_Message_free(message);
	free(own), free(numbers);
}

// What C holds stays borrowed until it lets go of it. If C frees its handle before that, the last hold to end frees the value.
// LeakSanitizer sees that nothing is left.
static void holds(void) {
	boundary_Journal *journal = journal_of(7);
	boundary_Bytes_ref bytes = boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status);
	boundary_hold_room held;
	boundary_hold(bytes.node, bytes.epoch, false, &status, &held);
	CHECK(status == 0);
	FAILS(boundary_Journal_push(journal, 9, &status), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_finish(journal, &status), SNEK_STATUS_BORROWED);
	CHECK(SAYS(boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status), "\7"));
	// Others may hold it too.
	boundary_hold_room other;
	boundary_hold(bytes.node, bytes.epoch, false, &status, &other);
	CHECK(status == 0);
	boundary_release(bytes.node, bytes.epoch, false, &held);
	FAILS(boundary_Journal_push(journal, 9, &status), SNEK_STATUS_BORROWED);
	boundary_release(bytes.node, bytes.epoch, false, &other);
	boundary_Journal_push(journal, 9, &status);
	CHECK(status == 0);
	boundary_Journal_free(journal);

	journal = journal_of(8);
	bytes = boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status);
	boundary_hold(bytes.node, bytes.epoch, false, &status, &held);
	boundary_hold_room last;
	boundary_hold(bytes.node, bytes.epoch, false, &status, &last);
	boundary_Journal_free(journal);
	CHECK(status == 0 && SAYS(bytes, "\10"));
	// Nobody else may start, and what is refused has nothing to release.
	boundary_hold_room refused;
	memset(&refused, 0xff, sizeof refused);
	FAILS(boundary_hold(bytes.node, bytes.epoch, false, &status, &refused), SNEK_STATUS_OUTLIVED);
	boundary_release(bytes.node, bytes.epoch, false, &refused);
	boundary_release(bytes.node, bytes.epoch, false, &held);
	CHECK(SAYS(bytes, "\10"));
	boundary_release(bytes.node, bytes.epoch, false, &last);
	FAILS(boundary_hash(bytes, &status), SNEK_STATUS_OUTLIVED);

	// The same for one that may write.
	journal = journal_of(8);
	const boundary_Bytes_mut place = boundary_Journal_bytes_mut(journal, &status);
	boundary_hold(place.node, place.epoch, true, &status, &held);
	boundary_Journal_free(journal);
	CHECK(status == 0);
	place.ptr[0] = 9;
	CHECK(SAYS(place, "\11"));
	boundary_release(place.node, place.epoch, true, &held);
	FAILS(boundary_reverse(place, &status), SNEK_STATUS_OUTLIVED);
}

static lent_Page *page;
static void changes(void *data) {
	snek_status status = 0;
	// The call has the page.
	lent_Page_push(page, 1, &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	++*(int *)data;
}
static void reads(void *data) {
	snek_status status = 0;
	*(int *)data = (int)lent_sum_after(lent_Page_as_ref(page), changes, data, &status);
	CHECK(status == 0);
}
static void lets_go(void *data) {
	lent_Page_free(data);
}
// A page that a call reads after it called C can't change before that.
static void lends(void) {
	page = lent_Page_new(BYTES(lent, "\1\2\3"), &status);
	lent_Page_push(page, 4, &status);
	CHECK(status == 0);
	const lent_Page_ref own = lent_Page_as_ref(page);
	const lent_Bytes_ref bytes = lent_Page_bytes(own, &status);
	CHECK(SAYS(bytes, "\1\2\3\4"));
	int count = 0;
	CHECK(lent_sum_after(own, changes, &count, &status) == 10 && status == 0 && count == 1);
	lent_Page_push(page, 5, &status);
	FAILS(lent_Page_bytes(own, &status), 0);
	FAILS(lent_Page_new(bytes, &status), SNEK_STATUS_OUTLIVED);
	// Calls share it, also one within another, whatever used it last.
	count = 0;
	CHECK(lent_sum_after(own, reads, &count, &status) == 15 && status == 0 && count == 15);
	// A call goes on with what it reads if C frees the handle meanwhile. LeakSanitizer sees that its end frees the value.
	CHECK(lent_sum_after(own, lets_go, page, &status) == 15 && status == 0);
}

// Many read a page while another thread changes it. No sum is of a page half changed.
#define READS 3000
static atomic_int reading;
static void idle(void *data) {
	(void)data;
}
static void *sums(void *data) {
	uint64_t last = 0;
	for (int n = 0; n < READS; n++) {
		snek_status status = 0;
		const uint64_t sum = lent_sum_after(lent_Page_as_ref(data), idle, NULL, &status);
		CHECK(status == SNEK_STATUS_EXCLUSIVE || (status == 0 && sum >= last));
		if (status == 0) last = sum;
	}
	reading--;
	return NULL;
}
static void goes(void *data) {
	atomic_store((atomic_bool *)data, true);
}
struct ending {
	lent_Page *page;
	atomic_bool in;
};
static void *frees_within(void *data) {
	struct ending *it = data;
	while (!atomic_load(&it->in)) sched_yield();
	lent_Page_free(it->page);
	return NULL;
}
static void calls(void) {
	lent_Page *many = lent_Page_new(BYTES(lent, "\1"), &status);
	CHECK(status == 0);
	pthread_t all[4];
	reading = 4;
	for (int n = 0; n < 4; n++) CHECK(pthread_create(&all[n], NULL, sums, many) == 0);
	uint64_t pushed = 1;
	while (reading > 0) {
		status = 0;
		lent_Page_push(many, 1, &status);
		CHECK(status == 0 || status == SNEK_STATUS_BORROWED);
		pushed += status == 0;
		sched_yield();
	}
	for (int n = 0; n < 4; n++) CHECK(pthread_join(all[n], NULL) == 0);
	status = 0;
	CHECK(lent_sum_after(lent_Page_as_ref(many), idle, NULL, &status) == pushed && status == 0);
	lent_Page_free(many);

	// The call and the free end it at once, so either may be the last.
	for (int n = 0; n < 500; n++) {
		struct ending it = {.page = lent_Page_new(BYTES(lent, "\1\2"), &status), .in = false};
		pthread_t thread;
		CHECK(pthread_create(&thread, NULL, frees_within, &it) == 0);
		CHECK(lent_sum_after(lent_Page_as_ref(it.page), goes, &it.in, &status) == 3 && status == 0);
		CHECK(pthread_join(thread, NULL) == 0);
	}
}

// A call that has a borrow holds what lent it, until it is over.
static bool is_held(void *journal, uint8_t byte) {
	snek_status status = 0;
	boundary_Journal_push(journal, byte, &status);
	return status == SNEK_STATUS_BORROWED;
}
static void borrows(void) {
	boundary_Journal *journal = journal_of(7);
	boundary_Bytes_ref bytes = boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status);
	CHECK(SAYS(bytes, "\7"));
	CHECK(boundary_count_if(bytes, is_held, journal, &status) == 1 && status == 0);
	CHECK(boundary_hash(bytes, &status) == boundary_hash(BYTES(boundary, "\7"), &status) && status == 0);
	boundary_Journal_push(journal, 8, &status);
	FAILS(boundary_hash(bytes, &status), SNEK_STATUS_OUTLIVED);

	// C writes through this one, and the library reads it, until something else uses the journal.
	boundary_Bytes_mut place = boundary_Journal_bytes_mut(journal, &status);
	CHECK(status == 0 && place.len == 2);
	place.ptr[1] = 9;
	boundary_reverse(place, &status);
	CHECK(status == 0 && SAYS(place, "\11\7"));
	// Held, only its holder uses it.
	boundary_hold_room held, refused;
	boundary_hold(place.node, place.epoch, true, &status, &held);
	CHECK(status == 0);
	FAILS(boundary_hold(place.node, place.epoch, true, &status, &refused), SNEK_STATUS_BORROWED);
	FAILS(boundary_reverse(place, &status), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_push(journal, 1, &status), SNEK_STATUS_BORROWED);
	boundary_release(place.node, place.epoch, true, &held);
	bytes = boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status);
	CHECK(SAYS(bytes, "\11\7"));
	FAILS(boundary_reverse(place, &status), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_hold(place.node, place.epoch, true, &status, &refused), SNEK_STATUS_OUTLIVED);
	// A shared borrow is no `&mut`.
	FAILS(boundary_hold(bytes.node, bytes.epoch, true, &status, &refused), SNEK_STATUS_BORROWED);
	boundary_Journal_free(journal);
	FAILS(boundary_hash(bytes, &status), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_reverse(place, &status), SNEK_STATUS_OUTLIVED);
	// Neither is one of a list.
	boundary_Bytes *own = boundary_Bytes_zeroed(2);
	bytes = boundary_Bytes_as_ref(own, &status);
	place = (boundary_Bytes_mut){(uint8_t *)own, 2, bytes.node, bytes.epoch};
	FAILS(boundary_reverse(place, &status), SNEK_STATUS_BORROWED);
	ABORTS(boundary_hash((boundary_Bytes_ref){0}, &status));
	boundary_Bytes_free(own);

	// One of a part lasts as long as the whole.
	boundary_Column column;
	CHECK(boundary_Column_try_from_u32(3, &column) && boundary_Column_into_u32(column) == 3);
	journal = journal_of(5);
	boundary_Shelf *shelf = boundary_Shelf_from_fields(journal, column, &status);
	CHECK(status == 0);
	boundary_Journal_free(journal);
	boundary_Journal_ref inside = boundary_Shelf_get_journal(boundary_Shelf_as_ref(shelf), &status);
	bytes = boundary_Journal_bytes(inside, &status);
	CHECK(status == 0 && SAYS(bytes, "\5"));
	boundary_Vec_Shelf *shelves = boundary_Vec_Shelf_new(1);
	boundary_Vec_Shelf_push(shelves, shelf, &status);
	CHECK(status == 0);
	FAILS(boundary_Journal_bytes(inside, &status), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_hash(bytes, &status), SNEK_STATUS_OUTLIVED);
	boundary_Shelf_free(shelf);
	boundary_Vec_Shelf_ref all = boundary_Vec_Shelf_as_ref(shelves, &status);
	inside = boundary_Shelf_get_journal(boundary_Vec_Shelf_get(all, 0, &status), &status);
	CHECK(status == 0 && all.len == 1 && SAYS(boundary_Journal_bytes(inside, &status), "\5"));
	ABORTS(boundary_Vec_Shelf_get(all, 1, &status));
	boundary_Vec_Shelf_free(shelves);
	FAILS(boundary_Journal_bytes(inside, &status), SNEK_STATUS_OUTLIVED);

	// C has nothing to point at for none.
	CHECK(boundary_hash(boundary_Bytes_view(NULL, 0), &status) == boundary_hash(BYTES(boundary, ""), &status) && status == 0);
	boundary_String_ref text;
	CHECK(boundary_String_view(NULL, 0, &text) && !boundary_String_view("\377", 1, &text));
	const boundary_Vec_u32_ref none = boundary_Vec_u32_view(NULL, 0);
	CHECK(none.ptr && (uintptr_t)none.ptr % _Alignof(uint32_t) == 0 && none.len == 0);
	CHECK(boundary_Vec_u32_eq(none, boundary_Vec_u32_view((const uint32_t[]){1}, 0), &status) && status == 0);
	boundary_Vec_u32 *copied = boundary_Vec_u32_clone(none, &status);
	CHECK(status == 0 && boundary_Vec_u32_as_ref(copied, &status).len == 0 && status == 0);
	boundary_Vec_u32_free(copied);
	const boundary_Bytes_mut nothing_to_change = boundary_Bytes_view_mut(NULL, 0);
	CHECK(nothing_to_change.ptr && nothing_to_change.len == 0);
	boundary_reverse(nothing_to_change, &status);
	CHECK(status == 0);
	// But it can't say that there are some.
	CHECK(!boundary_Vec_u32_view(NULL, 4).ptr && !boundary_Bytes_view(NULL, 4).ptr && !boundary_Bytes_view_mut(NULL, 4).ptr);
	ABORTS(boundary_Vec_u32_hash(boundary_Vec_u32_view(NULL, 4), &status));
	ABORTS(boundary_hash(boundary_Bytes_view(NULL, 4), &status));
	ABORTS(boundary_reverse(boundary_Bytes_view_mut(NULL, 4), &status));
}

static lent_Tally *tally;
static void nothing(void *data) { ++*(int *)data; }
static void *refused(void *data) {
	snek_status status = 0;
	(void)lent_Tally_add(lent_Tally_as_ref(tally), nothing, data, &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	return NULL;
}
static void beside(void *data) {
	snek_status status = 0;
	(void)refused(data);
	(void)lent_Tally_page(lent_Tally_as_ref(tally), &status);
	CHECK(status == SNEK_STATUS_BORROWED);
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, refused, data) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
	++*(int *)data;
}
// One call at a time uses what isn't `Sync`, on any thread, and lends a part of it that is.
static void alone(void) {
	page = lent_Page_new(BYTES(lent, "page"), &status);
	tally = lent_Tally_new(page, &status);
	CHECK(status == 0);
	lent_Page_free(page);
	int count = 0;
	const lent_Tally_ref own = lent_Tally_as_ref(tally);
	CHECK(lent_Tally_add(own, beside, &count, &status) == 1 && status == 0 && count == 1);

	// What it lends lasts until the next use of the tally.
	lent_Page_ref lent = lent_Tally_page(own, &status);
	lent_Bytes_ref bytes = lent_Page_bytes(lent, &status);
	CHECK(status == 0 && SAYS(bytes, "page"));
	CHECK(lent_Tally_add(own, nothing, &count, &status) == 2 && status == 0 && count == 2);
	FAILS(lent_Page_bytes(lent, &status), SNEK_STATUS_OUTLIVED);
	lent = lent_Tally_page(own, &status);
	lent_Page_ref renewed = lent_Tally_renewed(tally, &status);
	FAILS(lent_Page_bytes(lent, &status), SNEK_STATUS_OUTLIVED);
	bytes = lent_Page_bytes(renewed, &status);
	CHECK(status == 0 && bytes.len == 0);
	CHECK(lent_Tally_add(own, nothing, &count, &status) == 3 && status == 0);
	FAILS(lent_Page_bytes(renewed, &status), SNEK_STATUS_OUTLIVED);
	lent = lent_Tally_page(own, &status);
	lent_Tally_free(tally);
	FAILS(lent_Page_bytes(lent, &status), SNEK_STATUS_OUTLIVED);
}

static void values(void) {
	boundary_Column column;
	CHECK(!boundary_Column_try_from_u32(1000, &column));
	boundary_Code code;
	boundary_NoCode why;
	CHECK(!boundary_Code_try_from_bytes(BYTES(boundary, "\1\2\3"), &code, &why, &status) && status == 0);
	CHECK(why.tag == BOUNDARY_NOCODE_LENGTH && why.length._0 == 3);
	CHECK(boundary_Code_try_from_bytes(BYTES(boundary, "\2\11"), &code, &why, &status) && status == 0);
	CHECK(!boundary_Code_try_from_array_u8_2((boundary_array_u8_2){{9, 2}}, &code, &why));
	CHECK(why.tag == BOUNDARY_NOCODE_ORDER && why.order.low == 9 && why.order.high == 2);
	CHECK(boundary_Code_try_from_array_u8_2((boundary_array_u8_2){{2, 9}}, &code, &why));
	boundary_tuple_u8_u8 parts = boundary_Code_into_tuple_u8_u8(code);
	CHECK(parts._0 == 2 && parts._1 == 7);
	// The numbers that Rattle's source gives them.
	CHECK(BOUNDARY_REFUSED_SHORT == 3 && BOUNDARY_REFUSED_UNKNOWN == 7);
	ABORTS(boundary_Refused_debug((boundary_Refused)4));
	ABORTS(boundary_Signal_size((boundary_Signal){.tag = (boundary_Signal_tag)99}));

	// What differs in one field isn't equal, whatever the padding has.
	boundary_Stamp one, other;
	memset(&one, 0, sizeof one), memset(&other, 0xff, sizeof other);
	one.is_paid = other.is_paid = true, one.day = other.day = 4;
	CHECK(boundary_Stamp_eq(one, other) && boundary_Stamp_hash(one) == boundary_Stamp_hash(other));
	other.day = 5;
	CHECK(!boundary_Stamp_eq(one, other));
	// So does one that hides its fields. Six bytes of this one are padding.
	const boundary_Acked ack = boundary_Acked_new(5, 9).value;
	boundary_Acked same = boundary_Acked_new(5, 9).value;
	memset((uint8_t *)&same + 10, 0xff, 6);
	CHECK(boundary_Acked_eq(ack, same) && boundary_Acked_hash(ack) == boundary_Acked_hash(same));
	CHECK(!boundary_Acked_eq(ack, boundary_Acked_new(5, 8).value) && !boundary_Acked_eq(ack, boundary_Acked_new(6, 9).value));
	boundary_Vec_u32_ref numbers = boundary_Vec_u32_view((const uint32_t[]){1, 2}, 2);
	CHECK(!boundary_Vec_u32_eq(numbers, boundary_Vec_u32_view((const uint32_t[]){1, 3}, 2), &status) && status == 0);
}

static void refuses(void) {
	// A refused call leaves what C lends it as it is.
	lent_Page *page = lent_Page_new(BYTES(lent, "abc"), &status);
	lent_Scale scale = {.count = 4, .factor = 2};
	lent_Scale_count(&scale, lent_Page_as_ref(page), &status);
	CHECK(status == 0 && scale.count == 7 && scale.factor == 2);
	lent_Tally *tallied = lent_Tally_new(page, &status);
	CHECK(status == 0);
	FAILS(lent_Scale_count(&scale, lent_Page_as_ref(page), &status), SNEK_STATUS_MOVED);
	CHECK(scale.count == 7 && scale.factor == 2);
	lent_Tally_free(tallied), lent_Page_free(page);
	boundary_String_ref text;
	CHECK(boundary_String_view("text", 4, &text) && !boundary_String_view("\377", 1, &text));
	CHECK(boundary_String_view("text", 4, &text));
	boundary_String *copied = boundary_String_clone(text, &status);
	const boundary_String_ref same = boundary_String_as_ref(copied, &status);
	CHECK(boundary_String_eq(text, same, &status) && boundary_String_hash(text, &status) == boundary_String_hash(same, &status) && status == 0);
	boundary_String_free(copied);
}

// A list that a call only looks at, and one that goes into it.
static void lists(void) {
	lent_Vec_Mark *marks = lent_Vec_Mark_new(0);
	lent_Vec_Mark_push(marks, lent_Mark_new(3), &status);
	lent_Vec_Mark_push(marks, lent_Mark_new(4), &status);
	const lent_Vec_Mark_ref all = lent_Vec_Mark_as_ref(marks, &status);
	CHECK(status == 0 && all.len == 2 && lent_marked(all, &status) == 7);
	lent_Vec_Mark *others = lent_Vec_Mark_clone(all, &status);
	CHECK(status == 0 && lent_Vec_Mark_pop(others, &status).some && lent_Vec_Mark_pop(others, &status).some);
	CHECK(!lent_Vec_Mark_pop(others, &status).some && status == 0);
	lent_Vec_Mark_push(others, lent_Vec_Mark_get(all, 1, &status), &status);
	CHECK(lent_marked(lent_Vec_Mark_as_ref(others, &status), &status) == 4 && status == 0);
	lent_Vec_Mark_free(others);
	CHECK(lent_taken(marks, &status) == 7 && status == 0);
	FAILS(lent_marked(all, &status), SNEK_STATUS_OUTLIVED);
	lent_Vec_Mark_free(marks);
	lent_Bytes *bytes = lent_Bytes_zeroed(2);
	lent_Bytes_mut place = lent_Bytes_as_mut(bytes, &status);
	place.ptr[0] = 1;
	CHECK(status == 0 && SAYS(lent_Bytes_as_ref(bytes, &status), "\1\0"));
	const lent_Bytes_ref whole = lent_Bytes_as_ref(bytes, &status);
	lent_Bytes *same = lent_Bytes_clone(whole, &status);
	CHECK(lent_Bytes_eq(whole, lent_Bytes_as_ref(same, &status), &status) && !lent_Bytes_eq(whole, BYTES(lent, "\1"), &status));
	CHECK(lent_Bytes_hash(whole, &status) == lent_Bytes_hash(lent_Bytes_as_ref(same, &status), &status) && status == 0);
	lent_Bytes_free(same);
	lent_Bytes_free(bytes);
}

// One that isn't `Sync` can go to another thread.
static void *elsewhere(void *counter) {
	snek_status status = 0;
	CHECK(boundary_Counter_add(boundary_Counter_as_ref(counter), 2, &status) == 3 && status == 0);
	boundary_Counter_free(counter);
	return NULL;
}
// A borrow that a thread uses while others take what lent it is one of what was there, or fails.
static boundary_Journal *shared;
static atomic_int users;
static void *uses(void *data) {
	const boundary_Bytes_ref *lent = data;
	for (int n = 0; n < 2000; n++) {
		snek_status status = 0;
		uint64_t hash = boundary_hash(*lent, &status);
		CHECK(status == SNEK_STATUS_OUTLIVED || status == SNEK_STATUS_EXCLUSIVE || (status == 0 && hash == 7 * 31));
		if (n == 0) users++;
	}
	return NULL;
}
// Ends what another thread held.
static boundary_hold_room held;
static void *releases(void *data) {
	const boundary_Bytes_ref *lent = data;
	boundary_release(lent->node, lent->epoch, false, &held);
	return NULL;
}
// Many free a handle while another thread holds its value, so either may be the last.
struct both {
	boundary_Bytes_ref lent;
	boundary_hold_room held;
	atomic_bool *go;
};
static void *releases_once(void *data) {
	struct both *it = data;
	while (!atomic_load(it->go)) sched_yield();
	boundary_release(it->lent.node, it->lent.epoch, false, &it->held);
	return NULL;
}
static void races(void) {
	for (int n = 0; n < 500; n++) {
		boundary_Journal *journal = journal_of(7);
		atomic_bool go = false;
		struct both it = {.lent = boundary_Journal_bytes(boundary_Journal_as_ref(journal), &status), .go = &go};
		boundary_hold(it.lent.node, it.lent.epoch, false, &status, &it.held);
		CHECK(status == 0);
		pthread_t thread;
		CHECK(pthread_create(&thread, NULL, releases_once, &it) == 0);
		atomic_store(&go, true);
		boundary_Journal_free(journal);
		CHECK(pthread_join(thread, NULL) == 0);
		FAILS(boundary_hash(it.lent, &status), SNEK_STATUS_OUTLIVED);
	}
}
static void threads(void) {
	boundary_Counter *counter = boundary_Counter_new();
	CHECK(boundary_Counter_add(boundary_Counter_as_ref(counter), 1, &status) == 1);
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, elsewhere, counter) == 0);
	CHECK(pthread_join(thread, NULL) == 0);

	shared = journal_of(0);
	const boundary_Bytes_ref lent = boundary_Journal_bytes(boundary_Journal_as_ref(shared), &status);
	boundary_hold(lent.node, lent.epoch, false, &status, &held);
	CHECK(status == 0 && boundary_hash(lent, &status) == 7 * 31);
	FAILS(boundary_Journal_push(shared, 1, &status), SNEK_STATUS_BORROWED);
	CHECK(pthread_create(&thread, NULL, releases, (void *)&lent) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
	pthread_t all[4];
	for (int n = 0; n < 4; n++) CHECK(pthread_create(&all[n], NULL, uses, (void *)&lent) == 0);
	// Each has used it once before it changes.
	while (users < 4) sched_yield();
	do {
		status = 0;
		boundary_Journal_push(shared, 1, &status);
	} while (status == SNEK_STATUS_BORROWED);
	CHECK(status == 0);
	for (int n = 0; n < 4; n++) CHECK(pthread_join(all[n], NULL) == 0);
	FAILS(boundary_hash(lent, &status), SNEK_STATUS_OUTLIVED);
	boundary_Journal_free(shared);
}

int main(void) {
	RUNTIME(lent, LENT_CONTRACT);
	at = "moves", moves();
	at = "stays", stays();
	at = "holds", holds();
	at = "lends", lends();
	at = "borrows", borrows();
	at = "alone", alone();
	at = "values", values();
	at = "refuses", refuses();
	at = "lists", lists();
	at = "threads", threads();
	at = "races", races();
	at = "calls", calls();
	return 0;
}
