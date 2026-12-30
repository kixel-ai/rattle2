// The calls that Rattle's interpreter recorded, through the native package of a crate, in the engine that runs this. The same class of
// the WebAssembly backend's tests makes each value by the public API, so both packages have to agree with the interpreter by the same
// steps.
import { Web } from "../../mir2llvm/tests/shared.mjs";
import { replay } from "../../mir2llvm/tests/replay.mjs";

// The description of a native package, as that class has it of a WebAssembly one. A list there has a memory, of one type.
export function described({ names, types, functions, bindings }) {
	let made = 0;
	const variant = ({ name, members }) => ({ name, members, make: made++ });
	const of = ({ is }) => {
		if (is.struct) return { struct: variant(is.struct) };
		if (is.enum) return { enum: is.enum.map(variant) };
		if (is.option) {
			const members = [{ name: null, of: is.option[0] }];
			return { enum: [{ name: "None", members: [] }, { name: "Some", members }].map(variant) };
		}
		if (is.vec !== undefined) return { vec: { memory: is.vec } };
		if (is.lent !== undefined) return { slice: { memory: is.lent } };
		if (is === "string" || is === "text") return { [is]: { memory: -1 } };
		return is;
	};
	// A region is only ever of bytes.
	const memories = types.map((_, i) => ({ of: i, linear: 1 }));
	memories[-1] = { of: -1 };
	return {
		names,
		bindings,
		memories,
		types: types.map(of),
		copy: types.flatMap(({ is_copy }, i) => is_copy ? [i] : []),
		functions: functions.map((fn) => ({
			...fn,
			call: callOf(fn.export),
			parameters: fn.parameters.map(({ of, access }) => ({ of, lent: access === "region" ? of : null, is_changed: access === "unique" })),
		})),
	};
}

// `slab::cache::impl-Cache::new` is recorded as `Cache::new`, and `kept::impl-Reader-a::next` as `Reader::next`.
function callOf(path) {
	const [, own] = path.split("::impl-");
	return own?.replace(/^(\w+)-\w+::/, "$1::") ?? path.split("::").at(-1);
}

/** `read` gives the text of a file in the crate's `mir`, or `undefined` if it has none. */
export async function recorded({ api, table, cases, read }) {
	const description = described(table);
	return replay(new Web(api, description), description.functions, read, cases);
}
