// browser.mjs SCRIPT ARGUMENT...
//
// Runs a script's `main` in headless Chromium, as `run.mjs` does in Node and Bun. All paths in the arguments are absolute. A page
// gets each file from here, by its path, and says how it went. `JS_FLAGS` has flags for V8, whose own lines are then printed first.

import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";

const [script, ...all] = process.argv.slice(2);
// Only this page knows it, so no other one can read files here.
const key = crypto.randomUUID();
const PAGE = `<!doctype html>
<script type="module">
	const get = (path) => fetch("/${key}" + path);
	const host = {
		text: async (path) => {
			const it = await get(path);
			return it.ok ? it.text() : undefined;
		},
		bytes: async (path) => new Uint8Array(await (await get(path)).arrayBuffer()),
		load: (path) => import("/${key}" + path),
	};
	const run = async () => (await host.load(${JSON.stringify(resolve(script))})).main(${JSON.stringify(all)}, host);
	const body = await run().then(JSON.stringify, (it) => JSON.stringify({ failed: String(it.stack ?? it) }));
	await fetch("/${key}/done", { method: "POST", body });
</script>`;

let noise = "";
const { promise: said, resolve: say, reject: fail } = Promise.withResolvers();
// The page says of any error that it has, so only a browser that never opens it gets here.
const patience = setTimeout(() => fail(new Error(`Chromium said nothing:\n${noise}`)), 240_000);
const server = createServer(async (request, response) => {
	const { pathname } = new URL(request.url, "http://localhost");
	// A page that no other can look into gets a clock of 5 µs, and not of 100.
	response.setHeader("cross-origin-opener-policy", "same-origin");
	response.setHeader("cross-origin-embedder-policy", "require-corp");
	if (pathname === `/${key}`) {
		response.setHeader("content-type", "text/html").end(PAGE);
		return;
	}
	const file = pathname.startsWith(`/${key}/`) ? pathname.slice(key.length + 1) : "";
	if (file === "/done") {
		let body = "";
		for await (const it of request) body += it;
		response.end();
		say(body);
		return;
	}
	if (!existsSync(file)) {
		response.writeHead(404).end();
		return;
	}
	const isScript = [".js", ".mjs"].includes(extname(file));
	response.setHeader("content-type", isScript ? "text/javascript" : "application/octet-stream");
	response.end(readFileSync(file));
}).listen(0, "127.0.0.1");
await once(server, "listening");

const profile = mkdtempSync(join(tmpdir(), "chromium-"));
// It opens only the page above, and its own sandbox needs user namespaces, which not every host allows.
const flags = ["--no-sandbox", "--disable-gpu", "--disable-background-networking", `--user-data-dir=${profile}`, "--remote-debugging-port=0"];
const { JS_FLAGS } = process.env;
if (JS_FLAGS !== undefined) flags.push(`--js-flags=${JS_FLAGS}`);
const stdio = ["ignore", JS_FLAGS === undefined ? "ignore" : "inherit", "pipe"];
const chromium = spawn("chromium-headless", [...flags, `http://127.0.0.1:${server.address().port}/${key}`], { stdio });
chromium.stderr.on("data", (it) => (noise += it));
chromium.on("error", fail);
chromium.on("exit", (code) => fail(new Error(`Chromium ended with ${code}:\n${noise}`)));

try {
	const text = await said;
	const { failed } = JSON.parse(text);
	if (failed !== undefined) throw new Error(failed);
	console.log(text);
} finally {
	clearTimeout(patience);
	if (chromium.exitCode === null && chromium.kill()) await once(chromium, "exit");
	server.close();
	rmSync(profile, { recursive: true, force: true });
}
