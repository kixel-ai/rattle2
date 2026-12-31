import { expect, test } from "bun:test";
import config from "../wrangler.jsonc";
import worker, { type Bucket } from "./worker";

const HASH = "0123456789abcdef".repeat(4);
const IMMUTABLE = "public, max-age=31536000, immutable";
const METADATA = "no-cache";

// A bucket that has all names, or only these, and says which were read.
function bucket(name: string, reads: string[], only?: string[]): Bucket {
	const has = (key: string) => only === undefined || only.includes(key);
	const text = (key: string) => `${name} ${key}`;
	return {
		async get(key) {
			reads.push(`get ${name} ${key}`);
			return has(key) ? { body: new Response(text(key)).body as ReadableStream, size: text(key).length } : null;
		},
		async head(key) {
			reads.push(`head ${name} ${key}`);
			return has(key) ? { size: text(key).length } : null;
		},
	};
}

async function ask(path: string, method = "GET", only?: string[]) {
	const reads: string[] = [];
	const env = {
		ASSETS: {
			async fetch(request: Request) {
				reads.push(`assets ${new URL(request.url).pathname}`);
				return new Response("website");
			},
		},
		APT: bucket("apt", reads, only),
		RPM: bucket("rpm", reads, only),
		MIR: bucket("mir", reads, only),
	};
	const response = await worker.fetch(new Request(`https://snek.kixel.me${path}`, { method }), env);
	return { response, reads, cache: response.headers.get("Cache-Control"), type: response.headers.get("Content-Type") };
}

const served: [store: string, key: string, cache: string, type: string][] = [
	["apt", "dists/stable/InRelease", METADATA, "text/plain; charset=utf-8"],
	["apt", "dists/stable/Release", METADATA, "text/plain; charset=utf-8"],
	["apt", "dists/stable/Release.gpg", METADATA, "application/pgp-signature"],
	["apt", `dists/stable/main/binary-amd64/by-hash/SHA256/${HASH}`, IMMUTABLE, "application/octet-stream"],
	["apt", `dists/stable/main/binary-arm64/by-hash/SHA512/${HASH}${HASH}`, IMMUTABLE, "application/octet-stream"],
	["apt", "dists/stable/main/binary-arm64/Packages", METADATA, "text/plain; charset=utf-8"],
	["apt", "dists/stable/main/binary-amd64/Packages.gz", METADATA, "application/gzip"],
	["apt", "pool/main/s/snek/snek_1.2.3_amd64.deb", IMMUTABLE, "application/vnd.debian.binary-package"],
	["apt", "snek-keyring.gpg", IMMUTABLE, "application/pgp-keys"],
	["rpm", "repodata/repomd.xml", METADATA, "application/xml"],
	["rpm", "repodata/repomd.xml.asc", METADATA, "application/pgp-signature"],
	["rpm", `repodata/${HASH}-primary.xml.gz`, IMMUTABLE, "application/gzip"],
	["rpm", "packages/snek-1:1.2.3-1.x86_64.rpm", IMMUTABLE, "application/x-rpm"],
	["rpm", "packages/snek-1.2.3-1.x86_64.rpm", IMMUTABLE, "application/x-rpm"],
	["rpm", "snek.repo", "public, max-age=3600", "text/plain; charset=utf-8"],
	["rpm", "snek-keyring.gpg", IMMUTABLE, "application/pgp-keys"],
	["mir", `${HASH}.rpkg.zst`, IMMUTABLE, "application/zstd"],
	["mir", `${HASH}.lines.zst`, IMMUTABLE, "application/zstd"],
	["mir", `stdlib-${HASH}.tar.zst`, IMMUTABLE, "application/zstd"],
	["mir", `tools-x86_64-linux-${HASH}.tar.zst`, IMMUTABLE, "application/zstd"],
];
test.each(served)("/%s/%s", async (store, key, cache, type) => {
	const text = `${store} ${key}`;
	for (const method of ["GET", "HEAD"]) {
		const it = await ask(`/${store}/${key}`, method);
		expect(it.response.status).toBe(200);
		expect(it.cache).toBe(cache);
		expect(it.type).toBe(type);
		expect(it.response.headers.get("Content-Length")).toBe(String(text.length));
		expect(await it.response.text()).toBe(method === "GET" ? text : "");
		// HEAD never opens the body.
		expect(it.reads).toEqual([`${method.toLowerCase()} ${text}`]);
	}
	// What isn't there is asked for again next time.
	for (const method of ["GET", "HEAD"]) {
		const it = await ask(`/${store}/${key}`, method, []);
		expect(it.response.status).toBe(404);
		expect(it.cache).toBe("no-store");
	}
});

