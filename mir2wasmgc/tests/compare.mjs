// Calls the functions of a module as Rust did, and compares each result.
//
//     run.mjs compare.mjs JSON
//
// JSON is `{ modules, answers }`. Each line of the file `answers` has a function's name, its arguments, and what it gave, as
// `type:value`. A float is its bits. For each module it gives how often it called each function, and what was wrong.

const view = new DataView(new ArrayBuffer(8));

/** The WebAssembly values of one of the source. */
function read(text) {
	const [type, value] = text.split(":");
	if (type === "bool") return [value === "true" ? 1 : 0];
	if (value === "nan") return [NaN];
	const it = BigInt(value);
	view.setBigUint64(0, BigInt.asUintN(64, it));
	if (type === "f32") return [view.getFloat32(4)];
	if (type === "f64") return [view.getFloat64(0)];
	const bits = type.endsWith("size") ? 64 : Number(type.slice(1));
	if (bits === 128) return [BigInt.asIntN(64, it), BigInt.asIntN(64, it >> 64n)];
	return bits === 64 ? [BigInt.asIntN(64, it)] : [Number(BigInt.asIntN(32, it))];
}

function compare(own, lines) {
	const called = {};
	const wrong = [];
	for (const line of lines) {
		const [name, ...values] = line.split(" ");
		const want = read(values.pop());
		if (!(name in own)) continue;
		called[name] = (called[name] ?? 0) + 1;
		let got;
		try {
			got = [own[name](...values.flatMap(read))].flat();
		} catch (error) {
			got = [String(error)];
		}
		if (got.length !== want.length || got.some((it, i) => !Object.is(it, want[i]))) wrong.push(`${line}: ${got}`);
	}
	return { called, wrong: wrong.length, first: wrong.slice(0, 30) };
}

export async function main([given], host) {
	const { modules, answers } = JSON.parse(given);
	const lines = (await host.text(answers)).split("\n").slice(0, -1);
	const found = [];
	for (const it of modules) {
		const { instance } = await WebAssembly.instantiate(await host.bytes(it));
		found.push(compare(instance.exports, lines));
	}
	return found;
}
