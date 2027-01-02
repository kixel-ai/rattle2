// Bundled from the moq.auth pin by just ffi-js for Node, Bun and Chromium.
import { paired } from "./paired.ts";
import { wire } from "./wire.ts";
import * as Path from "../../.tmp/auth/moq/js/auth/src/path.ts";
import { Claims, ClaimsFieldsSchema, Scope, ScopeSchema, ScopeWireSchema } from "../../.tmp/auth/moq/js/auth/src/claims.ts";
import { decodeGrants, paths, readPrefixes, TokenIdSchema, UnixSecondsSchema, writtenAccess } from "../../.tmp/auth/moq/js/auth/src/wire.ts";
import { GrantSchema, LinkSchema, RefusalDetailSchema, RefusalSchema } from "../../.tmp/auth/moq/js/auth/src/contract.ts";
import { Prefix, Prefixes } from "../../.tmp/auth/moq/js/net/src/prefix.ts";
import { Timestamp } from "../../.tmp/auth/moq/js/net/src/time.ts";
import { decodeDataSegment } from "../../.tmp/auth/moq/js/hang/src/cmaf/decode.ts";
import { bytesOf, hexOf } from "../../mir2llvm/tests/replay.mjs";
import { Web, describe } from "../../mir2llvm/tests/shared.mjs";
import { canonical, checksForWeb } from "./cores.ts";
import { jsonCases } from "./json.ts";
import { msfCases } from "./msf.ts";
import { route } from "./route.ts";

type Json = any;
const NANOS = 1_000_000_000n;
const SAFE = BigInt(Number.MAX_SAFE_INTEGER);
const REFUSED = Symbol("refused");

/** What earlier calls gave, by number: the call itself, as moq has other types for these. */
const given = new Map<number, Json>();

/** A call's argument, with 64-bit numbers as `bigint`. */
function plain(it: Json): Json {
	if (it === null || typeof it !== "object") return it ?? undefined;
	if (Array.isArray(it)) return it.map(plain);
	if ("int" in it) return BigInt(it.int);
	if ("hex" in it) return bytesOf(it.hex);
	if ("enum" in it) return it.enum[1];
	if ("pair" in it) return it.pair.map(plain);
	if ("on" in it) return given.get(it.on);
	return Object.fromEntries(Object.entries(it.record[1]).map(([name, it]) => [name, plain(it)]));
}

const passes = (schema: Json, it: unknown) => {
	const read = schema.safeParse(it);
	return read.success ? read.data : REFUSED;
};
let refusal = "";
const does = (run: () => unknown) => {
	try {
		return run() ?? null;
	} catch (error) {
		refusal = String(error);
		return REFUSED;
	}
};
/** Whether it passes, for a check that gives nothing. */
const checks = (it: unknown) => (it === REFUSED ? REFUSED : null);
const texts = (it: Json) => ({ publish: it.publish.toJSON(), subscribe: it.subscribe.toJSON() });
const link = (it: Json) => (it.link === undefined ? null : it.link === "peer" ? "Peer" : "Upstream");

