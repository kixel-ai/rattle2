// Race completion against cancellation through the generated C async ABI.

#include "lent.h"
#include "test.h"

#include <pthread.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdlib.h>

struct queue {
	pthread_mutex_t lock;
	pthread_cond_t wake;
	lent_work *work;
	bool stop;
	/** Set only while no work is queued. */
	bool is_inline;
};

/** What a callback got. Shutdown returning is what makes the last one safe to read without `done`. */
struct observation {
	atomic_bool done;
	atomic_int calls;
	atomic_bool cancelled;
	atomic_bool error;
	atomic_bool value;
	/** Yields in the callback, so that shutdown has one to wait for. */
	int delay;
};

/** The callback frees this, so a second call is a use after free and a missing one is a leak. */
struct callback_data {
	struct observation *observation;
};

static void finish(struct callback_data *data, bool cancelled, bool error, bool value) {
	struct observation *it = data->observation;
	free(data);
	for (int n = 0; n < it->delay; n++) sched_yield();
	atomic_store_explicit(&it->cancelled, cancelled, memory_order_relaxed);
	atomic_store_explicit(&it->error, error, memory_order_relaxed);
	atomic_store_explicit(&it->value, value, memory_order_relaxed);
	atomic_fetch_add_explicit(&it->calls, 1, memory_order_relaxed);
	atomic_store_explicit(&it->done, true, memory_order_release);
}

static void observe(void *user_data, bool cancelled, lent_Vec_Mark *error, lent_Vec_Mark *value) {
	if (error) lent_Vec_Mark_free(error);
	if (value) lent_Vec_Mark_free(value);
	finish(user_data, cancelled, error != NULL, value != NULL);
}

static void observe_either(void *user_data, bool cancelled, bool error, lent_Vec_Mark *value) {
	if (value) lent_Vec_Mark_free(value);
	finish(user_data, cancelled, error, value != NULL);
}

static void observe_taken(void *user_data, bool cancelled, bool error, lent_option_u32 value) {
	finish(user_data, cancelled, error, value.some);
}

static void dispatch(void *user_data, lent_work *work) {
	struct queue *queue = user_data;
	if (queue->is_inline) {
		lent_work_run(work);
		return;
	}
	pthread_mutex_lock(&queue->lock);
	CHECK(queue->work == NULL);
	queue->work = work;
	pthread_cond_signal(&queue->wake);
	pthread_mutex_unlock(&queue->lock);
}

/** The worker says that it is `waiting` with work, and runs it at `go`. */
struct run {
	struct queue *queue;
	atomic_bool waiting;
	atomic_bool go;
};

static void *worker(void *data) {
	struct run *run = data;
	for (;;) {
		pthread_mutex_lock(&run->queue->lock);
		while (run->queue->work == NULL && !run->queue->stop) pthread_cond_wait(&run->queue->wake, &run->queue->lock);
		lent_work *work = run->queue->work;
		run->queue->work = NULL;
		pthread_mutex_unlock(&run->queue->lock);
		if (work == NULL) return NULL;
		atomic_store_explicit(&run->waiting, true, memory_order_release);
		while (!atomic_load_explicit(&run->go, memory_order_acquire)) sched_yield();
		atomic_store_explicit(&run->go, false, memory_order_relaxed);
		lent_work_run(work);
		atomic_store_explicit(&run->waiting, false, memory_order_release);
	}
}

static void *cancel(void *data) {
	lent_task_cancel(data);
	return NULL;
}

static lent_Vec_Mark *marks(void) {
	lent_Vec_Mark *marks = lent_Vec_Mark_new(1);
	CHECK(marks != NULL);
	CHECK(lent_Vec_Mark_push(marks, lent_Mark_new(7)) == SNEK_STATUS_OK);
	return marks;
}

static struct callback_data *data(struct observation *observation) {
	struct callback_data *data = malloc(sizeof *data);
	CHECK(data != NULL);
	data->observation = observation;
	return data;
}

static lent_task *routed(bool success, struct observation *observation) {
	lent_Vec_Mark *given = marks();
	lent_task *task = NULL;
	CHECK(lent_routed_async(given, success, observe, data(observation), &task) == SNEK_STATUS_OK && task != NULL);
	lent_Vec_Mark_free(given);
	return task;
}

static void hold(struct run *run) {
	while (!atomic_load_explicit(&run->waiting, memory_order_acquire)) sched_yield();
}

static void release(struct run *run) {
	atomic_store_explicit(&run->go, true, memory_order_release);
}

/** Until the worker can take the next. */
static void settle(struct run *run, struct observation *it) {
	while (!atomic_load_explicit(&it->done, memory_order_acquire)) sched_yield();
	while (atomic_load_explicit(&run->waiting, memory_order_acquire)) sched_yield();
}

static bool got(struct observation *it, bool cancelled, bool error, bool value) {
	return atomic_load(&it->calls) == 1 && atomic_load(&it->cancelled) == cancelled && atomic_load(&it->error) == error && atomic_load(&it->value) == value;
}

