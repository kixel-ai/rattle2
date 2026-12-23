// What `test.ts` and `measure.ts` use of Node.

declare module "node:fs" {
	export function readFileSync(path: string | URL): Uint8Array<ArrayBuffer>;
	export function readFileSync(path: string, encoding: "utf8"): string;
}
declare module "node:zlib" {
	export function gzipSync(data: Uint8Array, options: { level: number }): Uint8Array;
}
declare const process: { argv: string[] };
declare const Buffer: {
	from(data: Uint8Array): { toString(encoding: "hex"): string };
	from(text: string, encoding: "hex"): Uint8Array;
};
