// The types of fixed-size arrays. `web.rs` compiles it beside a package of them.
import type { Api, NumericArray } from "./index.mjs";

function typed(api: Api) {
	const hash: Uint8Array = api.t.same_u8(new Uint8Array(3));
	const wide: BigUint64Array = api.t.same_u64(new BigUint64Array(3));
	const parts: Float32Array = api.t.same_nan_f32(new Float32Array(3));
	const { fields } = api.t.Block.split(api.t.block(api.t.Block.make({ small: 1, parts: new BigUint64Array(2), hash: new Uint8Array(32) })));
	const inner: BigUint64Array = fields.parts;
	const some = api.types.Option_Array_u8_4.make("Some", { _0: new Uint8Array(4) });
	const all: NumericArray[] = [hash, wide, parts, inner];
	// @ts-expect-error elements of another width
	api.t.same_u8(new BigUint64Array(3));
	// @ts-expect-error a list of numbers is no typed array
	api.t.same_u8([1, 2, 3]);
	// @ts-expect-error an array is no handle
	hash[Symbol.dispose]();
	// @ts-expect-error only its crate makes one
	api.t.Footer.make({});
	return [some, all];
}
