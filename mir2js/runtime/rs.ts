// What the output of mir2js calls. Nothing here is proven: it is tested against Rattle's interpreter.
//
// `rs/wide.ts` and `rs/float.ts` are ported from rust2's runtime for TypeScript, `nightly/ts/runtime/rs/int.ts` and
// `float.ts` of https://github.com/kixel-ai/rust2 at 4c9ccf9ea9084dae84224e42905ab7071a5cb441 (MIT or Apache-2.0).
// Each operation is a function of its own, so a bundler drops those that nothing calls.

export * from "./rs/float.ts";
export * from "./rs/memory.ts";
export * from "./rs/small.ts";
export * from "./rs/values.ts";
export * from "./rs/wide.ts";
