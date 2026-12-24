// Runs a module in V8 for `engines.py`, which asks for each thing by a line of JSON and gets one back.

import { createInterface } from "node:readline";

let exports;
let memory;

const argument = ([type, value]) => {
  if (type === "i64") return BigInt(value);
  return type === "f32" ? new Float32Array(new Uint32Array([value]).buffer)[0] : value;
};

// Each as a number without a sign, or a float's bits. JavaScript has several results as an array, and gives no types, so a
// float that is whole looks like an integer.
const result = (type, value) => {
  if (type === "i64") return String(BigInt.asUintN(64, value));
  return String(type === "f32" ? new Uint32Array(new Float32Array([value]).buffer)[0] : value >>> 0);
};

const commands = {
  load(hex) {
    ({ exports } = new WebAssembly.Instance(new WebAssembly.Module(Buffer.from(hex, "hex"))));
    ({ memory } = exports);
    return memory.buffer.byteLength;
  },
  validate: (hex) => WebAssembly.validate(Buffer.from(hex, "hex")),
  size: () => memory.buffer.byteLength,
  grow: (pages) => memory.grow(pages),
  write(at, hex) {
    new Uint8Array(memory.buffer).set(Buffer.from(hex, "hex"), at);
    return null;
  },
  read: (at, count) => Buffer.from(memory.buffer, at, count).toString("hex"),
  call(name, types, ...words) {
    const found = exports[name](...words.map(argument));
    const values = types.length === 1 ? [found] : found;
    return types.map((type, index) => result(type, values[index]));
  },
};

for await (const line of createInterface({ input: process.stdin })) {
  const [command, ...words] = JSON.parse(line);
  let answer;
  try {
    answer = { value: commands[command](...words) };
  } catch (error) {
    answer = { trap: String(error) };
  }
  process.stdout.write(`${JSON.stringify(answer)}\n`);
}