test("wrangler.jsonc has what the Worker uses", () => {
	const stores = [...new Set(served.map(([store]) => store))];
	expect(config.assets.binding).toBe("ASSETS");
	expect(config.assets.run_worker_first).toEqual(stores.map((it) => `/${it}/*`));
	expect(config.r2_buckets).toEqual(stores.map((it) => ({ binding: it.toUpperCase(), bucket_name: `snek-${it}` })));
	// Either would take a token that can do more.
	expect(config.workers_dev).toBe(false);
	expect(config).not.toHaveProperty("route");
	expect(config).not.toHaveProperty("routes");
});

test("a query isn't part of the key", async () => {
	const it = await ask(`/mir/${HASH}.rpkg.zst?snek_probe=1-2-3`, "HEAD");
	expect(it.response.status).toBe(200);
	expect(it.reads).toEqual([`head mir ${HASH}.rpkg.zst`]);
	const missing = await ask(`/mir/${HASH}.rpkg.zst?snek_probe=1-2-3`, "HEAD", []);
	expect(missing.response.status).toBe(404);
	expect(missing.cache).toBe("no-store");
});

test("a name can be encoded", async () => {
	const it = await ask("/apt/pool/main/s/snek/snek_1.2.3%2b1%7Erc_amd64.deb");
	expect(it.reads).toEqual(["get apt pool/main/s/snek/snek_1.2.3+1~rc_amd64.deb"]);
});

test.each([
	"/apt/..%2fsecret",
	"/apt/dists/..%2f..%2fInRelease",
	"/apt/dists/%2e%2e%2fInRelease",
	"/apt/pool%2f.%2fx.deb",
	"/apt/pool//x.deb",
	"/apt//dists/stable/InRelease",
	"/apt/dists/",
	"/rpm/packages/a%00.rpm",
	"/rpm/packages/a%0a.rpm",
	"/rpm/packages/a%5c..%5cb.rpm",
	"/rpm/packages/a%252f.rpm",
	"/rpm/packages/a%.rpm",
	"/rpm/packages/a%ff.rpm",
	"/mir/%2e%2e%2f%2e%2e",
	`/mir/${HASH}.rpkg.zst%3fx`,
])("%s is a bad request", async (path) => {
	for (const method of ["GET", "HEAD"]) {
		const it = await ask(path, method);
		expect(it.response.status).toBe(400);
		expect(it.cache).toBe("no-store");
		expect(it.reads).toEqual([]);
	}
});

test.each(["/apt/", "/apt/other", "/apt/pool/x.txt", "/rpm/x.rpm", "/rpm/snek.repo/x", "/mir/latest.tar.zst", `/mir/a/${HASH}.rpkg.zst`])(
	"%s is no name of ours",
	async (path) => {
		const it = await ask(path);
		expect(it.response.status).toBe(404);
		expect(it.cache).toBe("no-store");
		expect(it.reads).toEqual([]);
	},
);

test.each(["POST", "PUT", "DELETE", "PATCH", "OPTIONS"])("%s is refused", async (method) => {
	for (const path of ["/apt/snek-keyring.gpg", `/mir/${HASH}.rpkg.zst`, "/"]) {
		const it = await ask(path, method);
		expect(it.response.status).toBe(405);
		expect(it.response.headers.get("Allow")).toBe("GET, HEAD");
		expect(it.reads).toEqual([]);
	}
});

test.each(["/", "/install.sh", "/fonts/Gabarito.woff2", "/apt", "/aptitude/x", "/constructor/x", "/apt/../install.sh"])(
	"%s is the website's",
	async (path) => {
		const it = await ask(path);
		expect(it.reads).toEqual([`assets ${new URL(path, "https://snek.kixel.me").pathname}`]);
		expect(await it.response.text()).toBe("website");
	},
);
