// What C may do with handles, borrows, loans and threads, over the functions of this crate, and what it may not.
//
// It follows `snek-ffi/replay/handles.c`.

#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdalign.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
#ifdef __GLIBC__
#include <malloc.h>
#include <sys/prctl.h>
#endif

enum { OK, MOVED, EXCLUSIVE, BORROWED, OUTLIVED = 6 };

typedef struct Journal Journal;
typedef struct Reader Reader;
typedef struct Tally Tally;
// Room for what the crate writes there. It hides what that is.
typedef struct {
	alignas(8) uint8_t room[48];
} BytesRef;
typedef struct {
	alignas(8) uint8_t room[32];
} BytesMut;
typedef struct {
	alignas(8) uint8_t room[80];
} Hold;
typedef struct {
	uintptr_t bytes_ref, bytes_mut, hold;
} Rooms;

void rooms(Rooms *);
void bytes_ref_copy(BytesRef *, BytesRef *);
uint32_t bytes_ref_sum(BytesRef *, uint64_t *);
uint32_t bytes_ref_rest(BytesRef *, BytesRef *);
void hold_empty(Hold *);
uint32_t bytes_ref_hold(BytesRef *, Hold *);
uint32_t bytes_mut_enter(BytesMut *, Hold *);
bool hold_bytes(Hold *, uint8_t **, uintptr_t *);
void hold_release(Hold *);
Journal *journal_new(void);
uint32_t journal_free(Journal *);
uint32_t journal_close(const Journal *);
uint32_t journal_push(const Journal *, uint8_t);
uint32_t journal_pushed(const Journal *, uint8_t, BytesRef *);
uint32_t journal_sum(const Journal *, uint64_t *);
uint32_t journal_append(const Journal *, const Journal *);
uint32_t journal_finish(const Journal *, uint64_t *);
uint32_t journal_as_ref(const Journal *, BytesRef *);
uint32_t journal_as_mut(const Journal *, BytesMut *);
Reader *journal_reader(const Journal *, uint32_t *);
uint32_t reader_next(const Reader *, int32_t *);
uint32_t reader_rest(const Reader *, BytesRef *);
uint32_t reader_free(Reader *);
Tally *tally_new(void);
uint32_t tally_add(const Tally *, uint64_t, uint64_t *);
uint32_t tally_as_ref(const Tally *, BytesRef *);
uint32_t tally_as_mut(const Tally *, BytesMut *);
uint32_t tally_free(Tally *);
uint64_t walks(void);

// What C keeps of a borrow, and passes by value: what `snek ffi` declares for each type.
typedef struct {
	const uint8_t *ptr;
	size_t len;
	const void *node;
	uint64_t epoch;
} Lent;
typedef struct {
	uint8_t *ptr;
	size_t len;
	const void *node;
	uint64_t epoch;
} Room;
typedef struct {
	const Journal *ptr;
	size_t len;
	const void *node;
	uint64_t epoch;
} JournalRef;
JournalRef journal_lent(const Journal *, uint32_t *);
Lent journal_bytes(JournalRef, uint32_t *);
uint64_t bytes_total(Lent, uint32_t *);
Lent bytes_rest(Lent, uint32_t *);
Room journal_room(const Journal *, uint32_t *);
void room_fill(Room, uint8_t, uint32_t *);

// What is being tried, for a failure to say.
static const char *at = "the start";

