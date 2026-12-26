// Each trial visits the entire checked set, even for slow, asynchronous
// scripts. As in bench.mjs, warm up first and take seven alternating samples.
export function paired() {
	const pending: (() => Promise<void>)[] = [];
	const times = {};
	const names = new Set();
	function measure(name, inputs, wasm, js) {
		if (names.has(name)) throw new Error("duplicate measurement " + name);
		names.add(name);
		if (!inputs.length) throw new Error("no inputs for " + name);
		pending.push(async () => {
			const samples = { wasm: [], js: [] };
			const outputs = new Array(inputs.length);
			async function sample(call, runs) {
				const start = performance.now();
				for (let n = 0; n < runs; n++) {
					for (let i = 0; i < inputs.length; i++) {
						const result = call(inputs[i]);
						outputs[i] = result instanceof Promise ? await result : result;
					}
				}
				const elapsed = performance.now() - start;
				if (outputs.some((v) => v === undefined)) throw new Error("missing result for " + name);
				return elapsed;
			}
			const runs = { wasm: 1, js: 1 };
			for (const [side, call] of Object.entries({ wasm, js })) {
				while (await sample(call, runs[side]) < 4) runs[side] *= 2;
			}
			for (let i = 0; i < 7; i++) {
				for (const [side, call] of Object.entries(i % 2 ? { js, wasm } : { wasm, js })) {
					const ms = await sample(call, runs[side]);
					samples[side].push(ms * 1e6 / (runs[side] * inputs.length));
				}
			}
			times[name] = Object.fromEntries(Object.entries(samples).map(([side, values]) => {
				values.sort((a, b) => a - b);
				return [side, [values[3], values[0], values[6]]];
			}));
		});
	}
	return { measure, async run() {
		for (const trial of pending) await trial();
		return times;
	} };
}