// Exercise what a JS auth server passes and receives on the wire. A cap or
// hidden-path exclusion cannot be dropped when converting to the flat Grant.
function grants(api, web, fixtures, measure) {
	const inputs = [];
	let unsupported = 0, invalid = 0;
	const seconds = (n) => {
		if (n === undefined) return null;
		const option = api.split(api.moq_auth.from_seconds(BigInt(n)));
		if (option.tag !== "Some" || option.fields[0] !== BigInt(n) * NANOS) throw new Error("grant seconds " + n);
		return String(option.fields[0]);
	};
	const prefixes = (items) => paths(items).map((pattern) => {
		const result = web.invoke("moq_auth", "read_pattern", [pattern]);
		if (result.Ok !== readPrefixes([pattern])[0]) throw new Error("grant prefix " + pattern);
		return result.Ok;
	});
	function validate(grant) {
		const { publish, subscribe, root, mounts, expires, revalidate, tier, label, metadata, dial, accept } = grant;
		return web.invoke("moq_auth", "Grant::validate", [{
			publish: prefixes(publish), subscribe: prefixes(subscribe), root: root ?? null,
			dial: dial ?? [], accept: accept ?? [], mounts: Object.entries(mounts ?? {}),
			expires: seconds(expires), revalidate: seconds(revalidate), tier: tier ?? null,
			label: label ?? null, metadata: Object.entries(metadata ?? {}),
		}, "0"]);
	}
	for (const { name, grant, valid } of fixtures) {
		const parsed = GrantSchema.safeParse(grant);
		if (parsed.success !== valid) throw new Error("JS grant " + name);
		if (!valid) { invalid++; continue; }
		const { link: role, peer, publish, subscribe } = grant;
		const link = web.invoke("moq_auth", "read_link", [role ? role === "peer" ? "Peer" : "Upstream" : null, peer ?? null]);
		const expected = parsed.data.link === undefined ? null : parsed.data.link === "peer" ? "Peer" : "Upstream";
		if (link.Ok !== expected) throw new Error("grant link " + name);
		if ([publish, subscribe].some((it) => it && !Array.isArray(it))) {
			unsupported++;
			continue;
		}
		if (validate(grant).Ok !== null) throw new Error("Wasm grant " + name);
		inputs.push(grant);
	}
	if (!invalid || !unsupported) throw new Error("missing grant cases");
	measure("grant", inputs, validate, (grant) => GrantSchema.parse(grant));
	return "grant corpus " + inputs.length + " converted, " + invalid + " refused by schema, " + unsupported + " require richer access fields";
}

function frames({ data, shown, track }: Json): unknown {
	const { timescale, is_video, defaults } = track;
	const scale = Number(timescale.units);
	const init = {
		timescale: scale,
		trackId: 1,
		kind: is_video ? "video" : "audio",
		defaultSampleDuration: Number(defaults.duration),
		defaultSampleSize: Number(defaults.size),
		defaultSampleFlags: Number(defaults.flags),
	};
	return does(() => {
		// A frame without a time leaves the samples where the fragment has them.
		const at = shown ? new Timestamp(Number(shown.value), Number(shown.scale.units)) : Timestamp.unscaled(0);
		return decodeDataSegment(data, init, at);
	});
}

