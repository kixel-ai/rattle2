// Asks for blocks and lends slices that are too long.
//
//     run.mjs lengths.mjs JSON
//
// JSON has two modules for each kind: one whose `asks` allocates that many bytes, and `varint`.

const said = (run) => {
	try {
		run();
		return "fine";
	} catch (error) {
		// Each engine has other words for it.
		return error instanceof WebAssembly.RuntimeError && /unreachable/i.test(error.message) ? "unreachable" : String(error);
	}
};

export async function main([given], host) {
	const load = async (file) => (await WebAssembly.instantiate(await host.bytes(file))).instance.exports;
	const found = [];
	for (const files of JSON.parse(given)) {
		const [{ asks }, own] = await Promise.all(files.map(load));
		const start = own.memory ? own.heap.value : own.$new_u8(4);
		// The host's own mistake: a negative length, and one that goes past the end of an array or into the sign.
		const lengths = [4, -1, own.memory ? 2 ** 31 : 5];
		found.push({
			asked: [8n, 1n << 31n, (1n << 32n) + 8n].map((it) => asks(it)),
			lent: lengths.map((it) => said(() => own.size(start, it))),
		});
	}
	return found;
}
