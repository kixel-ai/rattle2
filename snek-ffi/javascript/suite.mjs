// All that each engine runs of the native packages: the interpreter's recordings, what none of them has, and the program that also
// runs over WebAssembly.
import { handshake } from "./handshake.mjs";
import { borrowers } from "./kept.mjs";
import { misuse } from "./misuse.mjs";
import { recorded } from "./replay.mjs";

// `packages` has the `load`, the table and the recorded case functions of each crate. `kept` has the first two, of a crate that the
// interpreter recorded no call of. `bindNative` is what loads `slab` itself. `raw` has the native functions of `slab` and of `kept`. `read` gives the text of one of a crate's
// files, and `consumer` is the program over this engine's packages.
export async function suite({ bindNative, packages, kept, raw, read, collect, consumer, only }) {
	const lines = [];
	const apis = {};
	for (const [crate, { load, table, cases }] of Object.entries(packages)) {
		const api = apis[crate] = await load();
		if (only && only !== "replay") continue;
		const { calls, cases: count, drops, uncalled, wrong, first } = await recorded({ api, table, cases, read: (file) => read(crate, file) });
		if (wrong || uncalled.length) throw new Error(`${crate}: ${wrong} wrong, not called: ${uncalled}\n${first.join("\n")}`);
		lines.push(`${crate}: ${calls} calls, ${count} cases and ${drops} drops as the interpreter has them`);
	}
	if (!only || only === "misuse") {
		misuse({ ...apis, raw: raw.slab, table: packages.slab.table, collect });
		handshake({ bindNative, raw: raw.slab, table: packages.slab.table });
		lines.push("misuse: refused");
	}
	if (!only || only === "kept") {
		await borrowers({ kept: await kept.load(), raw: raw.kept, table: kept.table, collect });
		lines.push("kept: each borrow stands until it is ended, and no longer");
	}
	if (!only || only === "consumer") lines.push(`consumer: ${await consumer.run()}`);
	return lines;
}