/** Which of moq's functions has an answer to each call. What isn't here, moq's TypeScript doesn't have. */
const functions: Record<string, (args: Json) => unknown> = {
	"auth.check_prefix": (it) => checks(does(() => Prefix.parse(it.prefix))),
	"auth.check_root": (it) => does(() => Path.validate(it.root)),
	"auth.check_signable": (it) => does(() => Path.signable(it.root)),
	"auth.check_tier": (it) => checks(passes(GrantSchema, { publish: [""], tier: it.tier })),
	"auth.check_token_id": (it) => checks(passes(TokenIdSchema, it.id)),
	"auth.check_detail": (it) => checks(passes(RefusalDetailSchema, it.detail)),
	"auth.check_rate": (it) => checks(passes(GrantSchema, { publish: { path: [""], rate: Number(it.bits_per_second) } })),
	"auth.refused_root": (it) => passes(RefusalSchema, { reason: "refused", root: it.root }).root ?? null,
	"auth.read_pattern": (it) => does(() => readPrefixes([it.pattern])[0]),
	"auth.write_pattern": (it) => does(() => writtenAccess([it.prefix])[0]),
	"auth.parse_link": (it) => (passes(LinkSchema, it.link) === REFUSED ? REFUSED : link(it)),
	"auth.read_link": (it) => {
		const read = passes(GrantSchema, { publish: [""], link: it.link?.toLowerCase(), peer: it.peer });
		return read === REFUSED ? REFUSED : link(read);
	},
	"auth.from_seconds": (it) => {
		const read = passes(UnixSecondsSchema, Number(it.seconds));
		return read === REFUSED ? null : { int: (BigInt(read) * NANOS).toString() };
	},
	"auth.expiry_seconds": (it) => ({ int: (BigInt(it.expires) / NANOS).toString() }),
	"auth.not_before_seconds": (it) => ({ int: ((BigInt(it.not_before) + NANOS - 1n) / NANOS).toString() }),
	"auth.cadence_seconds": (it) => ({ int: ((BigInt(it.cadence) + 500_000_000n) / NANOS).toString() }),
	"auth.Claims.validate": (it) => checks(passes(ClaimsFieldsSchema, it.self)),
	"auth.Claims.authorize": (it) => does(() => texts(Claims.authorize(it.self, it.path))),
	"auth.Scope.validate": (it) => checks(passes(ScopeSchema, it.self)),
	"auth.Scope.allows": (it) => Scope.allows(it.self, it.claims),
	"auth.Scope.authorize": (it) => does(() => {
		if (!Scope.allows(it.self, it.claims)) throw new Error("scope exceeded");
		return texts(Claims.authorize(it.claims, it.path));
	}),
	"auth.Fields.read": (it) =>
		does(() => {
			const wire = passes(ScopeWireSchema, it.self);
			const issues: unknown[] = [];
			const read = wire === REFUSED ? wire : decodeGrants(wire, { issues });
			if (read === REFUSED || issues.length > 0) throw new Error("refused");
			return texts({ publish: Prefixes.parse(read.publish ?? []), subscribe: Prefixes.parse(read.subscribe ?? []) });
		}),
	"auth.Grant.validate": (it) => {
		const { mounts, metadata, expires, revalidate, ...rest } = it.self;
		const seconds = (it: bigint | undefined, offset = 0n) => it === undefined ? undefined : Number((it + offset) / NANOS);
		const whole = { ...rest, mounts: Object.fromEntries(mounts), metadata: Object.fromEntries(metadata) };
		return checks(passes(GrantSchema, { ...whole, expires: seconds(expires), revalidate: seconds(revalidate, NANOS / 2n) }));
	},
	"mux.Timestamp.ticks": (it) => does(() => new Timestamp(Number(it.self.value), Number(it.self.scale.units)).as(Number(it.to.units))),
	"mux.fragment_frames": frames,
};

/** Ours has nothing for a time that has no place in the other scale, where theirs throws. */
const nothing = new Set(["mux.Timestamp.ticks"]);
const isRefused = (it: Json) => it !== null && typeof it === "object" && "error" in it;
const code = (it: Json) => (isRefused(it) ? (it.error.code ?? it.error) : undefined);
const same = (one: unknown, two: unknown) => JSON.stringify(one) === JSON.stringify(two);

/** Whether moq's answer is ours, for those with other types. */
const equal: Record<string, (args: Json, ours: Json, theirs: Json) => boolean> = {
	// Theirs may be between two ticks, and is a double.
	"mux.Timestamp.ticks": (_, ours, theirs) => ours !== null && Math.abs(theirs - Number(ours.int)) <= 0.5 + theirs * Number.EPSILON,
	"mux.fragment_frames": ({ data, shown, track }, ours, theirs) => {
		const scale = Number(track.timescale.units);
		// They round the start to a microsecond, and we to the track's timescale.
		const slack = shown ? 1 + 500_000 / scale : 0;
		return (
			ours.length === theirs.length &&
			ours.every((it: Json, at: number) => {
				const { data: payload, timestamp, duration, keyframe } = theirs[at];
				const micros = (it: Json) => (Number(it.int) * 1_000_000) / scale;
				return (
					hexOf(data.subarray(it.payload.start.int, it.payload.end.int)) === hexOf(payload) &&
					Math.abs(timestamp - (shown ? micros(it.at) : Math.round(micros(it.at)))) <= slack + timestamp * Number.EPSILON &&
					duration === (it.duration === null ? 0 : Math.round(micros(it.duration))) &&
					keyframe === it.is_keyframe
				);
			})
		);
	},
};

