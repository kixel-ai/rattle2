// Runs a module in V8 for `engines.py`, which asks for each thing by a line of JSON and gets one back.

import { createInterface } from "node:readline";

let exports;
let memory;

const argument = ([type, value]) => {
  if (type === "i64") return BigInt(value);
  return type === "f32" ? new Float32Array(new Uint32Array([value]).buffer)[0] : value;
};

const result = (value) => {
  if (value === undefined) return null;
  return String(typeof value === "bigint" ? BigInt.asUintN(64, value) : value >>> 0);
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
  call: (name, ...words) => result(exports[name](...words.map(argument))),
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
