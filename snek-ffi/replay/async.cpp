// Race completion against cancellation through the generated C++ async ABI.

#include "lent.hpp"
#include "test.h"

#include <atomic>
#include <condition_variable>
#include <mutex>
#include <thread>
#include <utility>

struct queue {
	std::mutex lock;
	std::condition_variable wake;
	lent_work *work = nullptr;
	bool stop = false;
	/** Set only while no work is queued. */
	bool is_inline = false;
};

/** What a callback got. Shutdown returning is what makes the last one safe to read without `done`. */
struct observation {
	/** Yields in the callback, so that shutdown has one to wait for. */
	int delay = 0;
	std::atomic_bool done = false;
	std::atomic_int calls = 0;
	std::atomic_bool cancelled = false;
	std::atomic_bool error = false;
	std::atomic_bool value = false;

	bool got(bool is_cancelled, bool has_error, bool has_value) const {
		return calls == 1 && cancelled == is_cancelled && error == has_error && value == has_value;
	}
};

/** The callback frees this, so a second call is a use after free and a missing one is a leak. */
struct callback_data {
	struct observation *observation;
};

static void finish(void *user_data, bool cancelled, bool error, bool value) {
	auto *data = static_cast<callback_data *>(user_data);
	auto *it = data->observation;
	delete data;
	for (int n = 0; n < it->delay; n++) std::this_thread::yield();
	it->cancelled.store(cancelled, std::memory_order_relaxed);
	it->error.store(error, std::memory_order_relaxed);
	it->value.store(value, std::memory_order_relaxed);
	it->calls.fetch_add(1, std::memory_order_relaxed);
	it->done.store(true, std::memory_order_release);
}

static void observe(void *user_data, bool cancelled, lent_Vec_Mark *error, lent_Vec_Mark *value) {
	if (error) lent_Vec_Mark_free(error);
	if (value) lent_Vec_Mark_free(value);
	finish(user_data, cancelled, error != nullptr, value != nullptr);
}

static void observe_either(void *user_data, bool cancelled, bool error, lent_Vec_Mark *value) {
	if (value) lent_Vec_Mark_free(value);
	finish(user_data, cancelled, error, value != nullptr);
}

static void observe_taken(void *user_data, bool cancelled, bool error, lent_option_u32 value) {
	finish(user_data, cancelled, error, value.some);
}

static void dispatch(void *user_data, lent_work *work) {
	auto *queue = static_cast<struct queue *>(user_data);
	if (queue->is_inline) {
		lent_work_run(work);
		return;
	}
	std::lock_guard guard(queue->lock);
	CHECK(queue->work == nullptr);
	queue->work = work;
	queue->wake.notify_one();
}

/** The worker says that it is `waiting` with work, and runs it at `go`. */
struct run {
	struct queue *queue;
	std::atomic_bool waiting = false;
	std::atomic_bool go = false;

	void work() {
		for (;;) {
			std::unique_lock lock(queue->lock);
			queue->wake.wait(lock, [&] { return queue->work != nullptr || queue->stop; });
			lent_work *work = std::exchange(queue->work, nullptr);
			lock.unlock();
			if (work == nullptr) return;
			waiting.store(true, std::memory_order_release);
			while (!go.load(std::memory_order_acquire)) std::this_thread::yield();
			go.store(false, std::memory_order_relaxed);
			lent_work_run(work);
			waiting.store(false, std::memory_order_release);
		}
	}

	void hold() const {
		while (!waiting.load(std::memory_order_acquire)) std::this_thread::yield();
	}

	void release() { go.store(true, std::memory_order_release); }

	/** Until the worker can take the next. */
	void settle(const observation &it) const {
		while (!it.done.load(std::memory_order_acquire)) std::this_thread::yield();
		while (waiting.load(std::memory_order_acquire)) std::this_thread::yield();
	}
};

static lent::Vec_Mark marks() {
	lent::Vec_Mark marks = lent::Vec_Mark::new_(1);
	marks.push(lent::Mark_new(7));
	return marks;
}

static lent::task routed(bool success, observation &it) {
	return lent::routed_async(marks(), success, observe, new callback_data{&it});
}

int main() {
	struct queue queue;
	struct run run{&queue};
	std::thread thread([&] { run.work(); });
	CHECK(!lent::started());
	lent::set_dispatcher(dispatch, &queue);
	CHECK(lent::started());

	// The call that a task makes.
	CHECK(lent::routed(marks(), true).has_value());
	CHECK(!lent::routed(marks(), false).has_value());

	// Cancellation races with the operation and its completion, whose result or error is owned.
	for (int n = 0; n < 200; n++) {
		bool success = n % 2 == 0;
		observation it;
		lent::task task = routed(success, it);
		run.hold();
		std::thread canceller([&task] { task.cancel(); });
		run.release();
		canceller.join();
		run.settle(it);
		CHECK(it.got(true, false, false) || it.got(false, !success, success));
	}

	// A handle whose value moved throws and starts nothing, and the caller keeps what the callback would free.
	{
		observation it;
		callback_data kept{&it};
		lent::Vec_Mark moved = marks();
		CHECK(lent::routed(std::move(moved), true).has_value());
		bool threw = false;
		try {
			lent::task task = lent::routed_async(std::move(moved), true, observe, &kept);
		} catch (const snek::error &) {
			threw = true;
		}
		CHECK(threw && it.calls == 0);
		// The one that it took before that is given back.
		lent::Vec_Mark whole = marks();
		threw = false;
		try {
			lent::task task = lent::either_async(std::move(whole), std::move(moved), true, observe_either, &kept);
		} catch (const snek::error &) {
			threw = true;
		}
		CHECK(threw && it.calls == 0);
		lent::Vec_Mark out = lent::either(std::move(whole), marks(), true);
	}

	// Cancelled before it runs, through a task that was moved.
	{
		observation it;
		lent::task first = routed(true, it);
		lent::task task = std::move(first);
		run.hold();
		task.cancel();
		task.cancel();
		run.release();
		run.settle(it);
		CHECK(it.got(true, false, false));
	}

	// Destroying a task detaches it, and doesn't cancel it. An empty one has nothing to cancel.
	{
		observation it;
		{
			lent::task task(nullptr);
			task.cancel();
			task = routed(false, it);
			run.hold();
			lent::task other(task.c_release());
		}
		run.release();
		run.settle(it);
		CHECK(it.got(false, true, false));
	}

	// A dispatcher may run the work before the call returns its task. Cancelling that one is too late.
	{
		queue.is_inline = true;
		observation it;
		lent::task task = routed(true, it);
		CHECK(it.got(false, false, true));
		task.cancel();
		CHECK(it.got(false, false, true));
		observation both;
		lent::task second = lent::either_async(marks(), marks(), true, observe_either, new callback_data{&both});
		CHECK(both.got(false, false, true));
		queue.is_inline = false;
	}

	// A plain result, and shutdown while its work is still in the dispatcher's hands.
	{
		observation it{.delay = 1000};
		lent::task task = lent::taken_async(marks(), observe_taken, new callback_data{&it});
		run.hold();
		run.release();
		lent::shutdown();
		CHECK(it.got(false, false, true));
	}
	lent::shutdown();
	CHECK(lent::started());

	// Too late to start. The callback still runs, and before the call returns.
	{
		observation it;
		lent::task task = routed(true, it);
		CHECK(it.got(true, false, false));
	}

	{
		std::lock_guard lock(queue.lock);
		queue.stop = true;
	}
	queue.wake.notify_one();
	thread.join();
}