/** Whether a rule explains a difference, from the arguments and both answers, or from why moq threw. */
type Rule = [why: string, explains: (args: Json, ours: Json, theirs: Json, thrown: string) => boolean];
const refuses = (text: string) => (_: Json, ours: Json, theirs: Json, thrown: string) => !isRefused(ours) && theirs === REFUSED && thrown.includes(text);
const takes = (error: string) => (_: Json, ours: Json, theirs: Json) => code(ours) === error && theirs !== REFUSED;
/** Ours takes prefixes alone, and `Fields.read` and `read_pattern` give those of a document's patterns. */
const PATTERN = "reads the pattern `foo/**` as `foo`, as a parsed key has it";
const isPattern = (it: string) => it === "**" || (it.endsWith("/**") && !it.slice(0, -3).includes("*"));
const patterns = (prefixes: (args: Json) => string[]) => (args: Json, ours: Json, theirs: Json) =>
	(ours === false ? theirs === true : code(ours) === "InvalidPrefix" && theirs !== REFUSED) && prefixes(args).some(isPattern);
const roles = ({ self }: Json) => [...self.publish, ...self.subscribe];
const isLong = ({ self }: Json, ours: Json, theirs: Json) => ours === null && theirs === REFUSED && Object.values(self).some((it) => Array.isArray(it) && it.length > 1024);
/** Ours counts those of a token or a scope in `Fields.read`. */
const LONG = "refuses a list of over 1,024 prefixes here, and not as it reads one";
/** How moq's TypeScript differs, by function. */
const rules: Record<string, Rule[]> = {
	"auth.Grant.validate": [
		["doesn't look at the clock, so it takes a grant that has expired", takes("GrantExpired")],
		[PATTERN, patterns(roles)],
		["counts a list as it is written, and ours without what it says twice", isLong],
	],
	"auth.Claims.validate": [[LONG, isLong]],
	"auth.Scope.validate": [
		[PATTERN, patterns(roles)],
		[LONG, isLong],
	],
	"auth.Scope.allows": [[PATTERN, patterns(roles)]],
	"auth.write_pattern": [[PATTERN, patterns((it) => [it.prefix])]],
	"mux.Timestamp.ticks": [
		[
			"refuses a time or a timescale past 2^53",
			(it, ours, theirs) =>
				theirs === REFUSED && [it.self.value, it.self.scale.units, it.to.units, BigInt(ours.int)].some((it) => it > SAFE),
		],
	],
	"mux.fragment_frames": [
		["refuses a time past 2^53", refuses("exceeds 2^53")],
		["refuses a time past 2^53", (it, ours, theirs) => !isRefused(ours) && theirs === REFUSED && it.shown?.value > SAFE],
		["refuses samples that don't follow each other from the start of the `mdat`", refuses("doesn't start at the next sample")],
		["refuses up to 7 bytes behind the last box", refuses("Truncated box header")],
		["refuses a `trun` that has the first sample's flags only ahead of its table", refuses("samples but its table holds")],
		["gives an empty list for a fragment without samples", (_, ours, theirs) => code(ours) === "NoSamples" && theirs.length === 0],
		["says 0 where a sample ahead of another has no duration", takes("NoDuration")],
		["takes a fragment without a `tfdt` as one at 0", takes("NoTfdt")],
		["takes a fragment without a `tfhd`", (it, ours, theirs) => takes("Malformed")(it, ours, theirs) && !new TextDecoder().decode(it.data).includes("tfhd")],
		["gives a negative time", (_, ours, theirs) => code(ours) === "TimeOverflow" && theirs.some((it: Json) => it.timestamp < 0)],
	],
};