#define CHECK(...) \
	do { \
		if (!(__VA_ARGS__)) { \
			fprintf(stderr, "%s: this isn't so: %s (line %d)\n", at, #__VA_ARGS__, __LINE__); \
			/* What it leaks now says nothing. */ \
			_Exit(1); \
		} \
	} while (0)
#define SAYS(call, status) \
	do { \
		const uint32_t said = (call); \
		if (said != (status)) { \
			fprintf(stderr, "%s: %s says %u, and not %s (line %d)\n", at, #call, said, #status, __LINE__); \
			_Exit(1); \
		} \
	} while (0)

static Journal *journal_of(const char *bytes) {
	Journal *journal = journal_new();
	for (; *bytes; bytes++) SAYS(journal_push(journal, (uint8_t)*bytes), OK);
	return journal;
}
// No bytes add up to it.
#define NONE UINT64_MAX
static uint64_t sum_of(const Journal *journal) {
	uint64_t sum = NONE;
	SAYS(journal_sum(journal, &sum), OK);
	return sum;
}
static uint64_t lent_sum(BytesRef *lent) {
	uint64_t sum = NONE;
	SAYS(bytes_ref_sum(lent, &sum), OK);
	return sum;
}
// Every use of a borrow says so, and none writes anything.
static void is_over(BytesRef *lent, uint32_t why) {
	uint64_t sum = NONE;
	BytesRef rest;
	memset(&rest, 0x5a, sizeof rest);
	const BytesRef before = rest;
	Hold hold;
	hold_empty(&hold);
	SAYS(bytes_ref_sum(lent, &sum), why);
	SAYS(bytes_ref_rest(lent, &rest), why);
	SAYS(bytes_ref_hold(lent, &hold), why);
	CHECK(sum == NONE && memcmp(&rest, &before, sizeof rest) == 0);
}

#if __has_feature(address_sanitizer)
// AddressSanitizer calls these.
int __sanitizer_install_malloc_and_free_hooks(void (*)(const volatile void *, size_t), void (*)(const volatile void *));
static atomic_int made, freed;
static void on_malloc(const volatile void *place, size_t size) {
	(void)place, (void)size;
	made++;
}
static void on_free(const volatile void *place) { freed += place != NULL; }
// What C has the address of is all that a handle takes, and its value is inside. The node keeps its boxes for the next one.
static void allocates(void) {
	SAYS(journal_free(journal_new()), OK);
	CHECK(__sanitizer_install_malloc_and_free_hooks(on_malloc, on_free) > 0);
	Journal *journal = journal_new();
	CHECK(made == 1 && freed == 0);
	SAYS(journal_free(journal), OK);
	CHECK(made == 1 && freed == 1);
	Tally *counts = tally_new();
	CHECK(made == 2 && freed == 1);
	// What it lends takes no more.
	BytesMut loan;
	BytesRef lent;
	SAYS(tally_as_mut(counts, &loan), OK);
	SAYS(tally_as_ref(counts, &lent), OK);
	CHECK(lent_sum(&lent) == 0 && made == 2 && freed == 1);
	SAYS(tally_free(counts), OK);
	CHECK(made == 2 && freed == 2);
}
#else
static void allocates(void) {}
#endif

static void moves(void) {
	uint64_t sum = NONE;
	Journal *journal = journal_of("\7\10");
	BytesRef lent;
	SAYS(journal_as_ref(journal, &lent), OK);
	SAYS(journal_finish(journal, &sum), OK);
	CHECK(sum == 15);
	is_over(&lent, OUTLIVED);
	// An empty shell, which its owner still frees.
	sum = NONE;
	BytesMut loan;
	uint32_t status = OK;
	SAYS(journal_sum(journal, &sum), MOVED);
	SAYS(journal_finish(journal, &sum), MOVED);
	SAYS(journal_push(journal, 7), MOVED);
	SAYS(journal_as_ref(journal, &lent), MOVED);
	SAYS(journal_as_mut(journal, &loan), MOVED);
	SAYS(journal_pushed(journal, 7, &lent), MOVED);
	CHECK(!journal_reader(journal, &status) && status == MOVED);
	CHECK(sum == NONE);
	SAYS(journal_close(journal), OK);
	SAYS(journal_free(journal), OK);

	// A call that is refused takes nothing.
	Journal *one = journal_of("\1"), *other = journal_of("\2");
	status = OK;
	Reader *reader = journal_reader(one, &status);
	CHECK(reader && status == OK);
	SAYS(journal_append(one, other), BORROWED);
	SAYS(journal_append(other, one), BORROWED);
	SAYS(journal_append(other, other), BORROWED);
	CHECK(sum_of(one) == 1 && sum_of(other) == 2);
	SAYS(journal_push(other, 7), OK);
	SAYS(reader_free(reader), OK);
	SAYS(journal_append(one, other), OK);
	CHECK(sum_of(one) == 10);
	SAYS(journal_sum(other, &sum), MOVED);
	SAYS(journal_append(one, other), MOVED);
	SAYS(journal_append(other, one), MOVED);
	SAYS(journal_push(one, 1), OK);
	CHECK(sum_of(one) == 11);
	SAYS(journal_free(one), OK);
	SAYS(journal_free(other), OK);
}

// Closing drops the value now, and leaves the shell.
static void closes(void) {
	Journal *journal = journal_of("\3");
	BytesRef lent;
	SAYS(journal_as_ref(journal, &lent), OK);
	Hold hold;
	hold_empty(&hold);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(journal_close(journal), BORROWED);
	CHECK(lent_sum(&lent) == 3);
	hold_release(&hold);
	SAYS(journal_close(journal), OK);
	is_over(&lent, OUTLIVED);
	SAYS(journal_close(journal), OK);
	uint64_t sum = NONE;
	SAYS(journal_sum(journal, &sum), MOVED);
	SAYS(journal_free(journal), OK);
}

// A reader keeps its journal borrowed until it is freed, and its bytes alive if C frees the journal first.
static void keeps(void) {
	Journal *journal = journal_of("\7\10");
	uint32_t status = OK;
	uint64_t sum = NONE;
	Reader *reader = journal_reader(journal, &status);
	CHECK(reader && status == OK);
	SAYS(journal_push(journal, 9), BORROWED);
	SAYS(journal_finish(journal, &sum), BORROWED);
	SAYS(journal_close(journal), BORROWED);
	CHECK(sum == NONE && sum_of(journal) == 15);
	SAYS(reader_free(reader), OK);
	SAYS(journal_push(journal, 9), OK);

	reader = journal_reader(journal, &status);
	Reader *other = journal_reader(journal, &status);
	BytesRef lent, rest;
	SAYS(journal_as_ref(journal, &lent), OK);
	SAYS(journal_free(journal), OK);
	int32_t next = 0;
	SAYS(reader_next(reader, &next), OK);
	CHECK(next == 7);
	SAYS(reader_free(reader), OK);
	SAYS(reader_next(other, &next), OK);
	SAYS(reader_next(other, &next), OK);
	CHECK(next == 8);
	SAYS(reader_rest(other, &rest), OK);
	CHECK(lent_sum(&rest) == 9);
	SAYS(reader_next(other, &next), OK);
	CHECK(next == 9);
	is_over(&rest, OUTLIVED);
	SAYS(reader_next(other, &next), OK);
	CHECK(next == -1);
	SAYS(reader_rest(other, &rest), OK);
	CHECK(lent_sum(&rest) == 0);
	SAYS(reader_free(other), OK);
	is_over(&rest, OUTLIVED);
	is_over(&lent, OUTLIVED);
}

// What C frees during a hold goes when the last one ends. LeakSanitizer sees that it does.
static void parks(void) {
	Journal *journal = journal_of("\7\10");
	uint32_t status = OK;
	BytesRef lent, rest;
	Hold hold, other;
	hold_empty(&hold), hold_empty(&other);
	SAYS(journal_as_ref(journal, &lent), OK);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(bytes_ref_hold(&lent, &other), OK);
	SAYS(journal_free(journal), BORROWED);
	is_over(&lent, OUTLIVED);
	hold_release(&hold);
	hold_release(&other);

	// A reader is one more owner. The last use goes on after both are freed.
	journal = journal_of("\7\10");
	Reader *reader = journal_reader(journal, &status);
	SAYS(journal_as_ref(journal, &lent), OK);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(journal_free(journal), OK);
	SAYS(reader_free(reader), BORROWED);
	hold_release(&hold);

	// What the hold ends is the reader, whose end frees the journal.
	journal = journal_of("\7\10");
	reader = journal_reader(journal, &status);
	SAYS(reader_rest(reader, &rest), OK);
	SAYS(bytes_ref_hold(&rest, &hold), OK);
	SAYS(journal_free(journal), OK);
	SAYS(reader_free(reader), BORROWED);
	hold_release(&hold);
	is_over(&rest, OUTLIVED);

	// One that isn't Sync, and a hold that has a loan alone.
	uint64_t sum = NONE;
	Tally *counts = tally_new();
	BytesMut loan;
	SAYS(tally_add(counts, 5, &sum), OK);
	SAYS(tally_as_mut(counts, &loan), OK);
	SAYS(bytes_mut_enter(&loan, &hold), OK);
	SAYS(tally_free(counts), BORROWED);
	hold_release(&hold);
}

static void borrows(void) {
	Journal *journal = journal_of("\7\10");
	BytesRef lent, copy, rest;
	SAYS(journal_as_ref(journal, &lent), OK);
	bytes_ref_copy(&lent, &copy);
	SAYS(bytes_ref_rest(&copy, &rest), OK);
	CHECK(lent_sum(&lent) == 15 && lent_sum(&copy) == 15 && lent_sum(&rest) == 8);
	// Shared uses end nothing.
	CHECK(sum_of(journal) == 15 && lent_sum(&rest) == 8);

	// Any number of holds, one of a part among them. Each keeps the journal borrowed.
	Hold holds[3];
	for (int n = 0; n < 3; n++) hold_empty(&holds[n]);
	SAYS(bytes_ref_hold(&lent, &holds[0]), OK);
	SAYS(bytes_ref_hold(&copy, &holds[1]), OK);
	SAYS(bytes_ref_hold(&rest, &holds[2]), OK);
	for (int n = 0; n < 3; n++) {
		SAYS(journal_push(journal, 9), BORROWED);
		CHECK(lent_sum(&copy) == 15);
		hold_release(&holds[n]);
	}
	// The room can take another one.
	SAYS(bytes_ref_hold(&rest, &holds[0]), OK);
	SAYS(journal_push(journal, 9), BORROWED);
	hold_release(&holds[0]);
	SAYS(journal_push(journal, 9), OK);
	is_over(&lent, OUTLIVED);
	is_over(&copy, OUTLIVED);
	is_over(&rest, OUTLIVED);
	SAYS(journal_as_ref(journal, &lent), OK);
	CHECK(lent_sum(&lent) == 24);
	SAYS(journal_free(journal), OK);
	is_over(&lent, OUTLIVED);

	// What takes the place of what is gone isn't what was lent.
	for (int n = 0; n < 200; n++) {
		journal = journal_of("\1");
		is_over(&lent, OUTLIVED);
		SAYS(journal_as_ref(journal, &rest), OK);
		CHECK(lent_sum(&rest) == 1);
		SAYS(journal_free(journal), OK);
		is_over(&rest, OUTLIVED);
	}
}

// C writes through a loan until something else uses what lent it.
static void loans(void) {
	Journal *journal = journal_of("\1\2\3");
	uint8_t *place = NULL;
	uintptr_t len = 77;
	BytesMut loan;
	BytesRef lent;
	SAYS(journal_as_ref(journal, &lent), OK);
	Hold hold, other;
	hold_empty(&hold), hold_empty(&other);
	// A shared hold has nothing to write to.
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	CHECK(!hold_bytes(&hold, &place, &len) && !place && len == 77);
	hold_release(&hold);
	SAYS(journal_as_mut(journal, &loan), OK);
	is_over(&lent, OUTLIVED);
	// Whoever holds it has the journal alone.
	SAYS(bytes_mut_enter(&loan, &hold), OK);
	CHECK(hold_bytes(&hold, &place, &len) && len == 3 && memcmp(place, "\1\2\3", 3) == 0);
	place[1] = 9;
	place[2] = 10;
	uint64_t sum = NONE;
	SAYS(bytes_mut_enter(&loan, &other), BORROWED);
	SAYS(journal_sum(journal, &sum), EXCLUSIVE);
	SAYS(journal_push(journal, 1), BORROWED);
	SAYS(journal_close(journal), BORROWED);
	CHECK(sum == NONE);
	hold_release(&hold);
	// It leads to the same bytes again.
	uint8_t *again = NULL;
	SAYS(bytes_mut_enter(&loan, &hold), OK);
	CHECK(hold_bytes(&hold, &again, &len) && again == place && len == 3 && again[2] == 10);
	hold_release(&hold);
	// This ends it.
	CHECK(sum_of(journal) == 20);
	SAYS(bytes_mut_enter(&loan, &hold), OUTLIVED);
	// So does another loan, and dropping what lent it.
	BytesMut newer;
	SAYS(journal_as_mut(journal, &loan), OK);
	SAYS(journal_as_mut(journal, &newer), OK);
	SAYS(bytes_mut_enter(&loan, &hold), OUTLIVED);
	SAYS(bytes_mut_enter(&newer, &hold), OK);
	hold_release(&hold);
	SAYS(journal_free(journal), OK);
	SAYS(bytes_mut_enter(&newer, &hold), OUTLIVED);
}

// A call that has the value alone may lend a part of it, which any number read until the next one.
static void views(void) {
	Journal *journal = journal_of("\1\2");
	uint64_t sum = NONE;
	BytesRef old, lent, rest;
	SAYS(journal_as_ref(journal, &old), OK);
	SAYS(journal_pushed(journal, 3, &lent), OK);
	is_over(&old, OUTLIVED);
	CHECK(lent_sum(&lent) == 6);
	SAYS(bytes_ref_rest(&lent, &rest), OK);
	Hold hold, other;
	hold_empty(&hold), hold_empty(&other);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(bytes_ref_hold(&rest, &other), OK);
	CHECK(lent_sum(&rest) == 5);
	SAYS(journal_sum(journal, &sum), EXCLUSIVE);
	SAYS(journal_push(journal, 9), BORROWED);
	CHECK(sum == NONE);
	hold_release(&hold);
	hold_release(&other);
	CHECK(lent_sum(&lent) == 6);
	SAYS(journal_pushed(journal, 4, &old), OK);
	is_over(&lent, OUTLIVED);
	is_over(&rest, OUTLIVED);
	CHECK(lent_sum(&old) == 10);
	CHECK(sum_of(journal) == 10);
	is_over(&old, OUTLIVED);
	SAYS(journal_free(journal), OK);

	// So may one of a value that isn't `Sync`, and its next use ends that.
	Tally *counts = tally_new();
	BytesMut loan;
	SAYS(tally_add(counts, 7, &sum), OK);
	SAYS(tally_as_ref(counts, &lent), OK);
	CHECK(lent_sum(&lent) == 7);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(tally_add(counts, 1, &sum), BORROWED);
	SAYS(tally_as_mut(counts, &loan), BORROWED);
	CHECK(sum == 7);
	hold_release(&hold);
	SAYS(tally_add(counts, 1, &sum), OK);
	CHECK(sum == 8);
	is_over(&lent, OUTLIVED);
	SAYS(tally_as_mut(counts, &loan), OK);
	uint8_t *place = NULL;
	uintptr_t len = 0;
	SAYS(bytes_mut_enter(&loan, &hold), OK);
	CHECK(hold_bytes(&hold, &place, &len) && len == 2 && place[0] == 7);
	place[0] = 20;
	SAYS(tally_add(counts, 1, &sum), BORROWED);
	hold_release(&hold);
	SAYS(tally_as_ref(counts, &lent), OK);
	CHECK(lent_sum(&lent) == 21);
	SAYS(bytes_mut_enter(&loan, &hold), OUTLIVED);
	SAYS(tally_free(counts), OK);
	is_over(&lent, OUTLIVED);
}

// A borrow that a thread uses while others take what lent it is one of what was there, or fails.
static Journal *shared;
static atomic_int users;
static void *uses(void *data) {
	BytesRef lent;
	bytes_ref_copy(data, &lent);
	for (int n = 0; n < 2000; n++) {
		uint64_t sum = NONE;
		const uint32_t status = bytes_ref_sum(&lent, &sum);
		CHECK((status == OUTLIVED && sum == NONE) || (status == EXCLUSIVE && sum == NONE) || (status == OK && sum == 7));
		if (n == 0) users++;
	}
	return NULL;
}
static void *releases(void *hold) {
	hold_release(hold);
	return NULL;
}
static Tally *tally;
static atomic_uint_fast64_t added;
static void *adds(void *data) {
	(void)data;
	for (int n = 0; n < 2000; n++) {
		uint64_t sum = NONE;
		const uint32_t status = tally_add(tally, 1, &sum);
		CHECK((status == BORROWED && sum == NONE) || (status == OK && sum != NONE));
		added += status == OK;
	}
	return NULL;
}
static void *frees(void *journal) {
	SAYS(journal_free(journal), OK);
	return NULL;
}
// Many make, lend, use and free journals of their own at once, so what is over is reused on another thread.
static void *reuses(void *data) {
	BytesRef *old = data;
	for (int n = 0; n < 500; n++) {
		Journal *journal = journal_of("\1\2");
		BytesRef lent;
		SAYS(journal_as_ref(journal, &lent), OK);
		CHECK(lent_sum(&lent) == 3);
		uint64_t sum = NONE;
		SAYS(bytes_ref_sum(old, &sum), OUTLIVED);
		SAYS(journal_free(journal), OK);
		SAYS(bytes_ref_sum(&lent, &sum), OUTLIVED);
		*old = lent;
	}
	return NULL;
}
#define THREADS 4
// The first handles of the process, so these threads start the pool of nodes at once.
static atomic_int ready;
static void *makes_one(void *data) {
	(void)data;
	Journal *journal = journal_of("\3");
	ready++;
	while (ready < THREADS) sched_yield();
	SAYS(journal_free(journal), OK);
	return NULL;
}
static void starts(void) {
	pthread_t all[THREADS];
	for (int n = 0; n < THREADS; n++) CHECK(pthread_create(&all[n], NULL, makes_one, NULL) == 0);
	for (int n = 0; n < THREADS; n++) CHECK(pthread_join(all[n], NULL) == 0);
	// All of their nodes are for others now.
	Journal *again[THREADS];
	for (int n = 0; n < THREADS; n++) again[n] = journal_of("\1\2");
	for (int n = 0; n < THREADS; n++) {
		BytesRef lent;
		SAYS(journal_as_ref(again[n], &lent), OK);
		CHECK(lent_sum(&lent) == 3);
		SAYS(journal_free(again[n]), OK);
	}
}
static void threads(void) {
	pthread_t all[THREADS];
	shared = journal_of("\7");
	BytesRef lent;
	SAYS(journal_as_ref(shared, &lent), OK);
	Hold hold;
	hold_empty(&hold);
	SAYS(bytes_ref_hold(&lent, &hold), OK);
	SAYS(journal_push(shared, 1), BORROWED);
	CHECK(pthread_create(&all[0], NULL, releases, &hold) == 0);
	CHECK(pthread_join(all[0], NULL) == 0);
	for (int n = 0; n < THREADS; n++) CHECK(pthread_create(&all[n], NULL, uses, &lent) == 0);
	// Each has used it once before it changes.
	while (users < THREADS) sched_yield();
	uint32_t status;
	while ((status = journal_push(shared, 1)) == BORROWED) sched_yield();
	SAYS(status, OK);
	for (int n = 0; n < THREADS; n++) CHECK(pthread_join(all[n], NULL) == 0);
	is_over(&lent, OUTLIVED);

	// One that isn't `Sync` has one call at a time, on any thread, and loses none that it took.
	tally = tally_new();
	for (int n = 0; n < THREADS; n++) CHECK(pthread_create(&all[n], NULL, adds, NULL) == 0);
	for (int n = 0; n < THREADS; n++) CHECK(pthread_join(all[n], NULL) == 0);
	uint64_t sum = NONE;
	SAYS(tally_add(tally, 1, &sum), OK);
	CHECK(added > 0 && sum == added + 1);
	SAYS(tally_free(tally), OK);

	SAYS(journal_as_ref(shared, &lent), OK);
	CHECK(pthread_create(&all[0], NULL, frees, shared) == 0);
	CHECK(pthread_join(all[0], NULL) == 0);
	BytesRef old[THREADS];
	for (int n = 0; n < THREADS; n++) {
		bytes_ref_copy(&lent, &old[n]);
		CHECK(pthread_create(&all[n], NULL, reuses, &old[n]) == 0);
	}
	for (int n = 0; n < THREADS; n++) CHECK(pthread_join(all[n], NULL) == 0);
}

// No borrow has elements at null without a lender. Ours would take one as none, and say that it was moved.
static void bytes_missing(void) {
	uint32_t why = 0;
	(void)bytes_total((Lent){NULL, 4, NULL, 0}, &why);
}
static void journal_missing(void) {
	uint32_t why = 0;
	(void)journal_bytes((JournalRef){NULL, 4, NULL, 0}, &why);
}
static void aborts(void (*call)(void)) {
	const pid_t child = fork();
	CHECK(child >= 0);
	if (child == 0) {
		call();
		_Exit(0);
	}
	int status;
	CHECK(waitpid(child, &status, 0) == child);
	CHECK(WIFSIGNALED(status) && WTERMSIG(status) == SIGABRT);
}

// A borrow is a struct of C's own.
static void passes(void) {
	uint32_t why = 0;
	Journal *journal = journal_new();
	for (uint8_t byte = 1; byte <= 3; byte++) SAYS(journal_push(journal, byte), OK);
	JournalRef own = journal_lent(journal, &why);
	CHECK(why == 0 && own.node);
	const Lent all = journal_bytes(own, &why), rest = bytes_rest(all, &why);
	CHECK(why == 0 && all.len == 3 && all.ptr[0] == 1 && all.node && rest.ptr == all.ptr + 1 && rest.len == 2);
	CHECK(rest.node == all.node && rest.epoch == all.epoch);
	CHECK(bytes_total(all, &why) == 6 && bytes_total(rest, &why) == 5 && bytes_total(all, &why) == 6 && why == 0);
	// C's own bytes have no lender.
	const uint8_t bytes[] = {4, 5};
	const Lent view = {bytes, 2, NULL, 0}, last = bytes_rest(view, &why);
	CHECK(bytes_total(view, &why) == 9 && last.ptr == bytes + 1 && last.len == 1 && !last.node && why == 0);
	CHECK(bytes_total((Lent){NULL, 0, NULL, 0}, &why) == 0 && why == MOVED);
	(void)journal_bytes((JournalRef){NULL, 0, NULL, 0}, &why);
	CHECK(why == MOVED);
	// An address without a node is no borrow, even that of a handle.
	why = 0;
	CHECK(!journal_bytes((JournalRef){journal, 0, NULL, 0}, &why).ptr && why == MOVED);
	aborts(bytes_missing), aborts(journal_missing);
	// None from here is none again, whatever the stack had where its length goes.
	const Lent none = journal_bytes((JournalRef){NULL, 0, NULL, 0}, &why);
	CHECK(!none.ptr && none.len == 0 && !none.node && none.epoch == 0);
	why = 0;
	CHECK(bytes_total(none, &why) == 0 && why == MOVED);

	why = 0;
	Room room = journal_room(journal, &why);
	CHECK(why == 0 && room.ptr == all.ptr && room.len == 3);
	room_fill(room, 7, &why);
	CHECK(why == 0 && room.ptr[2] == 7);
	room.ptr[2] = 1;
	CHECK(bytes_total(rest, &why) == 0 && why == OUTLIVED);
	CHECK(!journal_bytes(own, &why).ptr && why == OUTLIVED);
	why = 0;
	own = journal_lent(journal, &why);
	CHECK(bytes_total(journal_bytes(own, &why), &why) == 15 && why == 0);
	room_fill(room, 8, &why);
	CHECK(why == OUTLIVED);
	why = 0;
	uint8_t mine[] = {1, 1};
	room_fill((Room){mine, 2, NULL, 0}, 9, &why);
	CHECK(why == 0 && mine[1] == 9);
	const Lent late = journal_bytes(own, &why);
	SAYS(journal_free(journal), OK);
	CHECK(why == 0 && bytes_total(late, &why) == 0 && why == OUTLIVED);
	why = 0;
	CHECK(!journal_bytes(own, &why).ptr && why == OUTLIVED);
}

#if __has_feature(address_sanitizer)
size_t __sanitizer_get_current_allocated_bytes(void);
#endif
// How many bytes are allocated now, or none if this system doesn't say.
static size_t in_use(void) {
#if __has_feature(address_sanitizer)
	return __sanitizer_get_current_allocated_bytes();
#elif defined __GLIBC__
	const struct mallinfo2 all = mallinfo2();
	return all.uordblks + all.hblkhd;
#else
	return 0;
#endif
}
// How many bytes of memory the process has, once the allocator gave back what it can. AddressSanitizer keeps what is freed.
static size_t resident(void) {
#if defined __GLIBC__ && !__has_feature(address_sanitizer)
	malloc_trim(0);
	FILE *file = fopen("/proc/self/statm", "r");
	unsigned long pages = 0;
	CHECK(file && fscanf(file, "%*u %lu", &pages) == 1);
	fclose(file);
	return pages * (size_t)sysconf(_SC_PAGESIZE);
#else
	return 0;
#endif
}

// Many handles at once. A lender's boxes go with them, though borrows from before still say that they are over. A bench of 64 bytes
// stays for each 64 of them, and its place in a list. The pool keeps 64 nodes, whose benches may each have a row of 64 boxes.
#define BURST 128000
#define KEPT 128
#define BENCHES (BURST + BURST / 4)
#define POOL (64 * 1024)
static Journal *many[BURST];
static void burst(bool backward, BytesRef *kept, BytesRef *before) {
	for (int n = 0; n < BURST; n++) {
		many[n] = journal_new();
		// Each seat has been given up and has another value now, which these aren't of.
		if (before && n % (BURST / KEPT) == 0) is_over(&before[n / (BURST / KEPT)], OUTLIVED);
		SAYS(journal_as_ref(many[n], &kept[n / (BURST / KEPT)]), OK);
	}
	for (int n = 0; before && n < KEPT; n++) is_over(&before[n], OUTLIVED);
	for (int n = 0; n < KEPT; n++) CHECK(lent_sum(&kept[n]) == 0);
	for (int n = 0; n < BURST; n++) SAYS(journal_free(many[backward ? BURST - 1 - n : n]), OK);
	for (int n = 0; n < KEPT; n++) is_over(&kept[n], OUTLIVED);
}
static void bursts(void) {
	BytesRef old, first[KEPT], second[KEPT], third[KEPT];
	Journal *journal = journal_of("\1");
	SAYS(journal_as_ref(journal, &old), OK);
	SAYS(journal_free(journal), OK);
#ifdef __GLIBC__
	// The kernel would otherwise turn a few pages that stay into 2 MB.
	CHECK(prctl(PR_SET_THP_DISABLE, 1, 0, 0, 0) == 0);
#endif
	// So that these pages aren't new later.
	memset(many, 1, sizeof many);
	const size_t bytes = in_use(), pages = resident();
	burst(false, first, NULL);
	is_over(&old, OUTLIVED);
	const size_t then = in_use();
	CHECK(then <= bytes + BENCHES + POOL);
	// What stays may keep some pages of the allocator's, but few of the 38 MB.
	CHECK(resident() <= pages + (1 << 20));
	// The same seats do for the next ones, so nothing grows.
	burst(true, second, first);
	burst(false, third, second);
	is_over(&old, OUTLIVED);
	CHECK(in_use() <= then + POOL);
	CHECK(resident() <= pages + (1 << 20));
}

int main(void) {
	Rooms need;
	rooms(&need);
	CHECK(need.bytes_ref <= sizeof(BytesRef) && need.bytes_mut <= sizeof(BytesMut) && need.hold <= sizeof(Hold));
	at = "starts", starts();
	// Each answer is the expected one, as nobody else uses these values. The proof says that it is so then, and not that it is so now.
	at = "walks";
	CHECK(walks() == 0);
	at = "allocates", allocates();
	at = "moves", moves();
	at = "closes", closes();
	at = "keeps", keeps();
	at = "parks", parks();
	at = "borrows", borrows();
	at = "loans", loans();
	at = "views", views();
	at = "passes", passes();
	at = "threads", threads();
	at = "bursts", bursts();
	return 0;
}
