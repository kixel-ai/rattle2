import { InvalidPrefix, Prefixes } from "../../.tmp/net/moq/js/net/src/prefix.ts";
import { canonical } from "./cores.ts";

// A reader at p needs an update when the two grants cover different
// subtrees beneath p. js/net exposes the set operations individually.
function moved({ args }) {
	const [before, after, held] = args.slice(-3);
	const root = args.length === 4 ? args[0] : "";
	try {
		const old = Prefixes.parse(before).rooted(root);
		const next = Prefixes.parse(after).rooted(root);
		return { Ok: held.filter((path) => {
			const a = old.rebase(path), b = next.rebase(path);
			return !a.covers(b) || !b.covers(a);
		}) };
	} catch (error) {
		if (!(error instanceof InvalidPrefix)) throw error;
		return { Err: "Path" };
	}
}

export function route(web, text, measure) {
	const wasm = ({ call, args }) => web.invoke("moq_route", call, args);
	const inputs = [];
	let refused = 0;
	for (const line of text.trimEnd().split("\n")) {
		const row = JSON.parse(line);
		if (row.call !== "moved_paths" && row.call !== "moved_grant") continue;
		const want = canonical(row.result);
		if (canonical(wasm(row)) !== want || canonical(moved(row)) !== want) throw new Error(line);
		if (row.result.Err) refused++;
		else inputs.push(row);
	}
	if (!refused || new Set(inputs.map((it) => it.call)).size !== 2) throw new Error("missing moved cases");
	measure("route", inputs, wasm, moved);
	return "route changes " + inputs.length + " accepted, " + refused + " refused";
}
