// Runs the `main` of scripts in one headless Chromium, as `run.mjs` does in Node and Bun, until its input ends.
//
//     browser.mjs [SCRIPT ARGUMENT...]
//
// With a SCRIPT it runs only that, and prints what it gives. `JS_FLAGS` then has flags for V8, whose own lines are printed first.
// Otherwise each line of the input is `{ id, script, arguments }`, and that of the answer `{ id, said }`, in which `said` is
// `{ gave }` or `{ failed }`. All paths are absolute. Each script has a worker of its own, so all run at once, and none sees what
// another one left. They get each file from here, by its path, and TypeScript without its types.

import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";
import { createInterface } from "node:readline";

// How long Chromium may ask for nothing while a script runs. A script that goes on says so, however slow the host is.
const PATIENCE = 240_000;
// Only this page knows it, so no other one can read files here.
const key = crypto.randomUUID();

const WORKER = `
const get = (path) => fetch("/${key}/file" + path);
let last = 0;
const host = {
	text: async (path) => {
		const it = await get(path);
		return it.ok ? it.text() : undefined;
	},
	bytes: async (path) => new Uint8Array(await (await get(path)).arrayBuffer()),
	load: (path) => import("/${key}/file" + path),
	goes: () => {
		if (performance.now() - last < 1000) return;
		last = performance.now();
		// It is only for the server's clock.
		fetch("/${key}/goes").catch(() => {});
	},
};
const { id, script, all } = await (await fetch("/${key}/job/" + self.name)).json();
const run = async () => (await host.load(script)).main(all, host);
const said = await run().then((gave) => ({ gave }), (it) => ({ failed: String(it?.stack ?? it) }));
await fetch("/${key}/said/" + id, { method: "POST", body: JSON.stringify(said) });
self.close();
`;

const PAGE = `<!doctype html>
<script type="module">
	const failed = (id, why) => fetch("/${key}/said/" + id, { method: "POST", body: JSON.stringify({ failed: why }) });
	new EventSource("/${key}/jobs").onmessage = ({ data: id }) => {
		const worker = new Worker("/${key}/worker", { type: "module", name: id });
		worker.onerror = (it) => failed(id, "its worker failed: " + it.message);
	};
</script>`;

const [only, ...given] = process.argv.slice(2);
const { promise: ended, resolve: end } = Promise.withResolvers();
const answer = (id, said) => {
	if (only === undefined) return console.log(JSON.stringify({ id, said }));
	if (said.failed === undefined) console.log(JSON.stringify(said.gave));
	else console.error(said.failed);
	process.exitCode = said.failed === undefined ? 0 : 1;
	end();
};

/** The scripts that haven't said anything yet, by their ids. */
const jobs = new Map();
let [noise, page, broken, patience] = ["", undefined, undefined, undefined];

const say = (id, said) => {
	// A worker that failed may have said something before.
	if (jobs.delete(id)) answer(id, said);
};
/** Fails all that run, and all that come. */
const fail = (why) => {
	broken ??= `${why}:\n${noise}`;
	for (const id of [...jobs.keys()]) say(id, { failed: broken });
};
/** Something happened, so the time starts again. */
const goes = () => {
	clearTimeout(patience);
	if (jobs.size === 0) return;
	patience = setTimeout(() => {
		const names = [...jobs.values()].map((it) => [it.script, ...it.all].join(" "));
		fail(`Chromium did nothing for ${PATIENCE / 1000} seconds, and hasn't finished\n${names.join("\n")}\n`);
	}, PATIENCE);
};

const serve = async (request, response) => {
	const { pathname } = new URL(request.url, "http://localhost");
	if (!pathname.startsWith(`/${key}`)) {
		response.writeHead(404).end();
		return;
	}
	goes();
	// A page that no other can look into gets a clock of 5 µs, and not of 100. Its workers need the same.
	response.setHeader("cross-origin-opener-policy", "same-origin");
	response.setHeader("cross-origin-embedder-policy", "require-corp");
	const path = decodeURIComponent(pathname.slice(key.length + 1));
	const [, what, id] = path.split("/");
	const give = (type, body) => response.setHeader("content-type", type).end(body);
	if (what === undefined) give("text/html", PAGE);
	else if (what === "worker") give("text/javascript", WORKER);
	else if (what === "goes") response.writeHead(204).end();
	else if (what === "job") give("application/json", JSON.stringify(jobs.get(Number(id))));
	else if (what === "jobs") {
		page = response.writeHead(200, { "content-type": "text/event-stream" });
		page.flushHeaders();
		for (const id of jobs.keys()) page.write(`data: ${id}\n\n`);
	} else if (what === "said") {
		let body = "";
		request.setEncoding("utf8");
		for await (const it of request) body += it;
		response.writeHead(204).end();
		say(Number(id), JSON.parse(body));
		goes();
	} else {
		const file = path.slice("/file".length);
		if (what !== "file" || !existsSync(file)) {
			response.writeHead(404).end();
			return;
		}
		const type = extname(file);
		const isScript = [".ts", ".js", ".mjs"].includes(type);
		const body = readFileSync(file);
		give(isScript ? "text/javascript" : "application/octet-stream", type === ".ts" ? stripTypeScriptTypes(String(body)) : body);
	}
};
const server = createServer((request, response) =>
	serve(request, response).catch((it) => {
		// Only the script that asked fails, such as for TypeScript that Node can't read. The others go on.
		console.error(`${request.url}: ${it?.stack ?? it}`);
		if (!response.headersSent) response.writeHead(500);
		response.end();
	}),
).listen(0, "127.0.0.1");
await once(server, "listening");

const profile = mkdtempSync(join(tmpdir(), "chromium-"));
// It opens only the page above, and its own sandbox needs user namespaces, which not every host allows.
const flags = ["--no-sandbox", "--disable-gpu", "--disable-background-networking", `--user-data-dir=${profile}`, "--remote-debugging-port=0"];
const JS_FLAGS = only === undefined ? undefined : process.env.JS_FLAGS;
if (JS_FLAGS !== undefined) flags.push(`--js-flags=${JS_FLAGS}`);
const stdio = ["ignore", JS_FLAGS === undefined ? "ignore" : "inherit", "pipe"];
const chromium = spawn("chromium-headless", [...flags, `http://127.0.0.1:${server.address().port}/${key}`], { stdio });
chromium.stderr.on("data", (it) => (noise += it));
chromium.on("error", (it) => fail(String(it)));
chromium.on("exit", (code) => fail(`Chromium ended with ${code}`));

const run = (id, script, all) => {
	jobs.set(id, { id, script, all });
	if (broken === undefined) page?.write(`data: ${id}\n\n`);
	else say(id, { failed: broken });
	goes();
};
if (only !== undefined) {
	run(0, resolve(only), given);
	await ended;
} else {
	for await (const line of createInterface({ input: process.stdin })) {
		const { id, script, arguments: all } = JSON.parse(line);
		run(id, script, all);
	}
}

clearTimeout(patience);
if (chromium.exitCode === null && chromium.signalCode === null && chromium.kill()) await once(chromium, "exit");
server.closeAllConnections();
server.close();
rmSync(profile, { recursive: true, force: true });