// The recorder spells u64 as decimal strings. The FFI uses { int }.
const recorded = (it: Json): Json => {
	if (it === undefined) return null;
	if (typeof it === "bigint") return String(it);
	if (Array.isArray(it)) return it.map(recorded);
	if (it && typeof it === "object") return Object.fromEntries(Object.entries(it).map(([k, v]) => [k, recorded(v)]));
	return it;
};
function auth(web: Web, name: string, args: Json, expected: Json) {
	const call = name.slice(5).replace(".", "::");
	const order: Json = { "Scope::allows": ["self", "claims"], "Scope::authorize": ["self", "claims", "path"], "Grant::validate": ["self", "wall"],
		"Claims::authorize": ["self", "path"], read_link: ["link", "peer"] };
	const result = web.invoke("moq_auth", call, (order[call] ?? Object.keys(args)).map((key: string) => recorded(args[key])));
	const want = ["from_seconds", "expiry_seconds", "not_before_seconds", "cadence_seconds"].includes(call) ? expected?.int ?? null : expected;
	const got = result && typeof result === "object" ? ("Ok" in result ? result.Ok : { error: result.Err }) : result;
	if (canonical(want) !== canonical(got)) throw new Error(name + " " + canonical(recorded(args)) + " got " + canonical(got) + " expected " + canonical(want));
}

// Rebuild the opaque clocks and tracks through the same constructors as the
// Rust vectors. Later calls refer to them by number, including repeated Copy uses.
const muxOrder: Record<string, string[]> = {
	"Timescale::new": ["units"],
	"Defaults::new": ["size", "duration", "flags"],
	"Timestamp::new": ["value", "scale"],
	"Track::new": ["timescale", "is_video", "defaults"],
	"Timestamp::ticks": ["self", "to"],
	fragment_frames: ["data", "shown", "track"],
};

function mux(web: Web, it: Json) {
	const name = it.call.slice(4).replace(".", "::");
	const keys = muxOrder[name];
	if (!keys) return;
	const args = keys.map((key) => {
		const arg = it.args[key];
		if (arg?.on !== undefined) return { object: String(arg.on) };
		if (name === "Defaults::new") return Number(arg.int);
		return arg?.hex ?? arg?.int ?? arg;
	});
	const expected = it.gives ? { object: String(it.gives) } :
		JSON.parse(JSON.stringify(it.answer, (_, v) => v?.int ?? v));
	const result = web.invoke("moq_mux_core", name, args, expected);
	const got = name === "fragment_frames" ? ("Ok" in result ? result.Ok : { error: result.Err }) : result;
	if (canonical(got) !== canonical(expected)) throw new Error(JSON.stringify({ it, got }));
}

