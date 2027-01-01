// Async functions in each engine: what their promises give, and signals that abort before, during and after the work. ASan sees the same
// in Node, and engine.mjs ends threads in the middle of it.
import { garbage, ok, refuses } from "./misuse.mjs";

const settled = (promise) => promise.then((value) => ({ value }), (error) => ({ error }));
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

async function rejects(promise, type, why) {
	ok(promise instanceof Promise, "no promise");
	const { value, error } = await settled(promise);
	ok(error instanceof type && error.message.includes(why), `not refused as ${type.name} "${why}": ${error?.stack ?? value}`);
}

// `tasks` is the package's API, `raw` the native functions under it, `table` what its `index.json` says, and `collect()` collects garbage.
// What a lost race leaves is for host.c to see, as an engine's own memory hides it.
export async function promises({ bindNative, tasks, raw, table, collect }) {
	await failedStart(bindNative, raw, table);
	await answers(tasks);
	await refusals(tasks);
	await aborted(tasks);
	await native(raw);
	const { won, lost } = await races(tasks, 1000);
	ok(won > 0 && lost > 0, `one side won each race: ${won} calls, ${lost} aborts`);
	await collected(tasks, collect);
	garbage(raw, table, () => raw["lent::Mark::new"](1));
}

// The host injects failures into the addon. Exercise both sides of the move in its JS wrapper too.
async function failedStart(bindNative, raw, table) {
	for (const queued of [false, true]) {
		const failure = new Error("start failed");
		const tasks = bindNative({
			...raw,
			"lent::taken"(item) {
				ok(!queued, "wrapper forwarded a moved handle");
				return raw["lent::taken"](item);
			},
			"lent::taken_async"(item) {
				if (queued) {
					raw["lent::taken"](item);
					failure.code = "SNEK_QUEUE_FAILED";
				}
				throw failure;
			},
		}, table);
		const { signal } = new AbortController();
		let removed = false;
		const remove = signal.removeEventListener.bind(signal);
		signal.removeEventListener = (...args) => { removed = true; remove(...args); };
		const item = tasks.types.Vec_lent_cases_Mark.make([tasks.lent.Mark.new(7)]);
		ok((await settled(tasks.lent.taken_async(item, signal))).error === failure && removed, "failed start left a listener");
		if (queued) refuses(() => tasks.lent.taken(item), TypeError, "moved handle");
		else ok(tasks.lent.taken(item) === 7, "failed external took its argument");
	}
}

function api(tasks) {
	const { Mark, either_async, routed_async, taken, taken_async } = tasks.lent;
	const { Result_Vec_lent_cases_Mark_Vec_lent_cases_Mark: Result, Vec_lent_cases_Mark: Vec } = tasks.types;
	const marks = (...all) => Vec.make(all.map((it) => Mark.new(it)));
	const large = marks(...Array.from({ length: 16384 }, () => 1));
	return { either_async, routed_async, taken, taken_async, Result, Vec, marks, large };
}

async function answers(tasks) {
	const { either_async, routed_async, taken, taken_async, Result, marks } = api(tasks);
	ok(await taken_async(marks(1, 2, 3)) === 6, "a sum");
	ok(await taken_async(marks(0, 2 ** 32 - 1)) === 0, "a sum that wraps");
	ok(await taken_async(marks(4), undefined) === 4, "no signal");
	ok(taken(await either_async(marks(1), marks(2), true)) === 1, "the first");
	ok(taken(await either_async(marks(1), marks(2), false)) === 2, "the other");
	for (const [success, tag] of [[true, "Ok"], [false, "Err"]]) {
		const it = Result.split(await routed_async(marks(5), success));
		ok(it.tag === tag && taken(it.fields._0) === 5, tag);
	}
	const all = await Promise.all(Array.from({ length: 2000 }, (_, i) => taken_async(marks(i + 1), new AbortController().signal)));
	ok(all.every((it, i) => it === i + 1), "many at once");
}

async function refusals(tasks) {
	const { either_async, taken, taken_async, marks } = api(tasks);
	const gone = marks(1);
	ok(await taken_async(gone) === 1, "a sum");
	await rejects(taken_async(gone), TypeError, "moved handle");
	const kept = marks(7);
	await rejects(either_async(kept, gone, true), TypeError, "moved handle");
	await rejects(either_async(kept, kept, true), TypeError, "overlapping");
	await rejects(either_async(kept, marks(1), 1), TypeError, "");
	await rejects(taken_async(tasks.lent.Mark.new(1)), TypeError, "wrong handle type");
	await rejects(tasks.call("lent::cases::either_async", kept), TypeError, "");
	for (const signal of [null, 1, {}, new AbortController(), Object.create(null)]) {
		await rejects(taken_async(kept, signal), TypeError, "expected an AbortSignal");
	}
	ok(taken(kept) === 7, "a refused call took its argument");
	// It is moved as the call returns, not once the promise is settled.
	const moved = marks(1);
	const promise = taken_async(moved);
	refuses(() => taken(moved), TypeError, "moved handle");
	moved[Symbol.dispose]();
	ok(await promise === 1, "a moved handle's call");
}

