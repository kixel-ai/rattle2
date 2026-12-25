// Runs the same checks in headless Chromium as `replay.mjs` and `packages.ts` do in the other engines.
//
//     browser.mjs MODULES CRATES CRATE[,NAME=EXPORT...]...
//
// MODULES has the packages, each with its `types.json`, and `packages.js`. CRATES has the folder of each crate, for what the
// interpreter did. Chromium gets all files from here, without their types, and says how it went.

import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";

let noise = "";
const [modules, crates, ...all] = process.argv.slice(2);
const FOLDERS = { modules: resolve(modules), crates: resolve(crates), tests: import.meta.dirname };
const PAGE = `<!doctype html>
<script type="module">
	const text = async (path) => {
		const it = await fetch(path);
		return it.ok ? it.text() : undefined;
	};
	const run = async () => {
		const { replay } = await import("/tests/replay.mjs");
		const found = { packages: (await import("/modules/packages.js")).run() };
		const rs = await import("/modules/js_std/rs.ts");
		for (const [name, ...cases] of ${JSON.stringify(all.map((it) => it.split(",")))}) {
			await fetch("/at", { method: "POST", body: name });
			const own = await import("/modules/" + name + "/index.ts");
			const types = JSON.parse(await text("/modules/" + name + "/types.json"));
			found[name] = await replay(own, rs, types, (it) => text("/crates/" + name + "/mir/" + it), cases);
		}
		return found;
	};
	const body = await run().then(JSON.stringify, (it) => JSON.stringify({ failed: String(it.stack ?? it) }));
	await fetch("/done", { method: "POST", body });
</script>`;

const { promise: said, resolve: say, reject: fail } = Promise.withResolvers();
// The page says of any error that it has, and asks for something at each step. So only a browser that is stuck gets here, however
// slow the host is.
let at = "before the first package";
const patience = setTimeout(() => fail(new Error(`Chromium said nothing more, ${at}:\n${noise}`)), 120_000);
const server = createServer(async (request, response) => {
	patience.refresh();
	const { pathname } = new URL(request.url, "http://localhost");
	if (pathname === "/at") {
		let name = "";
		for await (const it of request) name += it;
		at = `at ${name}`;
		response.end();
		return;
	}
	if (pathname === "/done") {
		let body = "";
		for await (const it of request) body += it;
		response.end();
		say(body);
		return;
	}
	if (pathname === "/") {
		response.setHeader("content-type", "text/html").end(PAGE);
		return;
	}
	const [, folder, ...rest] = pathname.split("/");
	const file = folder in FOLDERS && !rest.includes("..") ? join(FOLDERS[folder], ...rest) : "";
	if (!existsSync(file)) {
		response.writeHead(404).end();
		return;
	}
	const text = readFileSync(file, "utf8");
	const isScript = [".ts", ".js", ".mjs"].includes(extname(file));
	response.setHeader("content-type", isScript ? "text/javascript" : "text/plain");
	response.end(extname(file) === ".ts" ? stripTypeScriptTypes(text) : text);
}).listen(0, "127.0.0.1");
await once(server, "listening");
const { port } = server.address();

const profile = mkdtempSync(join(tmpdir(), "chromium-"));
// It opens only the page above, and its own sandbox needs user namespaces, which not every host allows.
const flags = ["--no-sandbox", "--disable-gpu", "--disable-background-networking", `--user-data-dir=${profile}`, "--remote-debugging-port=0"];
const chromium = spawn("chromium-headless", [...flags, `http://127.0.0.1:${port}/`], { stdio: ["ignore", "ignore", "pipe"] });
chromium.stderr.on("data", (it) => (noise += it));
chromium.on("error", fail);
chromium.on("exit", (code) => fail(new Error(`Chromium ended with ${code}:\n${noise}`)));

try {
	console.log(await said);
} finally {
	clearTimeout(patience);
	if (chromium.exitCode === null && chromium.kill()) await once(chromium, "exit");
	server.close();
	rmSync(profile, { recursive: true, force: true });
}
