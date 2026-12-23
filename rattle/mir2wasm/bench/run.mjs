// run.mjs PROGRAM MODULE...
//
// Prints how many nanoseconds V8 takes for a call of each export, by module, as JSON. The modules take turns, and each
// number is the least of many samples, since whatever else the host does only adds to one. Also hashes what the calls gave,
// which has to be the same for every module.

import { readFileSync } from "node:fs";

const [program, ...paths] = process.argv.slice(2);
const SAMPLES = 40;
const SAMPLE_MS = 8;

const load = (path) => {
  const module = new WebAssembly.Module(readFileSync(path));
  // Rust's standard library asks for WASI, which nothing here calls.
  const imports = {};
  for (const { module: from, name } of WebAssembly.Module.imports(module)) {
    (imports[from] ??= {})[name] = () => {
      throw new Error(`${name} was called`);
    };
  }
  const { exports } = new WebAssembly.Instance(module, imports);
  // Ours takes addresses as 64 bits, as Rattle's MIR has them.
  const isOurs = Object.keys(exports).some((it) => it.includes("::"));
  return { exports, word: isOurs ? BigInt : Number, isOurs, at: exports.memory.grow(1) * 0x10000 };
};

// Each gives a function that makes one call, and what to hash after it.
const workloads = {
  varint({ exports, word, isOurs, at }) {
    const memory = new Uint8Array(exports.memory.buffer);
    // QUIC's forms of 1, 2, 4 and 8 bytes, and then the numbers that these say, the lowest byte first.
    const cases = [
      [0, 0x25, 1, 2, 3, 4, 5, 6, 7, 8],
      [0, 0x7b, 0xbd, 2, 3, 4, 5, 6, 7, 8],
      [0, 0x9d, 0x7f, 0x3e, 0x7d, 4, 5, 6, 7, 8],
      [0, 0xc2, 0x19, 0x7c, 0x5e, 0xff, 0x14, 0xe8, 0x8c, 8],
      [0, 0x25, 0, 0, 0, 0, 0, 0, 0],
      [0, 0xbd, 0x3b, 0, 0, 0, 0, 0, 0],
      [0, 0x7d, 0x3e, 0x7f, 0x1d, 0, 0, 0, 0],
      [0, 0x8c, 0xe8, 0x14, 0xff, 0x5e, 0x7c, 0x19, 0x02],
    ];
    cases.forEach((it, index) => memory.set(it, at + 16 * index));
    const all = cases.map((_, index) => word(at + 16 * index));
    const count = word(10);
    return ["value", "rest", "size", "written"].map((name) => {
      const places = name === "value" || name === "rest" ? all.slice(0, 4) : all.slice(4);
      const call = exports[isOurs ? `varint::${name}` : name];
      let next = 0;
      return { name, call: () => call(places[next++ & 3], count), hash: () => places.map((it) => BigInt.asUintN(64, call(it, count))) };
    });
  },
  comb({ exports, word, isOurs, at }) {
    const [start, n] = [1024, 960];
    const samples = new Float32Array(exports.memory.buffer, at, start + n);
    const weights = at + 4 * samples.length;
    new Float32Array(exports.memory.buffer, weights, 120).set(Array.from({ length: 120 }, (_, it) => (it + 1) / 121));
    const results = weights + 480;
    const reset = () => samples.forEach((_, it) => (samples[it] = Math.sin(it) / 2));
    const call = isOurs ? combRun(exports, at, weights, results, start, n) : () => exports.run(at, weights, start, n);
    reset();
    const hash = () => {
      reset();
      const isDone = call();
      return [isDone, ...new Uint32Array(exports.memory.buffer, at, samples.length)];
    };
    return [{ name: "filter_in_place", call, hash }];
  },
};

// What `run` of `src/lib.rs` does. Structs come back through memory, and go in as their fields.
const combRun = (exports, samples, weights, results, at, n) => {
  const view = new DataView(exports.memory.buffer);
  const u64 = (it) => view.getBigUint64(results + it, true);
  const u8 = (it) => view.getUint8(results + it);
  const f32 = (it) => view.getFloat32(results + it, true);
  const filter = (it) => [u64(it), f32(it + 8), u8(it + 12)];
  const window = [1, BigInt(weights), 120n];
  return () => {
    exports["comb::filter"](100n, 0.5, 0, results);
    exports["comb::filter"](150n, 0.25, 1, results + 16);
    exports["comb::fade"](...filter(0), ...filter(16), ...window, results + 32);
    exports["comb::comb"](...filter(32), ...filter(48), 1, u64(64), u64(72), BigInt(at), BigInt(n), results + 80);
    const comb = [...filter(80), ...filter(96), u64(112) === 0n ? 0 : 1, u64(112), u64(120), u64(128), u64(136)];
    return exports["comb::filter_in_place"](BigInt(samples), BigInt(at + n), ...comb) ^ 1;
  };
};

const now = () => performance.now();
const spin = (call, count) => {
  const start = now();
  for (let it = 0; it < count; it++) call();
  return now() - start;
};

const modules = paths.map((path) => workloads[program](load(path)));
const answer = modules[0].map(({ name }, index) => {
  const runs = modules.map((it) => it[index]);
  const hashes = runs.map((it) => String(it.hash()));
  if (new Set(hashes).size !== 1) throw new Error(`${name} doesn't give the same in every module`);
  const counts = runs.map(({ call }) => {
    // Until V8 has compiled it as well as it does.
    let count = 1;
    while (spin(call, count) < SAMPLE_MS * 4) count *= 2;
    return Math.ceil(count / 4);
  });
  const best = runs.map(() => Infinity);
  for (let sample = 0; sample < SAMPLES; sample++) {
    runs.forEach(({ call }, it) => (best[it] = Math.min(best[it], (spin(call, counts[it]) / counts[it]) * 1e6)));
  }
  return [name, best];
});
console.log(JSON.stringify(Object.fromEntries(answer)));
