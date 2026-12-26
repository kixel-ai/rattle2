// Runs the caller-facing differential corpus in Node, Bun and headless Chromium.
// `test.ts` replays the generated binding on its recorded vectors.

import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

// This path needs no rust2 installation. Use the file loaders and worker of
// the interpreter tests so every engine runs the very same bundle.
if (process.argv[2] === "--cores") {
	const folder = resolve(process.argv[3]);
	const runner = resolve("mir2wasmgc/tests/run");
	const results = ["node", "bun", "chromium"].map((engine) => {
		const browser = engine === "chromium";
		const out = execFileSync(browser ? "node" : engine, [
			join(runner, browser ? "browser.mjs" : "run.mjs"), join(folder, "compare.mjs"), folder,
		], { encoding: "utf8" });
		const { report, times } = JSON.parse(out);
		console.log(engine + " passed, ns per call", times);
		return report;
	});
	if (new Set(results).size !== 1) throw new Error(results.join("\n"));
	console.log(results[0]);
	process.exit(0);
}
const { agree } = await import("./test.ts");

const vectors = readFileSync(process.argv[2]);
const MIME = { ".js": "text/javascript", ".ts": "text/javascript", ".wasm": "application/wasm" };
const PAGE = `<!doctype html>
<script type="importmap">{ "imports": { "@rust2/std": "/node_modules/@rust2/std/std.js" } }</script>
<script type="module">
	const run = async () => (await import("/test.ts")).agree(await (await fetch("/vectors")).text());
	const body = await run().then((it) => "agrees on " + it, (it) => "fails: " + (it.stack ?? it));
	await fetch("/done", { method: "POST", body });
</script>`;

const { promise: said, resolve: say, reject: fail } = Promise.withResolvers();
const server = createServer(async (request, response) => {
	const path = new URL(request.url, "http://localhost").pathname;
	if (path === "/done") {
		let body = "";
		for await (const it of request) body += it;
		response.end();
		say(body);
	} else if (path === "/") response.setHeader("content-type", "text/html").end(PAGE);
	else if (path === "/vectors") response.end(vectors);
	else {
		const kind = extname(path);
		try {
			const file = readFileSync(join(import.meta.dirname, path));
			response.setHeader("content-type", MIME[kind]).end(kind === ".ts" ? stripTypeScriptTypes(file.toString()) : file);
		} catch (error) {
			response.writeHead(404).end();
			if (path !== "/favicon.ico") fail(error);
		}
	}
}).listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address();

const profile = mkdtempSync(join(tmpdir(), "chromium-"));
// It opens only the page above, and its own sandbox needs user namespaces, which not every host allows.
const flags = ["--no-sandbox", "--disable-gpu", "--disable-background-networking", `--user-data-dir=${profile}`, "--remote-debugging-port=0"];
const chromium = spawn("chromium-headless", [...flags, `http://127.0.0.1:${port}/`], { stdio: ["ignore", "ignore", "pipe"] });
let noise = "";
chromium.stderr.on("data", (it) => (noise += it));
chromium.on("error", fail);
chromium.on("exit", (code) => fail(new Error(`Chromium ended with ${code}:\n${noise}`)));

const bunCode = `import { readFileSync } from "node:fs";
const { agree } = await import(${JSON.stringify(pathToFileURL(join(import.meta.dirname, "test.ts")).href)});
try { console.log("agrees on " + await agree(readFileSync(${JSON.stringify(process.argv[2])}, "utf8"))); }
catch (error) { console.error(error.stack ?? error); process.exitCode = 1; }`;
const bun = spawn("bun", ["--eval", bunCode], { stdio: ["ignore", "pipe", "pipe"] });
let bunText = "";
bun.stdout.on("data", (it) => (bunText += it));
let bunNoise = "";
bun.stderr.on("data", (it) => (bunNoise += it));
const bunDone = once(bun, "close").then(([code]) => {
	if (code !== 0) return `fails: Bun ended with ${code}:\n${bunNoise}`;
	return bunText.trim();
});

try {
	const node = await agree(vectors.toString()).then((it) => `agrees on ${it}`, (it) => `fails: ${it.stack ?? it}`);
	const answers = { Node: node, Bun: await bunDone, Chromium: await said };
	for (const [where, it] of Object.entries(answers)) console.log(`TypeScript binding in ${where} ${it}`);
	if (Object.values(answers).some((it) => !it.startsWith("agrees"))) process.exitCode = 1;
} finally {
	if (chromium.exitCode === null && chromium.kill()) await once(chromium, "exit");
	if (bun.exitCode === null && bun.kill()) await once(bun, "exit");
	server.close();
	rmSync(profile, { recursive: true, force: true });
}
