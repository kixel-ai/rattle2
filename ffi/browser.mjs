// Compare the caller-facing parity corpus in Node, Bun and headless Chromium.
// The parity bundle is built by parity/js/build.ts and uses the same generated
// files and interpreter runner in each engine.

import { execFileSync } from "node:child_process";
import { join, resolve } from "node:path";

if (process.argv[2] !== "--cores" || !process.argv[3]) {
	throw new Error("usage: browser.mjs --cores PACKAGE");
}

const folder = resolve(process.argv[3]);
const runner = resolve("mir2llvm/tests/run");
const results = ["node", "bun", "chromium"].map((engine) => {
	const browser = engine === "chromium";
	const output = execFileSync(browser ? "node" : engine, [
		join(runner, browser ? "browser.mjs" : "run.mjs"), join(folder, "compare.mjs"), folder,
	], { encoding: "utf8" });
	const { report, times } = JSON.parse(output);
	console.log(engine + " passed, ns per call", times);
	return report;
});
if (new Set(results).size !== 1) throw new Error(results.join("\n"));
console.log(results[0]);