int main(void) {
	struct queue queue = {.lock = PTHREAD_MUTEX_INITIALIZER, .wake = PTHREAD_COND_INITIALIZER};
	struct run run = {.queue = &queue};
	pthread_t thread;
	CHECK(pthread_create(&thread, NULL, worker, &run) == 0);
	CHECK(!lent_started());
	lent_set_dispatcher(dispatch, &queue);
	CHECK(lent_started());

	// The call that a task makes.
	for (int n = 0; n < 2; n++) {
		lent_Vec_Mark *given = marks(), *value = NULL, *error = NULL;
		bool matched = n == 1;
		CHECK(lent_routed(given, n == 0, &value, &error, &matched) == SNEK_STATUS_OK && matched == (n == 0));
		CHECK((value != NULL) == (n == 0) && (error != NULL) == (n == 1));
		lent_Vec_Mark_free(value ? value : error);
		lent_Vec_Mark_free(given);
	}

	// Cancellation races with the operation and its completion, whose result or error is owned.
	for (int n = 0; n < 200; n++) {
		bool success = n % 2 == 0;
		struct observation it = {0};
		lent_task *task = routed(success, &it);
		hold(&run);
		pthread_t canceller;
		CHECK(pthread_create(&canceller, NULL, cancel, task) == 0);
		release(&run);
		CHECK(pthread_join(canceller, NULL) == 0);
		lent_task_free(task);
		settle(&run, &it);
		CHECK(got(&it, true, false, false) || got(&it, false, !success, success));
	}

	// A handle whose value moved starts nothing, and the caller keeps what the callback would free.
	struct observation refused = {0};
	struct callback_data *kept = data(&refused);
	lent_Vec_Mark *moved = marks(), *out = NULL, *err = NULL;
	bool matched = false;
	CHECK(lent_routed(moved, true, &out, &err, &matched) == SNEK_STATUS_OK && matched);
	lent_Vec_Mark_free(out);
	lent_task *none = NULL;
	CHECK(lent_routed_async(moved, true, observe, kept, &none) == SNEK_STATUS_MOVED && none == NULL);
	// The one that it took before that is given back, so the call itself can take it.
	lent_Vec_Mark *whole = marks();
	CHECK(lent_either_async(whole, moved, true, observe_either, kept, &none) == SNEK_STATUS_MOVED && none == NULL);
	lent_Vec_Mark *other = marks();
	// Without room for the task, it takes nothing either.
	CHECK(lent_either_async(whole, other, true, observe_either, kept, NULL) == SNEK_STATUS_NULL_OUT);
	out = NULL;
	CHECK(lent_either(whole, other, false, &out) == SNEK_STATUS_OK && out != NULL);
	lent_Vec_Mark_free(out);
	lent_Vec_Mark_free(other);
	lent_Vec_Mark_free(whole);
	CHECK(atomic_load(&refused.calls) == 0);
	free(kept);
	lent_Vec_Mark_free(moved);

	// Cancelled before it runs.
	struct observation early = {0};
	lent_task *task = routed(true, &early);
	hold(&run);
	lent_task_cancel(task);
	lent_task_cancel(task);
	release(&run);
	settle(&run, &early);
	CHECK(got(&early, true, false, false));
	lent_task_free(task);

	// Freeing a task detaches it, and doesn't cancel it.
	struct observation detached = {0};
	task = routed(false, &detached);
	hold(&run);
	lent_task_free(task);
	release(&run);
	settle(&run, &detached);
	CHECK(got(&detached, false, true, false));

	// A dispatcher may run the work before the call returns its task. Cancelling that one is too late.
	queue.is_inline = true;
	struct observation now = {0};
	task = routed(true, &now);
	CHECK(got(&now, false, false, true));
	lent_task_cancel(task);
	CHECK(got(&now, false, false, true));
	lent_task_free(task);
	struct observation both = {0};
	lent_Vec_Mark *one = marks(), *two = marks();
	CHECK(lent_either_async(one, two, true, observe_either, data(&both), &task) == SNEK_STATUS_OK);
	CHECK(got(&both, false, false, true));
	lent_task_free(task);
	lent_Vec_Mark_free(one);
	lent_Vec_Mark_free(two);
	queue.is_inline = false;

	// A plain result, and shutdown while its work is still in the dispatcher's hands.
	struct observation last = {.delay = 1000};
	lent_Vec_Mark *given = marks();
	CHECK(lent_taken_async(given, observe_taken, data(&last), &task) == SNEK_STATUS_OK && task != NULL);
	lent_Vec_Mark_free(given);
	hold(&run);
	release(&run);
	lent_shutdown();
	CHECK(got(&last, false, false, true));
	lent_task_free(task);
	lent_shutdown();
	CHECK(lent_started());

	// Too late to start. The callback still runs, and before the call returns.
	struct observation late = {0};
	task = routed(true, &late);
	CHECK(got(&late, true, false, false));
	lent_task_cancel(task);
	lent_task_free(task);

	pthread_mutex_lock(&queue.lock);
	queue.stop = true;
	pthread_cond_signal(&queue.wake);
	pthread_mutex_unlock(&queue.lock);
	CHECK(pthread_join(thread, NULL) == 0);
	return 0;
}
