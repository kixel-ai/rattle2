// run.mjs SCRIPT ARGUMENT...
//
// Runs a script's `main` in this engine, and prints what it gives as JSON. `browser.mjs` does the same in Chromium. `main` gets
// the arguments, and how to read a file. It calls `goes` now and then if it takes long.

import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const [script, ...all] = process.argv.slice(2);
const { main } = await import(resolve(script));
const host = {
	text: async (path) => (existsSync(path) ? readFileSync(path, "utf8") : undefined),
	bytes: async (path) => readFileSync(path),
	load: (path) => import(resolve(path)),
	goes: () => {},
};
console.log(JSON.stringify(await main(all, host)));
