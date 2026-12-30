// engine.mjs FOLDER [replay | misuse | kept | consumer]
//
// Runs the suite in Node, Bun or Deno, whichever this is, and what only they have: a worker, which is another thread. FOLDER is what
// test.sh made for them.
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { suite } from "./suite.mjs";

const [folder, only] = isMainThread ? process.argv.slice(2) : workerData;
const has = (part) => !only || only === part;
const collect = globalThis.Bun ? () => Bun.gc(true) : () => globalThis.gc();
const text = (path) => readFile(path, "utf8");
const cases = JSON.parse(await text(`${folder}/cases.json`));
const at = (crate) => `${folder}/node_modules/${crate}`;
async function loaded(crate) {
	const { load } = await import(`${at(crate)}/index.mjs`);
	return { load, table: JSON.parse(await text(`${at(crate)}/index.json`)), cases: cases[crate] };
}
const packages = Object.fromEntries(await Promise.all(Object.keys(cases).map(async (crate) => [crate, await loaded(crate)])));
const kept = await loaded("kept");
const { bindNative } = await import(`${at("slab")}/native.mjs`);
const require = createRequire(import.meta.url);
const raw = Object.fromEntries(["slab", "kept"].map((it) => [it, require(`${at(it)}/${it}.node`)]));
const read = (crate, file) => text(`${folder}/${crate}/${file}`).catch(() => undefined);

// What a handle of each crate is, a use of one, by the API and below it, and what has to be so after all others are done.
const uses = {
	async misuse() {
		const { Cache } = (await packages.slab.load()).slab;
		const cache = Cache.new(64, 4, 1000n);
		return {
			handles: [cache, raw.slab["Cache::new"](64, 4, 1000n)],
			takes: [Cache.used, raw.slab["Cache::used"]],
			work: (i) => Cache.advance(cache, BigInt(i)),
			holds: () => Cache.used(cache) === 0n,
		};
	},
	async kept() {
		const api = await kept.load();
		const { Page, Reader } = api.kept;
		const page = Page.new(api.borrowBytes(new Uint8Array(1000)));
		const reader = Page.reader(page);
		return {
			handles: [reader, raw.kept["Page::reader"](raw.kept["Page::new"](new Uint8Array(1)))],
			takes: [Reader.next, raw.kept["Reader::next"]],
			work: () => {
				const it = Page.reader(page);
				try {
					Reader.next(it);
				} finally {
					it[Symbol.dispose]();
				}
			},
			holds: () => api.kept.sum(reader) === 0n,
		};
	},
};

if (isMainThread) {
	const consumer = await import(`${folder}/consumer.mjs`);
	for (const it of await suite({ bindNative, packages, kept, raw, read, collect, consumer, only })) console.log(it);
	for (const part of ["misuse", "kept"].filter(has)) {
		await threads(part);
		console.log(`threads: each has its own handles of ${part === "kept" ? "kept" : "slab"}`);
	}
} else {
	// Another thread loads the same library again, while the first one uses it too.
	parentPort.postMessage(await suite({ bindNative, packages, kept, raw, read, collect, consumer: null, only }));
}

async function threads(part) {
	const { handles, takes, work, holds } = await uses[part]();
	// No handle gets to another thread: what comes of it there is another object, which no function takes.
	const { port1, port2 } = new MessageChannel();
	for (const it of handles) {
		let copy;
		try {
			copy = structuredClone(it);
			port1.postMessage(it);
		} catch {
			continue;
		}
		for (const use of takes) {
			try {
				use(copy);
			} catch (error) {
				if (error instanceof TypeError) continue;
				throw error;
			}
			throw new Error("another thread got a handle");
		}
	}
	port1.close();
	port2.close();
	const workers = Array.from({ length: 2 }, () => new Promise((resolve, reject) => {
		const it = new Worker(new URL(import.meta.url), { workerData: [folder, part] });
		it.on("message", resolve);
		it.on("error", reject);
		it.on("exit", (code) => code && reject(new Error(`a worker ended with ${code}`)));
	}));
	for (let i = 0; i < 1000; i++) work(i);
	await Promise.all(workers);
	if (!holds()) throw new Error("a worker changed a handle of another's");
}