export async function main([folder]: string[], host: Json) {
	const { instantiate } = await host.load(folder + "/core/index.mjs");
	const wasm = await host.bytes(folder + "/core/index.wasm");
	const api = await instantiate(wasm);
	const web = new Web(api, await describe(wasm));
	const vectors = await host.text(folder + "/vectors.jsonl");
	// Time only operations checked on the same inputs, separately from
	// interpreter script totals. Keep the two runtimes' native representations.
	const { measure, run: timings } = paired();
	const roots = [], fragments = [], ticks = [], scopes = [];
	const more = checksForWeb(api, web, measure);
	const report: string[] = [];
	const [counts, taken, explained] = [new Map<string, number>(), new Map<string, number>(), new Map<string, number>()];
	const count = (all: Map<string, number>, it: string) => all.set(it, (all.get(it) ?? 0) + 1);
	const unexplained = new Map<string, string[]>();
	let corpus = 0;
	for (const line of vectors.trimEnd().split("\n")) {
		const it = JSON.parse(line);
		if (it.op) {
			if (it.op === "read") await more.read(it);
			else if (it.op === "write") await more.write(it);
			else if (it.op !== "cache" && it.op !== "step") throw new Error(it.op);
			continue;
		}
		const args = Object.fromEntries(Object.entries(it.args).map(([name, it]) => [name, plain(it)]));
		if (it.gives) given.set(it.gives, args);
		if (it.call.startsWith("mux.")) mux(web, it);
		const run = functions[it.call];
		if (!run) continue;
		corpus++;
		if (it.call.startsWith("auth.")) auth(web, it.call, args, it.answer);
		refusal = "";
		const theirs = run(args);
		const refused = isRefused(it.answer) || (it.answer === null && nothing.has(it.call));
		count(counts, it.call);
		const agrees = refused || theirs === REFUSED ? refused && theirs === REFUSED : (equal[it.call] ?? ((_, one, two) => same(one, two)))(args, it.answer, theirs);
		if (agrees) {
			if (!refused) {
				count(taken, it.call);
				if (it.call === "auth.check_root") roots.push(args.root);
				if (it.call === "auth.Scope.authorize") scopes.push(args);
				if (it.call === "mux.Timestamp.ticks") ticks.push({ args, it });
				if (it.call === "mux.fragment_frames") fragments.push({ args, it });
			}
			continue;
		}
		const rule = (rules[it.call] ?? []).find(([, explains]) => explains(args, it.answer, theirs, refusal));
		if (rule) count(explained, `${it.call}: ${rule[0]}`);
		else unexplained.set(it.call, [...(unexplained.get(it.call) ?? []), `${line}\n  moq/js: ${theirs === REFUSED ? refusal : JSON.stringify(theirs)}`]);
	}

	for (const [call, all] of [...counts].sort()) {
		const differ = [...explained].filter(([it]) => it.startsWith(`${call}: `));
		const [same, not] = [taken.get(call) ?? 0, differ.reduce((sum, [, it]) => sum + it, 0)];
		report.push(`${call}: ${all} calls, ${same} answers and ${all - same - not} refusals agree`);
		for (const [it, many] of differ) report.push(`  ${many} ${it.slice(call.length + 2)}`);
	}
	for (const [call, all] of unexplained) {
		report.push(`\n${call}: ${all.length} without a rule, such as`);
		for (const it of all.sort((one, two) => one.length - two.length).slice(0, 6)) report.push(it.slice(0, 1500));
	}
	report.push(`moq/js differential corpus: ${corpus} recorded and generated inputs`);
	if (unexplained.size || counts.size !== Object.keys(functions).length) throw new Error(report.join("\n"));
	report.push(grants(api, web, JSON.parse(await host.text(folder + "/grants.json")), measure));
	report.push(jsonCases(api, await host.text(folder + "/json-scripts.jsonl"), measure));
	report.push(msfCases(web, await host.text(folder + "/msf-cases.txt"), await host.text(folder + "/msf-catalogs.jsonl"), measure));
	report.push(route(web, await host.text(folder + "/route.txt"), measure));
	report.push(await more.finish(folder, host));
	report.push(await wire(api, await host.text(folder + "/wire.jsonl"), measure));
	const utf8 = new TextEncoder();
	measure("root", roots, (root) => {
		const result = api.moq_auth.check_root(api.copy(utf8.encode(root)));
		api.end();
		return result;
	}, (root) => Path.validate(root) ?? null);
	measure("authorize", scopes, ({ self, claims, path }) => web.invoke("moq_auth", "Scope::authorize", [self, claims, path]),
		functions["auth.Scope.authorize"]);
	measure("ticks", ticks, ({ it }) => {
		const take = (key) => api.duplicate(web.objects.get(String(it.args[key].on)));
		return api.split(api.moq_mux_core.Timestamp.ticks(take("self"), take("to"))).fields[0];
	}, ({ args }) => functions["mux.Timestamp.ticks"](args));
	measure("fragment", fragments, ({ args, it }) => {
		const shown = web.take(web.functions.get("moq_mux_core.fragment_frames").parameters[1].of,
			it.args.shown ? { object: String(it.args.shown.on) } : null)[0];
		const track = api.duplicate(web.objects.get(String(it.args.track.on)));
		try {
			const result = api.moq_mux_core.fragment_frames(api.copy(args.data), shown, track);
			result?.[Symbol.dispose]?.();
			return null;
		} finally {
			api.end();
			track?.[Symbol.dispose]?.();
		}
	}, ({ args }) => frames(args));
	const times = await timings();
	for (const handle of new Set(web.objects.values())) handle?.[Symbol.dispose]?.();
	return { report: report.join("\n"), times };
}
