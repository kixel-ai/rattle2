// Compiled with NodeNext and executed in each engine against the joined package.
import type { Api, U53, U64 } from "./index.mjs";

export function exercise(api: Api, names: string[]) {
	const { String: text, Vec_String: Vec, Vec_u8, Tuple_String_String: Tuple,
		Option_u64: Option, Result_unit_moq_auth_decide_Refused: Result } = api.types;
	for (const invalid of [() => api.reserve(0.5), () => api.region(-1, 1), () => api.region(0, 0.5)]) {
		try {
			invalid();
		} catch (error) {
			if (error instanceof RangeError) continue;
			throw error;
		}
		throw new Error("accepted invalid region");
	}
	const reserved = api.reserve(3);
	const length: U53 = reserved.length;
	const at: U53 = reserved.at;
	if (length !== 3 || !Number.isSafeInteger(at)) throw new Error("invalid reserved range");
	const encoder = new TextEncoder();
	reserved.bytes.set(encoder.encode("b/c"));
	const copied = api.copy(encoder.encode("a"));
	const joined = api.types.Result_String_kixel_net_path_Error.split(api.moq_wire.join_paths(copied, reserved));
	api.end();
	if (joined.tag !== "Ok" || text.split(joined.fields._0) !== "a/b/c") throw new Error("lent paths");
	if (reserved.bytes[0] !== 98) throw new Error("reserved bytes");
	const strings = Vec.split(Vec.make([text.make("démo")]));
	const first: string = text.split(strings[0]);
	if (first !== "démo") throw new Error("Vec<String>");
	const bytes: U53[] = Vec_u8.split(Vec_u8.make(new Uint8Array([1, 255])));
	if (bytes[1] !== 255) throw new Error("Vec<u8>");
	const pair = Tuple.split(Tuple.make({ _0: text.make("a"), _1: text.make("b") }));
	if (text.split(pair.fields._0) !== "a" || text.split(pair.fields._1) !== "b") throw new Error("tuple fields");
	const some = Option.split(Option.make("Some", { _0: 1n }));
	if (some.tag !== "Some") throw new Error("Option");
	const value: U64 = some.fields._0;
	if (value !== 1n) throw new Error("Option payload");
	if (Result.split(Result.make("Ok", { _0: null })).tag !== "Ok") throw new Error("Result");
	const rate = Result.split(api.moq_auth.check_rate(1n));
	if (rate.tag !== "Ok") throw new Error("check_rate");
	const { Defaults } = api.moq_mux_core;
	if (Defaults.split(Defaults.new(1, 2, 3)).fields.size !== 1) throw new Error("Defaults.new");

	const low = api.make(names.indexOf("Option<u64>"), "Some", 2n);
	if (api.split(low).fields[0] !== 2n) throw new Error("low-level scalar field");
	const raw = api.copyIn(names.indexOf("Vec<String>"), [text.make("ok")]);
	if (api.copyOut(raw).length !== 1) throw new Error("low-level list");

	const claims = api.moq_auth.Claims.make({ root: text.make("demo"), publish: Vec.make([]), subscribe: Vec.make([]) });
	claims[Symbol.dispose]();
	try {
		api.moq_auth.Claims.validate(claims);
	} catch (error) {
		if (error instanceof TypeError && error.message.includes("moved handle")) return;
		throw error;
	}
	throw new Error("accepted disposed Claims");
}

// These calls must fail type checking even when their values would be empty.
function invalid(api: Api) {
	// @ts-expect-error String requires text
	api.types.String.make([65]);
	// @ts-expect-error Vec<String> requires String handles
	api.types.Vec_String.make([42]);
	// @ts-expect-error Vec<u8> cannot substitute for Vec<String>
	api.types.Vec_String.split(api.types.Vec_u8.make([]));
	// @ts-expect-error the Option payload is a bigint
	api.types.Option_u64.make("Some", { _0: 1 });
	// @ts-expect-error Defaults is opaque
	api.moq_mux_core.Defaults.make({});
	// @ts-expect-error a low-level scalar field may have no disposal method
	api.split(api.make(0, "")).fields[0][Symbol.dispose]();
}
