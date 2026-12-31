// Serves the APT repository, the RPM repository and the MIR store of https://snek.kixel.me from R2, and the website for all else.
//
// Each store serves only the names that its rules have. Anything else is a 404, also if the bucket has it.

// What this uses of the Workers runtime.
export interface Bucket {
	get(key: string): Promise<{ body: ReadableStream; size: number } | null>;
	head(key: string): Promise<{ size: number } | null>;
}

export interface Env {
	ASSETS: { fetch(request: Request): Promise<Response> };
	APT: Bucket;
	RPM: Bucket;
	MIR: Bucket;
}

interface Rule {
	name: RegExp;
	cache: string;
	type: string;
}

// For names whose bytes never change. The publishing scripts refuse to replace one.
const IMMUTABLE = "public, max-age=31536000, immutable";
// Root metadata is replaced on every publication and must be revalidated before use.
const METADATA = "no-cache";

const STORES: Record<string, { bucket: "APT" | "RPM" | "MIR"; rules: Rule[] }> = {
	apt: {
		bucket: "APT",
		rules: [
			{ name: /^dists\/.+\/by-hash\/(?:SHA256\/[0-9a-f]{64}|SHA512\/[0-9a-f]{128})$/, cache: IMMUTABLE, type: "application/octet-stream" },
			{ name: /^dists\/.+\.gz$/, cache: METADATA, type: "application/gzip" },
			{ name: /^dists\/.+\.gpg$/, cache: METADATA, type: "application/pgp-signature" },
			{ name: /^dists\/.+$/, cache: METADATA, type: "text/plain; charset=utf-8" },
			{ name: /^pool\/.+\.deb$/, cache: IMMUTABLE, type: "application/vnd.debian.binary-package" },
			{ name: /^snek-keyring\.gpg$/, cache: IMMUTABLE, type: "application/pgp-keys" },
		],
	},
	rpm: {
		bucket: "RPM",
		rules: [
			{ name: /^repodata\/[0-9a-f]{64}-.+\.xml\.gz$/, cache: IMMUTABLE, type: "application/gzip" },
			{ name: /^repodata\/.+\.asc$/, cache: METADATA, type: "application/pgp-signature" },
			{ name: /^repodata\/.+$/, cache: METADATA, type: "application/xml" },
			{ name: /^packages\/.+\.rpm$/, cache: IMMUTABLE, type: "application/x-rpm" },
			{ name: /^snek\.repo$/, cache: "public, max-age=3600", type: "text/plain; charset=utf-8" },
			{ name: /^snek-keyring\.gpg$/, cache: IMMUTABLE, type: "application/pgp-keys" },
		],
	},
	mir: {
		bucket: "MIR",
		// Each has a SHA-256 in its name: HASH.rpkg.zst, HASH.lines.zst and stdlib-HASH.tar.zst.
		rules: [{ name: /^(?:[a-z0-9_-]+-)?[0-9a-f]{64}\.(?:tar|rpkg|lines)\.zst$/, cache: IMMUTABLE, type: "application/zstd" }],
	},
};

function refuse(status: number, text: string, headers: Record<string, string> = {}): Response {
	return new Response(`${text}\n`, {
		status,
		headers: { "Content-Type": "text/plain; charset=utf-8", "Cache-Control": "no-store", ...headers },
	});
}

// The key that a path names, or undefined if it isn't one that we could have written. `URL` has already resolved plain dots, so what is
// left of them was encoded.
function decode(path: string): string | undefined {
	let key: string;
	try {
		key = decodeURIComponent(path);
	} catch {
		return undefined;
	}
	const valid = key.split("/").every((it) => /^[A-Za-z0-9._+~:-]+$/.test(it) && it !== "." && it !== "..");
	return valid ? key : undefined;
}

export default {
	async fetch(request: Request, env: Env): Promise<Response> {
		if (request.method !== "GET" && request.method !== "HEAD") {
			return refuse(405, "Method Not Allowed", { Allow: "GET, HEAD" });
		}
		// The key comes from the path alone, as `snek` adds a query to get past caches.
		const [, folder, path] = /^\/([^/]*)\/(.*)$/.exec(new URL(request.url).pathname) ?? [];
		if (folder === undefined || path === undefined || !Object.hasOwn(STORES, folder)) return env.ASSETS.fetch(request);
		const store = STORES[folder];

		if (path === "") return refuse(404, "Not Found");
		const key = decode(path);
		if (key === undefined) return refuse(400, "Bad Request");
		const rule = store.rules.find((it) => it.name.test(key));
		if (rule === undefined) return refuse(404, "Not Found");

		const bucket = env[store.bucket];
		const headers = (size: number) => ({
			"Content-Type": rule.type,
			"Content-Length": String(size),
			"Cache-Control": rule.cache,
		});
		if (request.method === "HEAD") {
			const object = await bucket.head(key);
			return object ? new Response(null, { headers: headers(object.size) }) : refuse(404, "Not Found");
		}
		const object = await bucket.get(key);
		return object ? new Response(object.body, { headers: headers(object.size) }) : refuse(404, "Not Found");
	},
};
