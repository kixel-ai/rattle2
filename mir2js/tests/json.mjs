// What `cases.rt` of moq_json does with a line of `cases.txt`, by calls of its exports.
//
// `frames_cases` looks into values by moq_json_doc's own functions, and never calls those that a caller has for it: `next_element`,
// `next_member` and `Encoder::value`. These do. They also make each block again of its value with `header`, for which the block is
// right, as the interpreter gave the value in it. `call` takes and gives JSON as a line of `calls.txt` has it.

import { digitsOf } from "./values.mjs";

const DEPTH = 5;
const TAGS = ["Null", "False", "True", "Unsigned", "Negative", "Float", "String", "Array", "Object"];
const REFUSALS = { Malformed: 11, DuplicateKey: 12, TooDeep: 13 };

/** The kind of a value, and what it has. */
const kindOf = (value) => (typeof value === "string" ? [value] : Object.entries(value)[0]);

class Hash {
	value = 1n;

	number(it) {
		const own = BigInt(it);
		this.value = BigInt.asUintN(64, this.value * 0x100_0000_01b3n + (own ^ (own >> 32n)));
	}

	bytes(it) {
		this.number(it.length);
		for (const byte of it) this.number(byte);
	}

	text(it) {
		this.bytes(new TextEncoder().encode(it));
	}

	result({ Err: error }) {
		if (error === undefined) this.number(10);
		else if (error === "TooLarge") this.number(14);
		else if (error === "MissingSnapshot") this.number(15);
		else this.number(REFUSALS[error.Refused]);
	}
}

const little = (it) => {
	const bytes = new Uint8Array(8);
	new DataView(bytes.buffer).setBigUint64(0, BigInt(it), true);
	return digitsOf(bytes);
};

/** What is in an array or an object, each as its key and its value. */
function* inside(call, kind, rest) {
	for (;;) {
		const found = call(kind === "Array" ? "next_element" : "next_member", rest);
		if (found === null) return;
		yield kind === "Array" ? ["", found[0]] : [found[0], found[1]];
		rest = found.at(-1);
	}
}

/** The block of a value, as digits. */
function blockOf(call, key, value) {
	let [kind, it] = kindOf(value);
	if (kind === "Boolean") kind = it ? "True" : "False";
	let payload = "";
	if (["Unsigned", "Negative", "Float"].includes(kind)) payload = little(it);
	else if (kind === "String") payload = digitsOf(new TextEncoder().encode(it));
	else if (kind === "Array" || kind === "Object") for (const [key, value] of inside(call, kind, it)) payload += blockOf(call, key, value);
	const own = new TextEncoder().encode(key);
	return little(call("header", String(own.length), String(TAGS.indexOf(kind)), String(payload.length / 2))) + digitsOf(own) + payload;
}

function look(call, hash, value, depth = DEPTH) {
	if (value === null) return hash.number(20);
	const [kind, it] = kindOf(value);
	if (kind === "Null") return hash.number(21);
	if (kind === "Boolean") return hash.number(it ? 22 : 23);
	hash.number(TAGS.indexOf(kind) + 21);
	if (kind === "String") return hash.text(it);
	if (kind !== "Array" && kind !== "Object") return hash.number(it);
	if (depth === 0) return;
	for (const [key, value] of inside(call, kind, it)) {
		if (kind === "Object") hash.text(key);
		look(call, hash, value, depth - 1);
	}
}

function frames(call, script) {
	if (script.length < 2) return 0n;
	const hash = new Hash();
	const [encoder, decoder] = [{ object: "encoder" }, { object: "decoder" }];
	call.object(encoder, "Encoder::new", String(16 * script[0]), script[1] % 2 === 1);
	call.object(decoder, "Decoder::new", String(32 * script[1]));
	let staged = null;
	for (let at = 2; at + 3 <= script.length; ) {
		const what = script[at];
		const bytes = script.subarray(at + 3, at + 3 + script[at + 1] + 256 * script[at + 2]);
		at += 3 + bytes.length;
		const block = digitsOf(bytes);
		switch (what) {
			case 0: {
				const updated = call("Encoder::update", encoder, block);
				staged = updated.Ok ?? null;
				if (updated.Err !== undefined) hash.result(updated);
				else hash.number({ Snapshot: 2, Delta: 3 }[staged] ?? 1);
				break;
			}
			case 1:
				staged = call("Encoder::restate", encoder) ? "Snapshot" : null;
				hash.number(staged === null ? 5 : 4);
				break;
			case 2: {
				const offered = call("Encoder::offer", encoder, String(bytes.length));
				hash.number({ Send: 6, Instead: 7, TooLarge: 8, Nothing: 9 }[offered]);
				if (offered === "Instead") staged = "Snapshot";
				if (offered === "TooLarge") staged = null;
				break;
			}
			case 3: {
				const frame = call("Encoder::frame", encoder);
				look(call, hash, frame);
				if (staged !== null) hash.result(call(`Decoder::${staged.toLowerCase()}`, decoder, frame === null ? "" : blockOf(call, "", frame)));
				hash.number(call("Encoder::commit", encoder) ? 16 : 17);
				break;
			}
			case 4:
				call("Encoder::reset", encoder);
				break;
			case 8:
				call("Decoder::reset", decoder);
				break;
			case 5:
			case 6:
				hash.result(call(what === 5 ? "Decoder::snapshot" : "Decoder::delta", decoder, block));
				break;
			case 7:
				look(call, hash, call("Decoder::value", decoder));
				look(call, hash, call("Encoder::value", encoder));
				break;
			default: {
				const found = call("read", block);
				if (found.Err !== undefined) {
					hash.number(REFUSALS[found.Err]);
					break;
				}
				look(call, hash, found.Ok);
				const again = blockOf(call, "", found.Ok);
				if (again !== block) throw new Error(`the block ${again} of the value in ${block}`);
			}
		}
	}
	return hash.value;
}

/** By the name of the function that it stands for. */
export const scripts = { frames_cases: frames };