async function aborted(tasks) {
	const { taken, taken_async, marks } = api(tasks);
	const kept = marks(9);
	const why = new Error("the program's");
	ok((await settled(taken_async(kept, AbortSignal.abort(why)))).error === why, "the reason");
	ok((await settled(taken_async(kept, AbortSignal.abort()))).error.name === "AbortError", "no reason");
	ok(taken(kept) === 9, "an aborted signal moved an argument");
	// The program can't see an answer before its promise is settled, so this one always wins.
	const control = new AbortController();
	const promise = settled(taken_async(marks(1), control.signal));
	control.abort(why);
	ok((await promise).error === why, "an abort in the same turn");
	// One that is late changes nothing.
	const late = new AbortController();
	ok(await taken_async(marks(3), late.signal) === 3, "before the abort");
	late.abort();
	// One signal ends many, and each of its listeners goes with its call.
	const shared = new AbortController();
	const all = Array.from({ length: 200 }, () => settled(taken_async(marks(1), shared.signal)));
	shared.abort(why);
	ok((await Promise.all(all)).every(({ error }) => error === why), "one of many had no abort");
}

// Whoever finds the native functions can't break them either.
async function native(raw) {
	const name = "lent::taken_async";
	const list = raw["::make_Vec_lent_Mark"]([raw["lent::Mark::new"](1)]);
	for (const it of [undefined, null, 1, {}, list]) {
		refuses(() => raw["::cancel"](it), TypeError, "");
		refuses(() => raw[name](list, it), TypeError, "");
	}
	refuses(() => raw["::cancel"](), TypeError, "");
	refuses(() => raw[name](list), TypeError, "");
	let task;
	const answer = await new Promise((resolve) => {
		task = raw[name](list, resolve);
		refuses(() => raw[name](list, resolve), TypeError, "moved handle");
		refuses(() => raw[name](task, resolve), TypeError, "");
	});
	ok(Array.isArray(answer) && answer[0] === 1, "an answer");
	// It outlives its work. Only a collection ends one, as it does a `Mark`.
	for (const name of ["::cancel", "::cancel", "::free", "::cancel"]) ok(raw[name](task) === null, name);
}

// Each has its abort some way into the work, on another turn or within this one.
async function races(tasks, count) {
	const { either_async, routed_async, taken_async, Result, Vec, marks } = api(tasks);
	const { Mark } = tasks.lent;
	const items = Array.from({ length: 16384 }, () => Mark.new(1));
	let [won, lost] = [0, 0];
	const reason = new Error("aborted");
	const one = async (i) => {
		const control = new AbortController();
		const large = Vec.make(items);
		const promise = [
			() => either_async(large, marks(1), i % 2 === 0, control.signal),
			() => routed_async(large, i % 2 === 0, control.signal),
			() => taken_async(large, control.signal),
		][i % 3]();
		const answer = settled(promise);
		if (i % 4 === 1) await Promise.resolve();
		if (i % 4 === 2) await tick();
		if (i % 4 === 3) await Promise.race([answer, tick()]);
		control.abort(reason);
		const { value, error } = await answer;
		if (error) {
			ok(error === reason, error);
			lost++;
		} else {
			won++;
			if (typeof value === "object") value[Symbol.dispose]();
		}
	};
	for (let i = 0; i < count; i += 8) await Promise.all(Array.from({ length: 8 }, (_, n) => one(i + n)));
	return { won, lost };
}

// Only the call has its arguments and its promise while the collector runs.
async function collected(tasks, collect) {
	const { taken_async, either_async, taken, marks } = api(tasks);
	for (let i = 0; i < 30; i++) {
		const all = Array.from({ length: 20 }, (_, n) => taken_async(marks(n, 1), new AbortController().signal));
		const lists = Array.from({ length: 20 }, () => either_async(marks(3), marks(4), true));
		collect();
		ok((await Promise.all(all)).every((it, n) => it === (n || 1) + 1), "a sum after a collection");
		const got = await Promise.all(lists);
		collect();
		ok(got.every((it) => taken(it) === 3), "a list after a collection");
	}
}

// For a thread that ends with these on their way: each has work of the pool's, and nobody takes the answers.
export function abandon(tasks) {
	const { taken_async, either_async, marks } = api(tasks);
	const { Mark } = tasks.lent;
	const items = Array.from({ length: 16384 }, () => Mark.new(1));
	for (let i = 0; i < 40; i++) {
		const control = new AbortController();
		const large = tasks.types.Vec_lent_cases_Mark.make(items);
		(i % 2 ? taken_async(large, control.signal) : either_async(large, marks(1), true, control.signal)).catch(() => {});
		if (i % 5 === 0) control.abort();
	}
}
