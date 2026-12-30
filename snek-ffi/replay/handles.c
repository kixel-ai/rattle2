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
		status = (call); \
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
	CHECK(boundary_Journal_push(journal, byte) == SNEK_STATUS_OK);
	CHECK(status == 0);
	return journal;
}

static void moves(void) {
	boundary_Journal *journal = journal_of(7);
	(void)VALUE(uint64_t, boundary_Journal_finish, journal);
	CHECK(status == 0);
	FAILS(boundary_Journal_as_ref(journal, &(boundary_Journal_ref){0}), SNEK_STATUS_MOVED);
	FAILS(boundary_Journal_finish(journal, &(uint64_t){0}), SNEK_STATUS_MOVED);
	FAILS(boundary_Journal_push(journal, 7), SNEK_STATUS_MOVED);
	CHECK(strlen(boundary_status_message(SNEK_STATUS_MOVED)) > 0);
	CHECK(boundary_Journal_finish(journal, NULL) == SNEK_STATUS_NULL_OUT);
	ABORTS(boundary_Journal_push(NULL, 7));
	boundary_Journal_free(journal);
	boundary_Journal_free(NULL);

	// A call that is refused takes nothing.
	boundary_Journal *one = boundary_Journal_new(), *other = boundary_Journal_new();
	boundary_Bytes_ref none = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, one));
	boundary_hold held = {0};
	status = boundary_Bytes_ref_hold(none, &held);
	CHECK(status == 0);
	FAILS(boundary_Journal_append(one, other), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_append(other, other), SNEK_STATUS_BORROWED);
	CHECK(boundary_Journal_push(other, 7) == SNEK_STATUS_OK);
	CHECK(status == 0);
	CHECK(boundary_hold_release(&held) == 0);
	boundary_Journal_free(one);
	boundary_Journal_free(other);

	// Bytes, text and lists move as any other does.
	boundary_Bytes *bytes = VALUE(boundary_Bytes *, boundary_Bytes_clone, BYTES(boundary, "ab"));
	boundary_Bytes_ref lent = VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, bytes);
	boundary_Event *event = VALUE(boundary_Event *, boundary_Event_new_data, bytes);
	CHECK(status == 0);
	FAILS(boundary_Bytes_as_ref(bytes, &(boundary_Bytes_ref){0}), SNEK_STATUS_MOVED);
	FAILS(boundary_Event_new_data(bytes, &(boundary_Event *){0}), SNEK_STATUS_MOVED);
	FAILS(boundary_hash(lent, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Bytes_free(bytes);
	// It isn't that variant, and stays.
	boundary_Journal *journal_out;
	boundary_Signal signal;
	CHECK(!VALUE(bool, boundary_Event_into_noted, event, &journal_out, &signal) && status == 0);
	CHECK(VALUE(boundary_Event_Kind, boundary_Event_which, VALUE(boundary_Event_ref, boundary_Event_as_ref, event)) == BOUNDARY_EVENT_KIND_DATA);
	bytes = VALUE(boundary_Bytes *, boundary_Event_into_data, event);
	CHECK(status == 0 && SAYS(VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, bytes), "ab"));
	FAILS(boundary_Event_as_ref(event, &(boundary_Event_ref){0}), SNEK_STATUS_MOVED);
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

	boundary_String *name = VALUE(boundary_String *, boundary_String_clone, view);
	CHECK(status == 0 && allocations == 2 && larges == 1);
	boundary_Bytes *body = VALUE(boundary_Bytes *, boundary_Bytes_clone, boundary_Bytes_view((uint8_t *)own, LARGE));
	boundary_Vec_u32 *levels = VALUE(boundary_Vec_u32 *, boundary_Vec_u32_clone, boundary_Vec_u32_view(numbers, LARGE));
	CHECK(status == 0 && allocations == 6 && larges == 3);
	const void *const at_name = AT(VALUE(boundary_String_ref, boundary_String_as_ref, name));
	const void *const at_body = AT(VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, body));
	const void *const at_levels = AT(VALUE(boundary_Vec_u32_ref, boundary_Vec_u32_as_ref, levels));

	// A message of them, through a call of the crate's and back.
	boundary_Vec_Sample *samples = boundary_Vec_Sample_new(0);
	boundary_Kind *kind;
	COSTS(1, kind = VALUE(boundary_Kind *, boundary_Kind_new_levels, levels, (boundary_tuple_u8_bool){1, true}));
	boundary_Message *message;
	COSTS(1, message = VALUE(boundary_Message *, boundary_Message_from_fields, name, (boundary_array_u8_4){{1, 2, 3, 4}}, body, samples, kind, (boundary_option_tuple_u16_Column){.some = false}));
	boundary_Message_ref lent = VALUE(boundary_Message_ref, boundary_Message_as_ref, message);
	COSTS(0, CHECK(AT(VALUE(boundary_String_ref, boundary_Message_get_name, lent)) == at_name));
	COSTS(0, CHECK(AT(VALUE(boundary_Bytes_ref, boundary_Message_get_body, lent)) == at_body));
	COSTS(0, CHECK(AT(VALUE(boundary_Vec_u32_ref, boundary_Kind_get_levels_levels, VALUE(boundary_Kind_ref, boundary_Message_get_kind, lent))) == at_levels));
	boundary_String *name_out;
	boundary_Bytes *body_out;
	boundary_Kind *kind_out;
	COSTS(3, CHECK(boundary_Message_into_parts(message, &name_out, &body_out, &kind_out) == SNEK_STATUS_OK));
	CHECK(AT(VALUE(boundary_String_ref, boundary_String_as_ref, name_out)) == at_name);
	CHECK(AT(VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, body_out)) == at_body);
	boundary_Vec_u32 *levels_out;
	boundary_tuple_u8_bool pair;
	COSTS(1, CHECK(VALUE(bool, boundary_Kind_into_levels, kind_out, &levels_out, &pair)));
	boundary_Vec_u32_ref all = VALUE(boundary_Vec_u32_ref, boundary_Vec_u32_as_ref, levels_out);
	CHECK(AT(all) == at_levels && LEN(all) == LARGE && NUMBER(boundary, boundary_Vec_u32_ref_hold, uint32_t, all, LARGE - 1) == LARGE - 1);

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
	boundary_Bytes_ref bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal));
	boundary_hold held = {0};
	status = boundary_Bytes_ref_hold(bytes, &held);
	CHECK(status == 0);
	FAILS(boundary_Journal_push(journal, 9), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_finish(journal, &(uint64_t){0}), SNEK_STATUS_BORROWED);
	CHECK(SAYS(VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal)), "\7"));
	// Others may hold it too.
	boundary_hold other = {0};
	status = boundary_Bytes_ref_hold(bytes, &other);
	CHECK(status == 0);
	CHECK(boundary_hold_release(&held) == 0);
	FAILS(boundary_Journal_push(journal, 9), SNEK_STATUS_BORROWED);
	CHECK(boundary_hold_release(&other) == 0);
	CHECK(boundary_Journal_push(journal, 9) == SNEK_STATUS_OK);
	CHECK(status == 0);
	boundary_Journal_free(journal);

	journal = journal_of(8);
	bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal));
	status = boundary_Bytes_ref_hold(bytes, &held);
	boundary_hold last = {0};
	status = boundary_Bytes_ref_hold(bytes, &last);
	boundary_Journal_free(journal);
	CHECK(status == 0 && SAYS(bytes, "\10"));
	// Nobody else may start, and what is refused has nothing to release.
	boundary_hold refused = {0};
	CHECK(boundary_Bytes_ref_hold(bytes, &refused) == SNEK_STATUS_OUTLIVED);
	CHECK(boundary_hold_release(&refused) == SNEK_STATUS_OUTLIVED);
	CHECK(boundary_hold_release(&held) == 0);
	CHECK(SAYS(bytes, "\10"));
	CHECK(boundary_hold_release(&last) == 0);
	FAILS(boundary_hash(bytes, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);

	// The same for one that may write.
	journal = journal_of(8);
	const boundary_Bytes_mut place = VALUE(boundary_Bytes_mut, boundary_Journal_bytes_mut, journal);
	status = boundary_Bytes_mut_hold(place, &held);
	boundary_Journal_free(journal);
	CHECK(status == 0);
	((uint8_t *)boundary_hold_ptr(&held))[0] = 9;
	CHECK(SAYS(place, "\11"));
	CHECK(boundary_hold_release(&held) == 0);
	FAILS(boundary_reverse(place), SNEK_STATUS_OUTLIVED);
}

