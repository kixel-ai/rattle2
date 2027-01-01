// host ADDON [unfenced]
//
// As much of Node-API as the addon of `tasks` needs, for what no engine can show: ThreadSanitizer and LeakSanitizer see each lock and
// each allocation of the host here, each call of Node-API can fail, and an environment ends as Node ends it, which frees a thread-safe
// function whether or not a thread of the pool still has it, or as Bun does, which also skips what no thread has begun. The addon has to wait for that thread in its cleanup hook. With `unfenced`
// the host forgets that hook, and AddressSanitizer has to see why it is there.
#include <dlfcn.h>
#include <pthread.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define CHECK(...) \
	do { \
		if (!(__VA_ARGS__)) { \
			fprintf(stderr, "this isn't so: %s (%s:%d)\n", #__VA_ARGS__, __FILE__, __LINE__); \
			_Exit(1); \
		} \
	} while (0)

enum { OK, INVALID, GENERIC = 9, PENDING = 10, CANCELLED = 11, CLOSING = 16 };
enum kind { UNDEFINED, NIL, BOOLEAN, NUMBER, STRING, SYMBOL, OBJECT, FUNCTION, EXTERNAL, BIGINT };

typedef struct env env;
typedef struct value value;
typedef struct info info;
typedef value *(*callback)(env *, info *);
typedef void (*finalizer)(env *, void *data, void *hint);
typedef void (*deliver)(env *, value *js, void *context, void *data);

struct value {
	enum kind kind;
	double number;
	void *data;
	void *hint;
	finalizer end;
	callback call;
	void (*host)(void *data, size_t count, value **args);
	bool is_array, is_tagged;
	uint64_t tag[2];
	size_t count;
	value **items;
	value *next;
};

struct info {
	size_t count;
	value **args;
	void *data;
};

struct queued {
	void *data;
	struct queued *next;
};

struct tsfn {
	env *env;
	value *js;
	deliver give;
	void *context;
	size_t threads;
	struct queued *first, **last;
	struct tsfn *next;
};

struct work {
	env *env;
	void (*execute)(env *, void *);
	void (*complete)(env *, int, void *);
	void *data;
	bool is_skipped;
	struct work *next;
};

struct hook {
	void (*run)(void *);
	void *data;
	struct hook *next;
};

struct named {
	char *name;
	value *it;
	struct named *next;
};

struct env {
	/** For `functions`, `done`, `pending` and what is in each function. */
	pthread_mutex_t lock;
	pthread_cond_t wake;
	struct tsfn *functions;
	struct work *done;
	size_t pending;
	/** The rest is this environment's own thread's. */
	value *values, *raised;
	struct hook *hooks;
	struct named *exports;
	uint32_t seed;
	/** Which call from now on fails, of those that can: 0 is none. */
	int fails;
	bool queue_failed;
	bool is_ending;
	/** It is ending, and work that no thread has begun completes as cancelled, once the hooks are done. */
	atomic_bool cancels;
	/** Work completes as if it had been cancelled before it ran. */
	bool skips;
};

static bool is_unfenced;
/** What the next calls of a thread-safe function give instead. */
static atomic_int refusal;

static struct {
	pthread_mutex_t lock;
	pthread_cond_t wake;
	struct work *first, **last;
	bool stop;
} pool = { .lock = PTHREAD_MUTEX_INITIALIZER, .wake = PTHREAD_COND_INITIALIZER, .last = &pool.first };

static void *made(size_t size) {
	void *it = calloc(1, size);
	CHECK(it);
	return it;
}

static uint32_t below(env *e, uint32_t n) {
	e->seed = e->seed * 1103515245 + 12345;
	return (e->seed >> 8) % n;
}

static bool fails(env *e) { return e->fails && --e->fails == 0; }

static value *new_value(env *e, enum kind kind) {
	value *it = made(sizeof *it);
	it->kind = kind;
	it->next = e->values;
	e->values = it;
	return it;
}

/** What a collection does once nothing has them: all values since `mark`. */
static void collect(env *e, value *mark) {
	while (e->values != mark) {
		value *it = e->values;
		e->values = it->next;
		if (it->end) it->end(e, it->data, it->hint);
		free(it->items);
		free(it);
	}
}

// ---- Node-API

int napi_typeof(env *e, value *js, int *out) {
	(void)e;
	*out = js->kind;
	return OK;
}
int napi_get_null(env *e, value **out) { return *out = new_value(e, NIL), OK; }
int napi_create_double(env *e, double number, value **out) {
	*out = new_value(e, NUMBER);
	(*out)->number = number;
	return OK;
}
static int number_of(value *js, double *out) {
	if (js->kind != NUMBER) return INVALID;
	*out = js->number;
	return OK;
}
int napi_get_value_double(env *e, value *js, double *out) { return (void)e, number_of(js, out); }
int napi_get_value_int64(env *e, value *js, int64_t *out) {
	double number;
	(void)e;
	int status = number_of(js, &number);
	if (!status) *out = (int64_t)number;
	return status;
}
int napi_get_value_bool(env *e, value *js, bool *out) {
	(void)e;
	if (js->kind != BOOLEAN) return INVALID;
	*out = js->number != 0;
	return OK;
}
int napi_create_bigint_words(env *e, int sign, size_t count, const uint64_t *words, value **out) {
	(void)sign, (void)count, (void)words;
	return *out = new_value(e, BIGINT), OK;
}
int napi_create_string_utf8(env *e, const char *text, size_t length, value **out) {
	(void)text, (void)length;
	if (fails(e)) return GENERIC;
	return *out = new_value(e, STRING), OK;
}
int napi_create_array_with_length(env *e, size_t count, value **out) {
	value *it = *out = new_value(e, OBJECT);
	it->is_array = true;
	it->count = count;
	it->items = made((count + 1) * sizeof *it->items);
	return OK;
}
int napi_is_array(env *e, value *js, bool *out) { return (void)e, *out = js->is_array, OK; }
int napi_get_array_length(env *e, value *js, uint32_t *out) { return (void)e, *out = (uint32_t)js->count, OK; }
int napi_get_element(env *e, value *js, uint32_t at, value **out) {
	(void)e;
	CHECK(js->is_array && at < js->count);
	return *out = js->items[at], OK;
}
int napi_set_element(env *e, value *js, uint32_t at, value *it) {
	(void)e;
	CHECK(js->is_array && at < js->count);
	return js->items[at] = it, OK;
}
int napi_create_function(env *e, const char *name, size_t length, callback call, void *data, value **out) {
	(void)name, (void)length;
	*out = new_value(e, FUNCTION);
	(*out)->call = call;
	(*out)->data = data;
	return OK;
}
int napi_set_named_property(env *e, value *object, const char *name, value *it) {
	(void)object;
	struct named *own = made(sizeof *own);
	*own = (struct named){ strdup(name), it, e->exports };
	e->exports = own;
	return OK;
}
int napi_get_cb_info(env *e, info *of, size_t *count, value **args, value **self, void **data) {
	if (count && args) {
		for (size_t i = 0; i < *count; i++) args[i] = i < of->count ? of->args[i] : new_value(e, UNDEFINED);
	}
	if (count) *count = of->count;
	if (self) *self = new_value(e, UNDEFINED);
	if (data) *data = of->data;
	return OK;
}
int napi_create_external(env *e, void *data, finalizer end, void *hint, value **out) {
	if (fails(e)) return GENERIC;
	value *it = *out = new_value(e, EXTERNAL);
	it->data = data;
	it->end = end;
	it->hint = hint;
	return OK;
}
int napi_get_value_external(env *e, value *js, void **out) {
	(void)e;
	if (js->kind != EXTERNAL) return INVALID;
	return *out = js->data, OK;
}
int napi_type_tag_object(env *e, value *js, const uint64_t *tag) {
	if (fails(e)) return GENERIC;
	memcpy(js->tag, tag, sizeof js->tag);
	return js->is_tagged = true, OK;
}
int napi_check_object_type_tag(env *e, value *js, const uint64_t *tag, bool *out) {
	(void)e;
	return *out = js->is_tagged && !memcmp(js->tag, tag, sizeof js->tag), OK;
}
static int new_error(env *e, value **out) { return *out = new_value(e, OBJECT), OK; }
int napi_create_type_error(env *e, value *code, value *text, value **out) { return (void)code, (void)text, new_error(e, out); }
int napi_create_range_error(env *e, value *code, value *text, value **out) { return (void)code, (void)text, new_error(e, out); }
int napi_throw(env *e, value *it) { return e->raised = it, OK; }
int napi_throw_error(env *e, const char *code, const char *text) {
	(void)text;
	e->queue_failed = code && !strcmp(code, "SNEK_QUEUE_FAILED");
	return new_error(e, &e->raised);
}
int napi_throw_type_error(env *e, const char *code, const char *text) { return napi_throw_error(e, code, text); }
int napi_is_exception_pending(env *e, bool *out) { return *out = e->raised != NULL, OK; }
int napi_get_and_clear_last_exception(env *e, value **out) {
	if (!e->raised) return napi_get_null(e, out);
	*out = e->raised;
	return e->raised = NULL, OK;
}
int napi_call_function(env *e, value *self, value *js, size_t count, value **args, value **out) {
	(void)self;
	CHECK(!e->raised && js->kind == FUNCTION && js->host);
	js->host(js->data, count, args);
	return *out = new_value(e, UNDEFINED), OK;
}

int napi_add_env_cleanup_hook(env *e, void (*run)(void *), void *data) {
	if (fails(e)) return GENERIC;
	if (is_unfenced) return OK;
	struct hook *it = made(sizeof *it);
	*it = (struct hook){ run, data, e->hooks };
	e->hooks = it;
	return OK;
}
int napi_remove_env_cleanup_hook(env *e, void (*run)(void *), void *data) {
	for (struct hook **at = &e->hooks; *at; at = &(*at)->next) {
		struct hook *it = *at;
		if (it->run != run || it->data != data) continue;
		*at = it->next;
		free(it);
		return OK;
	}
	CHECK(is_unfenced || e->is_ending);
	return OK;
}

int napi_create_threadsafe_function(env *e, value *js, value *resource, value *name, size_t most, size_t threads, void *data,
	finalizer end, void *context, deliver give, struct tsfn **out) {
	(void)resource, (void)data;
	CHECK(name && !most && threads == 1 && !end);
	if (fails(e)) return GENERIC;
	struct tsfn *it = made(sizeof *it);
	*it = (struct tsfn){ .env = e, .js = js, .give = give, .context = context, .threads = threads };
	it->last = &it->first;
	pthread_mutex_lock(&e->lock);
	it->next = e->functions;
	e->functions = it;
	pthread_mutex_unlock(&e->lock);
	return *out = it, OK;
}
int napi_call_threadsafe_function(struct tsfn *it, void *data, int mode) {
	CHECK(mode == 0);
	// Time for the environment to end, before this looks at what that frees.
	if (is_unfenced) usleep(20000);
	env *e = it->env;
	int status = atomic_exchange_explicit(&refusal, OK, memory_order_relaxed);
	struct queued *own = status ? NULL : made(sizeof *own);
	pthread_mutex_lock(&e->lock);
	if (own) {
		own->data = data;
		*it->last = own;
		it->last = &own->next;
	}
	// Whoever is told so has no use of it any more.
	if (status == CLOSING) it->threads--;
	pthread_cond_signal(&e->wake);
	pthread_mutex_unlock(&e->lock);
	return status;
}
int napi_release_threadsafe_function(struct tsfn *it, int mode) {
	CHECK(mode == 0);
	env *e = it->env;
	pthread_mutex_lock(&e->lock);
	CHECK(it->threads-- == 1);
	pthread_cond_signal(&e->wake);
	pthread_mutex_unlock(&e->lock);
	return OK;
}

int napi_create_async_work(env *e, value *resource, value *name, void (*execute)(env *, void *), void (*complete)(env *, int, void *),
	void *data, struct work **out) {
	(void)resource;
	CHECK(name);
	if (fails(e)) return GENERIC;
	struct work *it = made(sizeof *it);
	*it = (struct work){ .env = e, .execute = execute, .complete = complete, .data = data };
	return *out = it, OK;
}
int napi_delete_async_work(env *e, struct work *it) { return (void)e, free(it), OK; }
int napi_queue_async_work(env *e, struct work *it) {
	if (fails(e)) return GENERIC;
	pthread_mutex_lock(&e->lock);
	e->pending++;
	pthread_mutex_unlock(&e->lock);
	it->is_skipped = e->skips;
	pthread_mutex_lock(&pool.lock);
	*pool.last = it;
	pool.last = &it->next;
	pthread_cond_signal(&pool.wake);
	pthread_mutex_unlock(&pool.lock);
	return OK;
}

static void *thread_of_pool(void *unused) {
	for (;;) {
		pthread_mutex_lock(&pool.lock);
		while (!pool.first && !pool.stop) pthread_cond_wait(&pool.wake, &pool.lock);
		struct work *it = pool.first;
		if (it && !(pool.first = it->next)) pool.last = &pool.first;
		pthread_mutex_unlock(&pool.lock);
		if (!it) return unused;
		env *e = it->env;
		if (atomic_load_explicit(&e->cancels, memory_order_acquire)) it->is_skipped = true;
		if (!it->is_skipped) it->execute(e, it->data);
		pthread_mutex_lock(&e->lock);
		it->next = e->done;
		e->done = it;
		pthread_cond_signal(&e->wake);
		pthread_mutex_unlock(&e->lock);
	}
}

// ---- The loop of an environment

/** Does what is there to do, or waits for something. */
static void turn(env *e) {
	pthread_mutex_lock(&e->lock);
	for (;;) {
		struct work *work = e->done;
		if (work) {
			e->done = work->next;
			e->pending--;
			pthread_mutex_unlock(&e->lock);
			work->complete(e, work->is_skipped ? CANCELLED : OK, work->data);
			CHECK(!e->raised);
			return;
		}
		for (struct tsfn **at = &e->functions; *at; at = &(*at)->next) {
			struct tsfn *it = *at;
			struct queued *own = it->first;
			if (own) {
				if (!(it->first = own->next)) it->last = &it->first;
				pthread_mutex_unlock(&e->lock);
				it->give(e, it->js, it->context, own->data);
				CHECK(!e->raised);
				free(own);
				return;
			}
			if (it->threads) continue;
			*at = it->next;
			pthread_mutex_unlock(&e->lock);
			free(it);
			return;
		}
		pthread_cond_wait(&e->wake, &e->lock);
	}
}

static bool is_idle(env *e) {
	pthread_mutex_lock(&e->lock);
	bool is_idle = !e->pending && !e->functions;
	pthread_mutex_unlock(&e->lock);
	return is_idle;
}

static env *begin(uint32_t seed, value *(*load)(env *, value *)) {
	env *e = made(sizeof *e);
	pthread_mutex_init(&e->lock, NULL);
	pthread_cond_init(&e->wake, NULL);
	e->seed = seed;
	load(e, new_value(e, OBJECT));
	CHECK(e->exports && !e->raised);
	return e;
}

/** The hooks first, the last one before the others. Then nobody asks whether a thread has a function. */
static void end(env *e) {
	e->is_ending = true;
	if (!is_unfenced && below(e, 2)) atomic_store_explicit(&e->cancels, true, memory_order_release);
	while (e->hooks) {
		struct hook *it = e->hooks;
		e->hooks = it->next;
		it->run(it->data);
		free(it);
	}
	pthread_mutex_lock(&e->lock);
	struct tsfn *functions = e->functions;
	e->functions = NULL;
	pthread_mutex_unlock(&e->lock);
	while (functions) {
		struct tsfn *it = functions;
		functions = it->next;
		while (it->first) {
			struct queued *own = it->first;
			it->first = own->next;
			it->give(NULL, NULL, it->context, own->data);
			free(own);
		}
		free(it);
	}
	while (!is_idle(e)) turn(e);
	collect(e, NULL);
	while (e->exports) {
		struct named *it = e->exports;
		e->exports = it->next;
		free(it->name);
		free(it);
	}
	pthread_mutex_destroy(&e->lock);
	pthread_cond_destroy(&e->wake);
	free(e);
}

// ---- What a program does

/** Null if it threw. */
static value *call(env *e, const char *name, size_t count, value **args) {
	struct named *it = e->exports;
	while (it && strcmp(it->name, name)) it = it->next;
	CHECK(it);
	info of = { count, args, it->it->data };
	value *js = it->it->call(e, &of);
	CHECK(!js == !!e->raised);
	e->raised = NULL;
	return js;
}

struct answer {
	int calls;
	bool is_cancelled, is_right;
	int which;
};

static void observe(void *data, size_t count, value **args) {
	struct answer *it = data;
	it->calls++;
	CHECK(count == 1);
	it->is_cancelled = args[0]->kind == NIL;
	if (it->is_cancelled) return;
	CHECK(args[0]->is_array && args[0]->count == 1);
	value *js = args[0]->items[0];
	it->is_right = it->which == 0 ? js->kind == EXTERNAL : it->which == 1 ? js->is_array : js->number == 32;
}

static value *list(env *e) {
	value *of, *number;
	napi_create_double(e, 1, &number);
	value *mark = call(e, "lent::Mark::new", 1, &number);
	CHECK(mark);
	napi_create_array_with_length(e, 32, &of);
	for (int i = 0; i < 32; i++) of->items[i] = mark;
	value *it = call(e, "::make_Vec_lent_Mark", 1, &of);
	CHECK(it);
	return it;
}

/** The task, or null if it threw. `answer` has to stay until the environment has nothing to do. */
static value *begun(env *e, struct answer *answer) {
	value *then = new_value(e, FUNCTION), *flag = new_value(e, BOOLEAN);
	then->host = observe;
	then->data = answer;
	flag->number = below(e, 2);
	*answer = (struct answer){ .which = (int)below(e, 3) };
	const int fails = e->fails;
	e->fails = 0;
	value *one = list(e), *other = answer->which ? NULL : list(e);
	e->fails = fails;
	switch (answer->which) {
	case 0: return call(e, "lent::either_async", 4, (value *[]){ one, other, flag, then });
	case 1: return call(e, "lent::routed_async", 3, (value *[]){ one, flag, then });
	default: return call(e, "lent::taken_async", 2, (value *[]){ one, then });
	}
}

struct program {
	pthread_t thread;
	uint32_t seed;
	value *(*load)(env *, value *);
	int won, lost;
};

enum { AT_ONCE = 8, ROUNDS = 2000, ENDINGS = 60 };

static void *run(void *data) {
	struct program *own = data;
	env *e = begin(own->seed, own->load);
	value *mark = e->values;
	struct answer answers[AT_ONCE];
	// Each has its cancellation some time later, before or after the answer.
	for (int round = 0; round < ROUNDS && !is_unfenced; round++) {
		value *tasks[AT_ONCE];
		for (int i = 0; i < AT_ONCE; i++) {
			tasks[i] = begun(e, &answers[i]);
			CHECK(tasks[i]);
			if (!below(e, 4)) CHECK(call(e, "::cancel", 1, &tasks[i]));
		}
		for (uint32_t n = below(e, 40); n; n--) sched_yield();
		for (uint32_t n = below(e, 8); n; n--) turn(e);
		for (int i = 0; i < AT_ONCE; i++) {
			if (below(e, 4)) CHECK(call(e, "::cancel", 1, &tasks[i]));
		}
		while (!is_idle(e)) turn(e);
		for (int i = 0; i < AT_ONCE; i++) {
			CHECK(answers[i].calls == 1 && answers[i].is_cancelled != answers[i].is_right);
			*(answers[i].is_cancelled ? &own->lost : &own->won) += 1;
			// One that is over takes this as well.
			CHECK(call(e, "::cancel", 1, &tasks[i]));
		}
		collect(e, mark);
	}
	end(e);
	// The answers of these are on their way as it ends, some of them cancelled.
	for (int round = 0; round < (is_unfenced ? 1 : ENDINGS); round++) {
		e = begin(own->seed + (uint32_t)round, own->load);
		for (int i = 0; i < AT_ONCE; i++) {
			value *task = begun(e, &answers[i]);
			if (!below(e, 3)) CHECK(call(e, "::cancel", 1, &task));
		}
		for (uint32_t n = below(e, 20); n; n--) sched_yield();
		if (below(e, 2)) turn(e);
		end(e);
		for (int i = 0; i < AT_ONCE; i++) CHECK(answers[i].calls <= 1);
	}
	return NULL;
}

/** Each call of Node-API that fails, on its own. */
static void failures(value *(*load)(env *, value *)) {
	env *e = begin(7, load);
	value *mark = e->values;
	struct answer answer;
	int thrown = 0;
	// Failing to allocate or tag the task external must leave the input usable.
	for (int at = 1; at <= 2; at++) {
		value *one = list(e), *then = new_value(e, FUNCTION);
		e->fails = at;
		CHECK(!call(e, "lent::taken_async", 2, (value *[]){ one, then }));
		CHECK(is_idle(e));
		value *sum = call(e, "lent::taken", 1, &one);
		CHECK(sum && sum->number == 32);
		collect(e, mark);
	}
	for (int at = 1; at <= 7; at++) {
		for (int i = 0; i < 20; i++) {
			e->fails = at;
			CHECK(!begun(e, &answer));
			CHECK(e->queue_failed == (at > 2));
			thrown++;
			e->fails = 0;
			while (!is_idle(e)) turn(e);
			CHECK(!answer.calls);
			collect(e, mark);
		}
	}
	// The seven are all of them.
	e->fails = 8;
	CHECK(begun(e, &answer));
	CHECK(e->fails == 1);
	e->fails = 0;
	while (!is_idle(e)) turn(e);
	CHECK(answer.calls == 1 && answer.is_right);
	const int refused[] = { CLOSING, GENERIC };
	for (int i = 0; i < 40; i++) {
		atomic_store(&refusal, refused[i % 2]);
		CHECK(begun(e, &answer));
		while (!is_idle(e)) turn(e);
		CHECK(!answer.calls);
	}
	// The host is out of threads, and says so to `complete` alone.
	e->skips = true;
	for (int i = 0; i < 20; i++) {
		CHECK(begun(e, &answer));
		while (!is_idle(e)) turn(e);
		CHECK(answer.calls == 1 && answer.is_right);
	}
	end(e);
	printf("Node-API failed %d times, and each call threw and left nothing\n", thrown);
}

int main(int count, char **args) {
	CHECK(count == 2 || count == 3);
	is_unfenced = count == 3 && !strcmp(args[2], "unfenced");
	void *addon = dlopen(args[1], RTLD_NOW | RTLD_LOCAL);
	if (!addon) fprintf(stderr, "%s\n", dlerror());
	CHECK(addon);
	value *(*load)(env *, value *);
	*(void **)&load = dlsym(addon, "napi_register_module_v1");
	CHECK(load);
	pthread_t threads[4];
	for (int i = 0; i < 4; i++) CHECK(!pthread_create(&threads[i], NULL, thread_of_pool, NULL));
	if (!is_unfenced) failures(load);
	struct program programs[3];
	for (int i = 0; i < 3; i++) {
		programs[i] = (struct program){ .seed = (uint32_t)i * 1000 + 1, .load = load };
		CHECK(!pthread_create(&programs[i].thread, NULL, run, &programs[i]));
	}
	int won = 0, lost = 0;
	for (int i = 0; i < 3; i++) {
		pthread_join(programs[i].thread, NULL);
		won += programs[i].won;
		lost += programs[i].lost;
	}
	pthread_mutex_lock(&pool.lock);
	pool.stop = true;
	pthread_cond_broadcast(&pool.wake);
	pthread_mutex_unlock(&pool.lock);
	for (int i = 0; i < 4; i++) pthread_join(threads[i], NULL);
	CHECK(is_unfenced || (won && lost));
	printf("%d answers and %d cancellations won, and environments ended in the middle of others\n", won, lost);
	return 0;
}
