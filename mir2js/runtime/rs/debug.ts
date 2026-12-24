/** Whether to look at what Rattle proved, which costs time. `snek js --debug` writes `true` here. */
export const DEBUG: boolean = false;

/** What a panic in Rattle is here. Nothing says what state it leaves, so don't call the module again. */
export class Panic extends Error {
	override name = "Panic";
}

/** Fails since the output, the runtime, or whoever calls them is wrong. */
export function fail(what: string): never {
	throw new Panic(`mir2js: ${what}`);
}