static lent_Page *page;
static void changes(void *data) {
	snek_status status = 0;
	// The call has the page.
	status = lent_Page_push(page, 1);
	CHECK(status == SNEK_STATUS_BORROWED);
	++*(int *)data;
}
static void reads(void *data) {
	snek_status status = 0;
	*(int *)data = (int)VALUE(uint64_t, lent_sum_after, VALUE(lent_Page_ref, lent_Page_as_ref, page), changes, data);
	CHECK(status == 0);
}
static void lets_go(void *data) {
	lent_Page_free(data);
}
// A page that a call reads after it called C can't change before that.
static void lends(void) {
	page = VALUE(lent_Page *, lent_Page_new, BYTES(lent, "\1\2\3"));
	CHECK(lent_Page_push(page, 4) == SNEK_STATUS_OK);
	CHECK(status == 0);
	lent_Page_ref own = VALUE(lent_Page_ref, lent_Page_as_ref, page);
	const lent_Bytes_ref bytes = VALUE(lent_Bytes_ref, lent_Page_bytes, own);
	CHECK(SAYS(bytes, "\1\2\3\4"));
	int count = 0;
	CHECK(VALUE(uint64_t, lent_sum_after, own, changes, &count) == 10 && status == 0 && count == 1);
	CHECK(lent_Page_push(page, 5) == SNEK_STATUS_OK);
	FAILS(lent_Page_bytes(own, &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	own = VALUE(lent_Page_ref, lent_Page_as_ref, page);
	FAILS(lent_Page_new(bytes, &(lent_Page *){0}), SNEK_STATUS_OUTLIVED);
	// Calls share it, also one within another, whatever used it last.
	count = 0;
	CHECK(VALUE(uint64_t, lent_sum_after, own, reads, &count) == 15 && status == 0 && count == 15);
	// A call goes on with what it reads if C frees the handle meanwhile. LeakSanitizer sees that its end frees the value.
	CHECK(VALUE(uint64_t, lent_sum_after, own, lets_go, page) == 15 && status == 0);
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
		const lent_Page_ref own = TRY_VALUE(lent_Page_ref, lent_Page_as_ref, data);
		CHECK(status == 0 || status == SNEK_STATUS_EXCLUSIVE);
		if (status != 0) continue;
		const uint64_t sum = TRY_VALUE(uint64_t, lent_sum_after, own, idle, NULL);
		CHECK(status == SNEK_STATUS_EXCLUSIVE || status == SNEK_STATUS_OUTLIVED || (status == 0 && sum >= last));
		if (status == 0) last = sum;
	}
	reading--;
	return NULL;
}
// The same for what a call lends, which a later one copies. A push ends it between the two, or before the first.
static void *copies_lent(void *data) {
	uint64_t last = 0;
	for (int n = 0; n < READS; n++) {
		snek_status status = 0;
		const lent_Page_ref own = TRY_VALUE(lent_Page_ref, lent_Page_as_ref, data);
		CHECK(status == 0 || status == SNEK_STATUS_EXCLUSIVE);
		if (status != 0) continue;
		const lent_Bytes_ref bytes = TRY_VALUE(lent_Bytes_ref, lent_Page_bytes, own);
		CHECK(status == 0 || status == SNEK_STATUS_EXCLUSIVE || status == SNEK_STATUS_OUTLIVED);
		if (status != 0) continue;
		lent_Page *copy = TRY_VALUE(lent_Page *, lent_Page_new, bytes);
		CHECK(status == 0 || status == SNEK_STATUS_EXCLUSIVE || status == SNEK_STATUS_OUTLIVED);
		if (status != 0) continue;
		const uint64_t sum = VALUE(uint64_t, lent_sum_after, VALUE(lent_Page_ref, lent_Page_as_ref, copy), idle, NULL);
		CHECK(status == 0 && sum == LEN(bytes) && sum >= last);
		last = sum;
		lent_Page_free(copy);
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
static void calls(void *(*reads_it)(void *)) {
	lent_Page *many = VALUE(lent_Page *, lent_Page_new, BYTES(lent, "\1"));
	CHECK(status == 0);
	pthread_t all[4];
	reading = 4;
	for (int n = 0; n < 4; n++) CHECK(pthread_create(&all[n], NULL, reads_it, many) == 0);
	uint64_t pushed = 1;
	while (reading > 0) {
		status = 0;
		status = lent_Page_push(many, 1);
		CHECK(status == 0 || status == SNEK_STATUS_BORROWED);
		pushed += status == 0;
		sched_yield();
	}
	for (int n = 0; n < 4; n++) CHECK(pthread_join(all[n], NULL) == 0);
	status = 0;
	CHECK(VALUE(uint64_t, lent_sum_after, VALUE(lent_Page_ref, lent_Page_as_ref, many), idle, NULL) == pushed && status == 0);
	lent_Page_free(many);
}
// The call and the free end it at once, so either may be the last. Every other call is the second one, which takes the lane.
static void ends(void) {
	for (int n = 0; n < 1000; n++) {
		struct ending it = {.page = VALUE(lent_Page *, lent_Page_new, BYTES(lent, "\1\2")), .in = false};
		if (n % 2 == 1) CHECK(VALUE(uint64_t, lent_sum_after, VALUE(lent_Page_ref, lent_Page_as_ref, it.page), idle, NULL) == 3 && status == 0);
		pthread_t thread;
		CHECK(pthread_create(&thread, NULL, frees_within, &it) == 0);
		CHECK(VALUE(uint64_t, lent_sum_after, VALUE(lent_Page_ref, lent_Page_as_ref, it.page), goes, &it.in) == 3 && status == 0);
		CHECK(pthread_join(thread, NULL) == 0);
	}
}

// A call that has a borrow holds what lent it, until it is over.
static bool is_held(void *journal, uint8_t byte) {
	snek_status status = 0;
	status = boundary_Journal_push(journal, byte);
	return status == SNEK_STATUS_BORROWED;
}
static void borrows(void) {
	boundary_Journal *journal = journal_of(7);
	boundary_Bytes_ref bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal));
	CHECK(SAYS(bytes, "\7"));
	CHECK(VALUE(size_t, boundary_count_if, bytes, is_held, journal) == 1 && status == 0);
	CHECK(VALUE(uint64_t, boundary_hash, bytes) == VALUE(uint64_t, boundary_hash, BYTES(boundary, "\7")) && status == 0);
	CHECK(boundary_Journal_push(journal, 8) == SNEK_STATUS_OK);
	FAILS(boundary_hash(bytes, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);

	// C writes through this one, and the library reads it, until something else uses the journal.
	boundary_Bytes_mut place = VALUE(boundary_Bytes_mut, boundary_Journal_bytes_mut, journal);
	CHECK(status == 0 && LEN(place) == 2);
	boundary_hold held = {0};
	CHECK(boundary_Bytes_mut_hold(place, &held) == 0);
	((uint8_t *)boundary_hold_ptr(&held))[1] = 9;
	CHECK(boundary_hold_release(&held) == 0);
	CHECK(boundary_reverse(place) == SNEK_STATUS_OK);
	CHECK(status == 0 && SAYS(place, "\11\7"));
	// Held, only its holder uses it.
	boundary_hold refused = {0};
	status = boundary_Bytes_mut_hold(place, &held);
	CHECK(status == 0);
	CHECK(boundary_Bytes_mut_hold(place, &refused) == SNEK_STATUS_BORROWED);
	FAILS(boundary_reverse(place), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_push(journal, 1), SNEK_STATUS_BORROWED);
	CHECK(boundary_hold_release(&held) == 0);
	bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal));
	CHECK(SAYS(bytes, "\11\7"));
	FAILS(boundary_reverse(place), SNEK_STATUS_OUTLIVED);
	CHECK(boundary_Bytes_mut_hold(place, &refused) == SNEK_STATUS_OUTLIVED);
	// A shared borrow is no `&mut`.
	boundary_Bytes_mut forged;
	memcpy(&forged, &bytes, sizeof forged);
	CHECK(boundary_Bytes_mut_hold(forged, &refused) == SNEK_STATUS_BORROWED);
	boundary_Journal_free(journal);
	FAILS(boundary_hash(bytes, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_reverse(place), SNEK_STATUS_OUTLIVED);
	// Neither is one of a list.
	boundary_Bytes *own = boundary_Bytes_zeroed(2);
	bytes = VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, own);
	memcpy(&place, &bytes, sizeof place);
	FAILS(boundary_reverse(place), SNEK_STATUS_BORROWED);
	ABORTS(boundary_hash((boundary_Bytes_ref){0}, &(uint64_t){0}));
	boundary_Bytes_free(own);

	// One of a part lasts as long as the whole.
	boundary_Column column;
	CHECK(boundary_Column_try_from_u32(3, &column) && boundary_Column_into_u32(column) == 3);
	journal = journal_of(5);
	boundary_Shelf *shelf = VALUE(boundary_Shelf *, boundary_Shelf_from_fields, journal, column);
	CHECK(status == 0);
	boundary_Journal_free(journal);
	boundary_Journal_ref inside = VALUE(boundary_Journal_ref, boundary_Shelf_get_journal, VALUE(boundary_Shelf_ref, boundary_Shelf_as_ref, shelf));
	bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, inside);
	CHECK(status == 0 && SAYS(bytes, "\5"));
	boundary_Vec_Shelf *shelves = boundary_Vec_Shelf_new(1);
	CHECK(boundary_Vec_Shelf_push(shelves, shelf) == SNEK_STATUS_OK);
	CHECK(status == 0);
	FAILS(boundary_Journal_bytes(inside, &(boundary_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_hash(bytes, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Shelf_free(shelf);
	boundary_Vec_Shelf_ref all = VALUE(boundary_Vec_Shelf_ref, boundary_Vec_Shelf_as_ref, shelves);
	inside = VALUE(boundary_Journal_ref, boundary_Shelf_get_journal, VALUE(boundary_Shelf_ref, boundary_Vec_Shelf_get, all, 0));
	CHECK(status == 0 && LEN(all) == 1 && SAYS(VALUE(boundary_Bytes_ref, boundary_Journal_bytes, inside), "\5"));
	ABORTS(boundary_Vec_Shelf_get(all, 1, &(boundary_Shelf_ref){0}));
	boundary_Vec_Shelf_free(shelves);
	FAILS(boundary_Journal_bytes(inside, &(boundary_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);

	// C has nothing to point at for none.
	CHECK(VALUE(uint64_t, boundary_hash, boundary_Bytes_view(NULL, 0)) == VALUE(uint64_t, boundary_hash, BYTES(boundary, "")) && status == 0);
	boundary_String_ref text;
	CHECK(boundary_String_view(NULL, 0, &text) && !boundary_String_view("\377", 1, &text));
	const boundary_Vec_u32_ref none = boundary_Vec_u32_view(NULL, 0);
	CHECK(AT(none) && (uintptr_t)AT(none) % _Alignof(uint32_t) == 0 && LEN(none) == 0);
	CHECK(VALUE(bool, boundary_Vec_u32_eq, none, boundary_Vec_u32_view((const uint32_t[]){1}, 0)) && status == 0);
	boundary_Vec_u32 *copied = VALUE(boundary_Vec_u32 *, boundary_Vec_u32_clone, none);
	CHECK(status == 0 && LEN(VALUE(boundary_Vec_u32_ref, boundary_Vec_u32_as_ref, copied)) == 0 && status == 0);
	boundary_Vec_u32_free(copied);
	const boundary_Bytes_mut nothing_to_change = boundary_Bytes_view_mut(NULL, 0);
	CHECK(AT(nothing_to_change) && LEN(nothing_to_change) == 0);
	CHECK(boundary_reverse(nothing_to_change) == SNEK_STATUS_OK);
	CHECK(status == 0);
	// But it can't say that there are some.
	CHECK(!AT(boundary_Vec_u32_view(NULL, 4)) && !AT(boundary_Bytes_view(NULL, 4)) && !AT(boundary_Bytes_view_mut(NULL, 4)));
	ABORTS(boundary_Vec_u32_hash(boundary_Vec_u32_view(NULL, 4), &(uint64_t){0}));
	ABORTS(boundary_hash(boundary_Bytes_view(NULL, 4), &(uint64_t){0}));
	ABORTS(boundary_reverse(boundary_Bytes_view_mut(NULL, 4)));
}

static lent_Tally *tally;
static void nothing(void *data) { ++*(int *)data; }
static void *refused(void *data) {
	snek_status status = 0;
	(void)TRY_VALUE(uint32_t, lent_Tally_add, VALUE(lent_Tally_ref, lent_Tally_as_ref, tally), nothing, data);
	CHECK(status == SNEK_STATUS_BORROWED);
	return NULL;
}
static void beside(void *data) {
	snek_status status = 0;
	(void)refused(data);
	(void)TRY_VALUE(lent_Page_ref, lent_Tally_page, VALUE(lent_Tally_ref, lent_Tally_as_ref, tally));
	CHECK(status == SNEK_STATUS_BORROWED);
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, refused, data) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
	++*(int *)data;
}
// One call at a time uses what isn't `Sync`, on any thread, and lends a part of it that is.
static void alone(void) {
	page = VALUE(lent_Page *, lent_Page_new, BYTES(lent, "page"));
	tally = VALUE(lent_Tally *, lent_Tally_new, page);
	CHECK(status == 0);
	lent_Page_free(page);
	int count = 0;
	const lent_Tally_ref own = VALUE(lent_Tally_ref, lent_Tally_as_ref, tally);
	CHECK(VALUE(uint32_t, lent_Tally_add, own, beside, &count) == 1 && status == 0 && count == 1);

	// What it lends lasts until the next use of the tally.
	lent_Page_ref lent = VALUE(lent_Page_ref, lent_Tally_page, own);
	lent_Bytes_ref bytes = VALUE(lent_Bytes_ref, lent_Page_bytes, lent);
	CHECK(status == 0 && SAYS(bytes, "page"));
	CHECK(VALUE(uint32_t, lent_Tally_add, own, nothing, &count) == 2 && status == 0 && count == 2);
	FAILS(lent_Page_bytes(lent, &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	lent = VALUE(lent_Page_ref, lent_Tally_page, own);
	lent_Page_ref renewed = VALUE(lent_Page_ref, lent_Tally_renewed, tally);
	FAILS(lent_Page_bytes(lent, &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	bytes = VALUE(lent_Bytes_ref, lent_Page_bytes, renewed);
	CHECK(status == 0 && LEN(bytes) == 0);
	CHECK(VALUE(uint32_t, lent_Tally_add, own, nothing, &count) == 3 && status == 0);
	FAILS(lent_Page_bytes(renewed, &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	lent = VALUE(lent_Page_ref, lent_Tally_page, own);
	lent_Tally_free(tally);
	FAILS(lent_Page_bytes(lent, &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
}

static void values(void) {
	boundary_Column column;
	CHECK(!boundary_Column_try_from_u32(1000, &column));
	boundary_Code code;
	boundary_NoCode why;
	CHECK(!VALUE(bool, boundary_Code_try_from_bytes, BYTES(boundary, "\1\2\3"), &code, &why) && status == 0);
	CHECK(why.tag == BOUNDARY_NOCODE_LENGTH && why.length._0 == 3);
	CHECK(VALUE(bool, boundary_Code_try_from_bytes, BYTES(boundary, "\2\11"), &code, &why) && status == 0);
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
	CHECK(!VALUE(bool, boundary_Vec_u32_eq, numbers, boundary_Vec_u32_view((const uint32_t[]){1, 3}, 2)) && status == 0);
}

static void refuses(void) {
	// A refused call leaves what C lends it as it is.
	lent_Page *page = VALUE(lent_Page *, lent_Page_new, BYTES(lent, "abc"));
	lent_Scale scale = {.count = 4, .factor = 2};
	CHECK(lent_Scale_count(&scale, VALUE(lent_Page_ref, lent_Page_as_ref, page)) == SNEK_STATUS_OK);
	CHECK(status == 0 && scale.count == 7 && scale.factor == 2);
	lent_Tally *tallied = VALUE(lent_Tally *, lent_Tally_new, page);
	CHECK(status == 0);
	FAILS(lent_Page_as_ref(page, &(lent_Page_ref){0}), SNEK_STATUS_MOVED);
	CHECK(scale.count == 7 && scale.factor == 2);
	lent_Tally_free(tallied), lent_Page_free(page);
	boundary_String_ref text;
	CHECK(boundary_String_view("text", 4, &text) && !boundary_String_view("\377", 1, &text));
	CHECK(boundary_String_view("text", 4, &text));
	boundary_String *copied = VALUE(boundary_String *, boundary_String_clone, text);
	const boundary_String_ref same = VALUE(boundary_String_ref, boundary_String_as_ref, copied);
	CHECK(VALUE(bool, boundary_String_eq, text, same) && VALUE(uint64_t, boundary_String_hash, text) == VALUE(uint64_t, boundary_String_hash, same) && status == 0);
	boundary_String_free(copied);
}

// A list that a call only looks at, and one that goes into it.
static void lists(void) {
	lent_Vec_Mark *marks = lent_Vec_Mark_new(0);
	CHECK(lent_Vec_Mark_push(marks, lent_Mark_new(3)) == SNEK_STATUS_OK);
	CHECK(lent_Vec_Mark_push(marks, lent_Mark_new(4)) == SNEK_STATUS_OK);
	const lent_Vec_Mark_ref all = VALUE(lent_Vec_Mark_ref, lent_Vec_Mark_as_ref, marks);
	CHECK(status == 0 && LEN(all) == 2 && VALUE(uint32_t, lent_marked, all) == 7);
	lent_Vec_Mark *others = VALUE(lent_Vec_Mark *, lent_Vec_Mark_clone, all);
	CHECK(status == 0 && VALUE(lent_option_Mark, lent_Vec_Mark_pop, others).some && VALUE(lent_option_Mark, lent_Vec_Mark_pop, others).some);
	CHECK(!VALUE(lent_option_Mark, lent_Vec_Mark_pop, others).some && status == 0);
	CHECK(lent_Vec_Mark_push(others, VALUE(lent_Mark, lent_Vec_Mark_get, all, 1)) == SNEK_STATUS_OK);
	CHECK(VALUE(uint32_t, lent_marked, VALUE(lent_Vec_Mark_ref, lent_Vec_Mark_as_ref, others)) == 4 && status == 0);
	lent_Vec_Mark_free(others);
	CHECK(VALUE(uint32_t, lent_taken, marks) == 7 && status == 0);
	FAILS(lent_marked(all, &(uint32_t){0}), SNEK_STATUS_OUTLIVED);
	lent_Vec_Mark_free(marks);
	lent_Bytes *bytes = lent_Bytes_zeroed(2);
	lent_Bytes_mut place = VALUE(lent_Bytes_mut, lent_Bytes_as_mut, bytes);
	lent_hold held = {0};
	CHECK(lent_Bytes_mut_hold(place, &held) == 0);
	((uint8_t *)lent_hold_ptr(&held))[0] = 1;
	CHECK(lent_hold_release(&held) == 0);
	CHECK(status == 0 && SAYS(VALUE(lent_Bytes_ref, lent_Bytes_as_ref, bytes), "\1\0"));
	const lent_Bytes_ref whole = VALUE(lent_Bytes_ref, lent_Bytes_as_ref, bytes);
	CHECK(lent_Bytes_ref_hold(whole, &held) == 0 && lent_hold_len(&held) == 2 && lent_hold_release(&held) == 0);
	lent_Bytes *same = VALUE(lent_Bytes *, lent_Bytes_clone, whole);
	CHECK(VALUE(bool, lent_Bytes_eq, whole, VALUE(lent_Bytes_ref, lent_Bytes_as_ref, same)) && !VALUE(bool, lent_Bytes_eq, whole, BYTES(lent, "\1")));
	CHECK(VALUE(uint64_t, lent_Bytes_hash, whole) == VALUE(uint64_t, lent_Bytes_hash, VALUE(lent_Bytes_ref, lent_Bytes_as_ref, same)) && status == 0);
	lent_Bytes_free(same);
	lent_Bytes_free(bytes);
}

snek_status lent_Tally_callback_check(const lent_Tally *);
static bool gives_back(void *data, lent_Tally *tally, lent_Tally **out, lent_Refused *err) {
	if (data) {
		lent_Tally_free(tally);
		*err = LENT_REFUSED_UNKNOWN;
		return false;
	}
	*out = tally;
	return true;
}
static lent_Tally *tally_of(lent_Bytes_ref bytes) {
	lent_Page *page = VALUE(lent_Page *, lent_Page_new, bytes);
	lent_Tally *made = VALUE(lent_Tally *, lent_Tally_new, page);
	lent_Page_free(page);
	CHECK(status == 0);
	return made;
}
// What isn't `Sync` and may not be there, or goes through a callback.
static void maybe(void) {
	CHECK(VALUE(size_t, lent_ended, NULL) == 0 && status == 0);
	lent_Tally *tally = tally_of(BYTES(lent, "abc"));
	CHECK(status == 0 && lent_Tally_callback_check(tally) == 0);
	// What it lends stands in the way until C is done with it, and it keeps the value then.
	lent_hold held = {0};
	const lent_Page_ref page = VALUE(lent_Page_ref, lent_Tally_page, VALUE(lent_Tally_ref, lent_Tally_as_ref, tally));
	CHECK(lent_Bytes_ref_hold(VALUE(lent_Bytes_ref, lent_Page_bytes, page), &held) == 0 && status == 0);
	FAILS(lent_ended(tally, &(size_t){0}), SNEK_STATUS_BORROWED);
	CHECK(lent_Tally_callback_check(tally) == SNEK_STATUS_BORROWED);
	CHECK(lent_hold_release(&held) == 0);
	CHECK(VALUE(size_t, lent_ended, tally) == 3 && status == 0);
	FAILS(lent_ended(tally, &(size_t){0}), SNEK_STATUS_MOVED);
	CHECK(lent_Tally_callback_check(tally) == SNEK_STATUS_MOVED && lent_Tally_callback_check(NULL) == SNEK_STATUS_MOVED);
	lent_Tally_free(tally);

	size_t count = 0;
	lent_Refused why = 0;
	tally = tally_of(BYTES(lent, "ab"));
	CHECK(VALUE(bool, lent_handed, tally, gives_back, NULL, &count, &why) && count == 2 && status == 0);
	lent_Tally_free(tally);
	tally = tally_of(BYTES(lent, "ab"));
	CHECK(!VALUE(bool, lent_handed, tally, gives_back, &count, &count, &why) && why == LENT_REFUSED_UNKNOWN && status == 0);
	lent_Tally_free(tally);
}

// Only the header of C++ declares these, which asks them whether the library may take what a callback returns.
snek_status boundary_Bytes_callback_check(const boundary_Bytes *);
snek_status boundary_Message_callback_check(const boundary_Message *);
snek_status boundary_String_callback_check(const boundary_String *);
static void returned(void) {
	boundary_Bytes *bytes = VALUE(boundary_Bytes *, boundary_Bytes_clone, BYTES(boundary, "ab"));
	const boundary_Bytes_ref lent = VALUE(boundary_Bytes_ref, boundary_Bytes_as_ref, bytes);
	boundary_hold held = {0};
	CHECK(status == 0 && boundary_Bytes_ref_hold(lent, &held) == 0);
	CHECK(boundary_Bytes_callback_check(bytes) == SNEK_STATUS_BORROWED);
	CHECK(boundary_hold_release(&held) == 0 && boundary_Bytes_callback_check(bytes) == 0);
	// The library gets it alone, so what was lent before is over.
	FAILS(boundary_hash(lent, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	CHECK(boundary_Bytes_callback_check(NULL) == SNEK_STATUS_MOVED);

	boundary_String_ref text;
	CHECK(boundary_String_view("text", 4, &text));
	boundary_String *name = VALUE(boundary_String *, boundary_String_clone, text);
	CHECK(boundary_String_callback_check(name) == 0);
	boundary_Kind *kind = VALUE(boundary_Kind *, boundary_Kind_new_tagged, name);
	CHECK(status == 0 && boundary_String_callback_check(name) == SNEK_STATUS_MOVED);
	boundary_Message *message = VALUE(boundary_Message *, boundary_Message_new, text, (boundary_array_u8_4){{1, 2, 3, 4}});
	CHECK(status == 0 && boundary_Message_callback_check(message) == 0);
	boundary_Message_free(message);
	boundary_Kind_free(kind);
	boundary_String_free(name);
	boundary_Bytes_free(bytes);
}

// One that isn't `Sync` can go to another thread.
static void *elsewhere(void *counter) {
	snek_status status = 0;
	CHECK(VALUE(uint32_t, boundary_Counter_add, VALUE(boundary_Counter_ref, boundary_Counter_as_ref, counter), 2) == 3 && status == 0);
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
		uint64_t hash = TRY_VALUE(uint64_t, boundary_hash, *lent);
		CHECK(status == SNEK_STATUS_OUTLIVED || status == SNEK_STATUS_EXCLUSIVE || (status == 0 && hash == 7 * 31));
		if (n == 0) users++;
	}
	return NULL;
}
// Ends what another thread held.
static boundary_hold held;
static void *releases(void *data) {
	(void)data;
	CHECK(boundary_hold_release(&held) == 0);
	return NULL;
}
// Many free a handle while another thread holds its value, so either may be the last.
struct both {
	boundary_Bytes_ref lent;
	boundary_hold held;
	atomic_bool *go;
};
static void *releases_once(void *data) {
	struct both *it = data;
	while (!atomic_load(it->go)) sched_yield();
	CHECK(boundary_hold_release(&it->held) == 0);
	return NULL;
}
static void races(void) {
	for (int n = 0; n < 500; n++) {
		boundary_Journal *journal = journal_of(7);
		atomic_bool go = false;
		struct both it = {.lent = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal)), .go = &go};
		status = boundary_Bytes_ref_hold(it.lent, &it.held);
		CHECK(status == 0);
		pthread_t thread;
		CHECK(pthread_create(&thread, NULL, releases_once, &it) == 0);
		atomic_store(&go, true);
		boundary_Journal_free(journal);
		CHECK(pthread_join(thread, NULL) == 0);
		FAILS(boundary_hash(it.lent, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	}
}
// What borrows keeps its lender as it was. A lender that is freed before stays until then, but no more is read of it.
static void keeps(void) {
	boundary_Journal *journal = journal_of(7);
	CHECK(boundary_Journal_push(journal, 8) == SNEK_STATUS_OK);
	boundary_Reader *reader = VALUE(boundary_Reader *, boundary_Journal_reader, journal);
	CHECK(status == 0);
	FAILS(boundary_Journal_push(journal, 9), SNEK_STATUS_BORROWED);
	FAILS(boundary_Journal_finish(journal, &(uint64_t){0}), SNEK_STATUS_BORROWED);
	CHECK(SAYS(VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal)), "\7\10"));
	boundary_option_u8 next = VALUE(boundary_option_u8, boundary_Reader_next, reader);
	CHECK(status == 0 && next.some && next.value == 7);
	// What it lends is the journal's, and lasts without it.
	boundary_Bytes_ref rest = VALUE(boundary_Bytes_ref, boundary_Reader_rest, VALUE(boundary_Reader_ref, boundary_Reader_as_ref, reader));
	CHECK(status == 0 && SAYS(rest, "\10"));
	next = VALUE(boundary_option_u8, boundary_Reader_next, reader);
	CHECK(status == 0 && next.some && next.value == 8 && !VALUE(boundary_option_u8, boundary_Reader_next, reader).some && status == 0);
	boundary_Reader_free(reader);
	CHECK(VALUE(uint64_t, boundary_hash, rest) == VALUE(uint64_t, boundary_hash, BYTES(boundary, "\10")) && status == 0);
	CHECK(boundary_Journal_push(journal, 9) == SNEK_STATUS_OK);
	CHECK(status == 0);
	FAILS(boundary_hash(rest, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);

	// AddressSanitizer sees that the bytes are there, and that the reader's end frees them.
	reader = VALUE(boundary_Reader *, boundary_Journal_reader, journal);
	rest = VALUE(boundary_Bytes_ref, boundary_Reader_rest, VALUE(boundary_Reader_ref, boundary_Reader_as_ref, reader));
	CHECK(status == 0);
	boundary_Journal_free(journal);
	CHECK(SAYS(rest, "\7\10\11"));
	FAILS(boundary_Reader_next(reader, &(boundary_option_u8){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_Reader_rest(VALUE(boundary_Reader_ref, boundary_Reader_as_ref, reader), &(boundary_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_hash(rest, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Reader_free(reader);
	boundary_Reader_free(NULL);
	ABORTS(boundary_Reader_next(NULL, &(boundary_option_u8){0}));
	ABORTS(boundary_Reader_rest((boundary_Reader_ref){0}, &(boundary_Bytes_ref){0}));
	ABORTS(boundary_Journal_reader(NULL, &(boundary_Reader *){0}));

	// Nor may an empty lender change.
	journal = boundary_Journal_new();
	reader = VALUE(boundary_Reader *, boundary_Journal_reader, journal);
	FAILS(boundary_Journal_push(journal, 1), SNEK_STATUS_BORROWED);
	CHECK(!VALUE(boundary_option_u8, boundary_Reader_next, reader).some && status == 0);
	boundary_Reader_free(reader);
	(void)VALUE(uint64_t, boundary_Journal_finish, journal);
	CHECK(status == 0);
	FAILS(boundary_Journal_reader(journal, &(boundary_Reader *){0}), SNEK_STATUS_MOVED);
	boundary_Journal_free(journal);

	// A clone borrows for itself.
	boundary_Bytes *bytes = VALUE(boundary_Bytes *, boundary_Bytes_clone, BYTES(boundary, "\4ab"));
	boundary_Slip *slip = VALUE(boundary_Slip *, boundary_slip, bytes);
	boundary_Slip *other = VALUE(boundary_Slip *, boundary_Slip_clone, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, slip));
	CHECK(status == 0);
	boundary_Slip_free(slip);
	FAILS(boundary_Bytes_as_mut(bytes, &(boundary_Bytes_mut){0}), SNEK_STATUS_BORROWED);
	boundary_Bytes_ref to = VALUE(boundary_Bytes_ref, boundary_Slip_get_written_to, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, other));
	CHECK(status == 0 && SAYS(to, "ab"));
	// A call that takes it ends its borrow.
	(void)VALUE(uint64_t, boundary_slip_number, other);
	CHECK(status == 0);
	FAILS(boundary_slip_number(other, &(uint64_t){0}), SNEK_STATUS_MOVED);
	// What borrows is checked by the call that uses it, and not yet by `as_ref`.
	FAILS(boundary_Slip_which(VALUE(boundary_Slip_ref, boundary_Slip_as_ref, other), &(boundary_Slip_Kind){0}), SNEK_STATUS_MOVED);
	FAILS(boundary_Slip_clone(VALUE(boundary_Slip_ref, boundary_Slip_as_ref, other), &(boundary_Slip *){0}), SNEK_STATUS_MOVED);
	CHECK(LEN(VALUE(boundary_Bytes_mut, boundary_Bytes_as_mut, bytes)) == 3 && status == 0);
	FAILS(boundary_hash(to, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Slip_free(other);
	// Freeing the clone's lender leaves the last clone.
	slip = VALUE(boundary_Slip *, boundary_Slip_new_written, bytes, (boundary_Stamp){.is_paid = true, .day = 3});
	other = VALUE(boundary_Slip *, boundary_Slip_clone, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, slip));
	CHECK(status == 0);
	boundary_Bytes_free(bytes);
	boundary_Slip_free(slip);
	FAILS(boundary_Slip_clone(VALUE(boundary_Slip_ref, boundary_Slip_as_ref, other), &(boundary_Slip *){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_slip_number(other, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Slip_free(other);

	// One that borrows nothing has no lender, and gives none of the bytes: that is all zeros.
	slip = boundary_Slip_new_blank();
	to = VALUE(boundary_Bytes_ref, boundary_Slip_get_written_to, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, slip));
	CHECK(status == 0 && !boundary_Bytes_ref_is_some(to));
	CHECK(VALUE(boundary_Slip_Kind, boundary_Slip_which, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, slip)) == BOUNDARY_SLIP_KIND_BLANK && status == 0);
	boundary_Slip_free(slip);
}

// Threads use what borrows while another frees its lender. Each call is right or refused, and whoever ends last frees the bytes.
struct kept {
	boundary_Journal *journal;
	boundary_Reader *reader, *other;
	boundary_Bytes *bytes;
	boundary_Slip *slip;
	atomic_bool go;
	atomic_int sum;
};
static void begins(struct kept *it) {
	while (!atomic_load(&it->go)) sched_yield();
}
static void *reads_on(void *data) {
	struct kept *it = data;
	begins(it);
	for (uint8_t last = 0;;) {
		snek_status status = 0;
		const boundary_option_u8 next = TRY_VALUE(boundary_option_u8, boundary_Reader_next, it->reader);
		if (status == SNEK_STATUS_EXCLUSIVE || status == SNEK_STATUS_BORROWED) continue;
		CHECK(status == 0 || status == SNEK_STATUS_OUTLIVED);
		if (status || !next.some) return NULL;
		// Each byte is read once, and in order.
		CHECK(next.value > last);
		last = next.value;
		it->sum += last;
	}
}
static void *looks_on(void *data) {
	struct kept *it = data;
	begins(it);
	for (int n = 0; n < 20; n++) {
		snek_status status = 0;
		const boundary_Bytes_ref rest = TRY_VALUE(boundary_Bytes_ref, boundary_Reader_rest, VALUE(boundary_Reader_ref, boundary_Reader_as_ref, it->reader));
		CHECK(status == 0 || status == SNEK_STATUS_OUTLIVED || status == SNEK_STATUS_EXCLUSIVE);
		if (status) continue;
		boundary_hold held = {0};
		status = boundary_Bytes_ref_hold(rest, &held);
		CHECK(status == 0 || status == SNEK_STATUS_OUTLIVED);
		const size_t len = boundary_hold_len(&held);
		if (len != 0) CHECK(((const uint8_t *)boundary_hold_ptr(&held))[len - 1] == 40);
		CHECK(boundary_hold_release(&held) == (status == 0 ? 0 : SNEK_STATUS_OUTLIVED));
	}
	return NULL;
}
static void *copies(void *data) {
	struct kept *it = data;
	begins(it);
	for (int n = 0; n < 20; n++) {
		snek_status status = 0;
		boundary_Slip *own = TRY_VALUE(boundary_Slip *, boundary_Slip_clone, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, it->slip));
		CHECK((own && status == 0) || (!own && status == SNEK_STATUS_OUTLIVED));
		if (!own) return NULL;
		const boundary_Bytes_ref to = TRY_VALUE(boundary_Bytes_ref, boundary_Slip_get_written_to, VALUE(boundary_Slip_ref, boundary_Slip_as_ref, own));
		CHECK(status == SNEK_STATUS_OUTLIVED || (status == 0 && LEN(to) == 2));
		status = 0;
		if (n % 2) (void)TRY_VALUE(uint64_t, boundary_slip_number, own);
		CHECK(status == 0 || status == SNEK_STATUS_OUTLIVED);
		boundary_Slip_free(own);
	}
	return NULL;
}
static void *frees_reader(void *data) {
	struct kept *it = data;
	begins(it);
	boundary_Reader_free(it->other);
	return NULL;
}
static void *frees_lenders(void *data) {
	struct kept *it = data;
	begins(it);
	boundary_Journal_free(it->journal);
	boundary_Bytes_free(it->bytes);
	return NULL;
}
static void outlives(void) {
	for (int n = 0; n < 400; n++) {
		struct kept it = {.journal = boundary_Journal_new(), .bytes = VALUE(boundary_Bytes *, boundary_Bytes_clone, BYTES(boundary, "\4ab"))};
		for (uint8_t byte = 1; byte <= 40; byte++) CHECK(boundary_Journal_push(it.journal, byte) == SNEK_STATUS_OK);
		it.reader = VALUE(boundary_Reader *, boundary_Journal_reader, it.journal);
		it.other = VALUE(boundary_Reader *, boundary_Journal_reader, it.journal);
		it.slip = VALUE(boundary_Slip *, boundary_slip, it.bytes);
		CHECK(status == 0);
		// In every other round nobody frees the lenders meanwhile.
		const bool is_freed = n % 2;
		void *(*const all[])(void *) = {reads_on, reads_on, looks_on, copies, copies, frees_reader, frees_lenders};
		const int count = is_freed ? 7 : 6;
		pthread_t threads[7];
		for (int i = 0; i < count; i++) CHECK(pthread_create(&threads[i], NULL, all[i], &it) == 0);
		atomic_store(&it.go, true);
		for (int i = 0; i < count; i++) CHECK(pthread_join(threads[i], NULL) == 0);
		CHECK(is_freed ? it.sum <= 820 : it.sum == 820);
		if (!is_freed) FAILS(boundary_Journal_push(it.journal, 1), SNEK_STATUS_BORROWED);
		boundary_Reader_free(it.reader);
		boundary_Slip_free(it.slip);
		if (is_freed) continue;
		CHECK(boundary_Journal_push(it.journal, 1) == SNEK_STATUS_OK);
		CHECK(status == 0);
		boundary_Journal_free(it.journal);
		boundary_Bytes_free(it.bytes);
	}
}
// What the caller could once make up, use after its end, or lend twice.
static void misuse(void) {
	// A borrow of a whole value ends with its handle, as one of a part does.
	boundary_Journal *journal = journal_of(7);
	const boundary_Journal_ref whole = VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal);
	CHECK(status == 0 && boundary_Journal_ref_is_some(whole));
	boundary_Journal_free(journal);
	FAILS(boundary_Journal_bytes(whole, &(boundary_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	boundary_Counter *counter = boundary_Counter_new();
	const boundary_Counter_ref alone = VALUE(boundary_Counter_ref, boundary_Counter_as_ref, counter);
	CHECK(VALUE(uint32_t, boundary_Counter_add, alone, 1) == 1 && status == 0);
	boundary_Counter_free(counter);
	FAILS(boundary_Counter_add(alone, 1, &(uint32_t){0}), SNEK_STATUS_OUTLIVED);
	ABORTS(boundary_Journal_bytes((boundary_Journal_ref){0}, &(boundary_Bytes_ref){0}));

	// A hold has one borrow until its release, and nothing after it.
	journal = journal_of(8);
	const boundary_Bytes_ref bytes = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, journal));
	boundary_hold held = {0};
	CHECK(boundary_Bytes_ref_hold((boundary_Bytes_ref){0}, &held) == SNEK_STATUS_OUTLIVED);
	CHECK(boundary_hold_release(&held) == SNEK_STATUS_OUTLIVED);
	CHECK(boundary_Bytes_ref_hold(bytes, &held) == 0);
	CHECK(boundary_Bytes_ref_hold(BYTES(boundary, "other"), &held) == SNEK_STATUS_BORROWED);
	CHECK(boundary_hold_len(&held) == 1 && *(const uint8_t *)boundary_hold_ptr(&held) == 8);
	CHECK(boundary_hold_release(&held) == 0);
	CHECK(boundary_hold_release(&held) == SNEK_STATUS_OUTLIVED && !boundary_hold_ptr(&held));
	CHECK(boundary_Bytes_ref_hold(bytes, NULL) == SNEK_STATUS_NULL_OUT && boundary_String_ref_hold((boundary_String_ref){0}, NULL) == SNEK_STATUS_NULL_OUT);
	CHECK(boundary_Journal_push(journal, 9) == SNEK_STATUS_OK);
	CHECK(status == 0);
	boundary_Journal_free(journal);

	// A call that changes the caller's own bytes has them alone.
	uint8_t own[8] = {1, 2, 3, 4, 5, 6, 7, 8};
	FAILS(lent_exchange(lent_Bytes_view_mut(own, 8), lent_Bytes_view_mut(own, 8)), SNEK_STATUS_EXCLUSIVE);
	FAILS(lent_exchange(lent_Bytes_view_mut(own, 5), lent_Bytes_view_mut(own + 4, 4)), SNEK_STATUS_EXCLUSIVE);
	FAILS(lent_exchange(lent_Bytes_view_mut(own + 4, 4), lent_Bytes_view_mut(own, 5)), SNEK_STATUS_EXCLUSIVE);
	FAILS(lent_exchange(lent_Bytes_view_mut(own, 8), lent_Bytes_view_mut(own + 3, 1)), SNEK_STATUS_EXCLUSIVE);
	FAILS(lent_copied(lent_Bytes_view_mut(own, 8), lent_Bytes_view(own, 8)), SNEK_STATUS_BORROWED);
	FAILS(lent_copied(lent_Bytes_view_mut(own + 1, 4), lent_Bytes_view(own, 2)), SNEK_STATUS_BORROWED);
	// Bytes that go on past the last address overlap all.
	FAILS(lent_copied(lent_Bytes_view_mut(own, 8), lent_Bytes_view(own, SIZE_MAX)), SNEK_STATUS_BORROWED);
	CHECK(memcmp(own, "\1\2\3\4\5\6\7\10", 8) == 0);
	// Those side by side don't, nor does nothing at all.
	CHECK(lent_exchange(lent_Bytes_view_mut(own, 4), lent_Bytes_view_mut(own + 4, 4)) == SNEK_STATUS_OK);
	CHECK(status == 0 && memcmp(own, "\5\6\7\10\1\2\3\4", 8) == 0);
	CHECK(lent_copied(lent_Bytes_view_mut(own, 4), lent_Bytes_view(own + 4, 4)) == SNEK_STATUS_OK);
	CHECK(status == 0 && memcmp(own, "\1\2\3\4\1\2\3\4", 8) == 0);
	CHECK(lent_copied(lent_Bytes_view_mut(own, 8), lent_Bytes_view(own + 2, 0)) == SNEK_STATUS_OK);
	CHECK(lent_exchange(lent_Bytes_view_mut(own, 8), lent_Bytes_view_mut(NULL, 0)) == SNEK_STATUS_OK);
	CHECK(status == 0);
	// Two handles never share bytes, and the library has its own check for one.
	lent_Bytes *all = VALUE(lent_Bytes *, lent_Bytes_clone, lent_Bytes_view(own, 8));
	const lent_Bytes_mut place = VALUE(lent_Bytes_mut, lent_Bytes_as_mut, all);
	CHECK(status == 0);
	FAILS(lent_exchange(place, place), SNEK_STATUS_BORROWED);
	lent_Bytes_free(all);

	// Text is checked again by each call, as the caller may have changed it since.
	char text[] = "text";
	boundary_String_ref view;
	CHECK(boundary_String_view(text, 4, &view));
	(void)VALUE(uint64_t, boundary_String_hash, view);
	CHECK(status == 0);
	text[1] = (char)0xff;
	FAILS(boundary_String_hash(view, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	FAILS(boundary_String_clone(view, &(boundary_String *){0}), SNEK_STATUS_OUTLIVED);
	CHECK(boundary_String_ref_hold(view, &held) == SNEK_STATUS_OUTLIVED);

	// Nothing lends on what the caller only shows it, as no one could tell when that ends.
	FAILS(lent_same(lent_Bytes_view(own, 8), &(lent_Bytes_ref){0}), SNEK_STATUS_OUTLIVED);
	all = VALUE(lent_Bytes *, lent_Bytes_clone, lent_Bytes_view(own, 8));
	CHECK(AT(VALUE(lent_Bytes_ref, lent_same, VALUE(lent_Bytes_ref, lent_Bytes_as_ref, all))) == AT(VALUE(lent_Bytes_ref, lent_Bytes_as_ref, all)) && status == 0);
	lent_Bytes_free(all);
}

static void threads(void) {
	boundary_Counter *counter = boundary_Counter_new();
	CHECK(VALUE(uint32_t, boundary_Counter_add, VALUE(boundary_Counter_ref, boundary_Counter_as_ref, counter), 1) == 1);
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, elsewhere, counter) == 0);
	CHECK(pthread_join(thread, NULL) == 0);

	shared = journal_of(0);
	const boundary_Bytes_ref lent = VALUE(boundary_Bytes_ref, boundary_Journal_bytes, VALUE(boundary_Journal_ref, boundary_Journal_as_ref, shared));
	status = boundary_Bytes_ref_hold(lent, &held);
	CHECK(status == 0 && VALUE(uint64_t, boundary_hash, lent) == 7 * 31);
	FAILS(boundary_Journal_push(shared, 1), SNEK_STATUS_BORROWED);
	CHECK(pthread_create(&thread, NULL, releases, NULL) == 0);
	CHECK(pthread_join(thread, NULL) == 0);
	pthread_t all[4];
	for (int n = 0; n < 4; n++) CHECK(pthread_create(&all[n], NULL, uses, (void *)&lent) == 0);
	// Each has used it once before it changes.
	while (users < 4) sched_yield();
	do {
		status = 0;
		status = boundary_Journal_push(shared, 1);
	} while (status == SNEK_STATUS_BORROWED);
	CHECK(status == 0);
	for (int n = 0; n < 4; n++) CHECK(pthread_join(all[n], NULL) == 0);
	FAILS(boundary_hash(lent, &(uint64_t){0}), SNEK_STATUS_OUTLIVED);
	boundary_Journal_free(shared);
}

int main(void) {
	RUNTIME(boundary, BOUNDARY_CONTRACT);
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
	at = "returned", returned();
	at = "maybe", maybe();
	at = "misuse", misuse();
	at = "threads", threads();
	at = "races", races();
	at = "keeps", keeps();
	at = "outlives", outlives();
	at = "calls", calls(sums);
	at = "lent calls", calls(copies_lent);
	at = "ends", ends();
	return 0;
}
