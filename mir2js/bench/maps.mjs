// node maps.mjs OURS RUST2
//
// Prints what each step of a map costs in nanoseconds for each entry, as JSON: of Rattle's `BTreeMap` in the package of
// `rattle/collections`, and of the B-tree that rust2 has for TypeScript. Both do what `collections/src/maps.rt` says, and have to give
// the same answers.
import { pathToFileURL } from "node:url";

const [ours, rust2] = await Promise.all(process.argv.slice(2, 4).map((it) => import(pathToFileURL(it))));
const STEPS = ["keys", "fill", "find", "near", "forth", "back", "remove", "drain"];
const COUNTS = [8, 60, 1000];
const SAMPLES = 10;

const mix = (hash, word) => Math.imul(hash ^ word, 0x1000193) >>> 0;
const next = (state) => (Math.imul(state, 1664525) + 1013904223) >>> 0;
const pick = (state, count) => (state >>> 8) % (count * 2 + 1);

/** The steps on rust2's tree, with keys as JavaScript has them. */
function table(order, of, mixed) {
	return () => {
		const map = rust2.btreeNew(order);
		const each = (seed, count, step) => {
			for (let [i, state, hash] = [0, seed, 0]; ; i++) {
				if (i === count) return hash;
				state = next(state);
				hash = step(hash, state, () => of(pick(state, count)));
			}
		};
		const entry = (hash, it) => (it === rust2.DONE ? hash : mix(mixed(hash, it[0]), it[1]));
		const steps = {
			keys: (seed, count) => each(seed, count, (hash, _, key) => mixed(hash, key())),
			fill: (seed, count) =>
				mix(
					each(seed, count, (hash, state, key) => {
						const it = rust2.btreeInsert(map, key(), state);
						return it === undefined ? hash : mix(hash, it);
					}),
					rust2.btreeLen(map),
				),
			find: (seed, count) =>
				each(seed, count, (hash, state, key) => {
					const it = rust2.btreeGetMut(map, key());
					if (it === undefined) return mix(hash, 1);
					hash = mix(hash, it.v);
					it.v = state;
					return hash;
				}),
			forth: () => {
				let hash = 0;
				const all = rust2.btreeIter(map);
				for (let it = all.next(); it !== rust2.DONE; it = all.next()) hash = entry(hash, it);
				return hash;
			},
			back: () => {
				let hash = 0;
				const all = rust2.btreeIter(map);
				for (let it = all.nextBack(); it !== rust2.DONE; it = all.nextBack()) hash = entry(hash, it);
				return hash;
			},
			near: (seed, count) => {
				let [state, hash] = [seed, 0];
				for (let i = 0; i < count; i++) {
					state = next(state);
					hash = entry(hash, rust2.btreeRange(map, { start: of(pick(state, count)) }).next());
					hash = entry(hash, rust2.btreeRange(map, { end: of(pick(state, count)) }).nextBack());
				}
				return hash;
			},
			remove: (seed, count) =>
				mix(
					each(seed, count, (hash, _, key) => {
						const it = rust2.btreeRemove(map, key());
						return it === undefined ? hash : mix(hash, it);
					}),
					rust2.btreeLen(map),
				),
			drain: (count) => {
				let hash = 0;
				for (let i = 0; i < count; i++) {
					const it = rust2.btreePop(map);
					if (it === undefined) return hash;
					hash = entry(hash, it);
				}
				return hash;
			},
		};
		return (step, args) => steps[step](...args);
	};
}

/** The same on the package's exports. `new` gives the parts of the struct, which its caller puts in a block. */
const own = (name) => () => {
	const block = [ours[`${name}_new`]()].flat();
	return (step, args) => ours[`${name}_${step}`](block, 0, ...args);
};

const text = (hash, key) => {
	for (let i = 0; i < key.length; i++) hash = mix(hash, key.charCodeAt(i));
	return hash;
};
const { cmp, cmpStr, cmpTuple } = rust2;
const TABLES = {
	Numbers: table(cmp, (it) => it, mix),
	Pairs: table(cmpTuple([cmp, cmp]), (it) => [(it % 5) - 2, it], (hash, key) => mix(hash, key[1])),
	Names: table(cmpStr, (it) => `room/${it % 7}/${it}`, text),
};

const rows = [];
for (const [name, theirs] of Object.entries(TABLES)) {
	for (const count of COUNTS) {
		const least = [own(name), theirs].map((make) => ({ make, times: STEPS.map(() => Infinity) }));
		const maps = Math.max(1, Math.ceil(10000 / count));
		// Samples of both take turns.
		for (let sample = 0; sample < SAMPLES; sample++) {
			const answers = least.map(({ make, times }) => {
				const all = Array.from({ length: maps }, make);
				return STEPS.map((step, i) => {
					const args = { forth: [], back: [], drain: [count] }[step] ?? [step === "remove" ? 1 : i + 1, count];
					const start = performance.now();
					let last;
					for (const it of all) last = it(step, args);
					times[i] = Math.min(times[i], ((performance.now() - start) * 1e6) / (maps * count));
					return last;
				});
			});
			if (answers[0].join() !== answers[1].join()) throw new Error(`${name}: ${answers.join(" and ")}`);
		}
		rows.push({ name, count, ours: least[0].times, rust2: least[1].times });
	}
}
console.log(JSON.stringify(rows));
