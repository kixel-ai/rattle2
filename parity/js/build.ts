import { patches } from "./track-hooks.ts";
import { resolve } from "node:path";

// The pinned moq/js corpus test contains the complete message codec table,
// followed by Bun test registration and fixture I/O. Keep only the table and
// replay helpers when bundling the caller-facing comparison.
const result = await Bun.build({
	entrypoints: ["parity/js/compare.ts"],
	target: "browser",
	format: "esm",
	outfile: resolve(".tmp/js/compare.mjs"),
	plugins: [{
		name: "moq corpus helpers",
		setup(build) {
			build.onLoad({ filter: /\/net\/moq\/js\/net\/src\/(track|group)\.ts$/ }, async ({ path }) => {
				const patch = Object.entries(patches).find(([suffix]) => path.endsWith(suffix))?.[1];
				const source = await Bun.file(path).text();
				if (!patch || source.split(patch[0]).length !== 2) throw new Error("unexpected track source " + path);
				return { contents: source.replace(...patch), loader: "ts" };
			});
			build.onLoad({ filter: /\/net\/src\/lite\/corpus\.test\.ts$/ }, async ({ path }) => {
				const source = await Bun.file(path).text();
				const between = (from: string, to: string) => {
					const begin = source.indexOf(from), end = source.indexOf(to);
					if (begin < 0 || end <= begin) throw new Error("unexpected moq/js corpus layout");
					return source.slice(begin, end);
				};
				const contents = between("import { select }", "let installed:") +
					between("type Comparison =", "function hex(") +
					between("async function announce(", "function parsePath(") +
					"export { lite, ietf, liteVersions, ietfVersions, Reader, Writer, UnsafeInteger, announce };";
				return { contents, loader: "ts" };
			});
		},
	}],
});
if (!result.success) throw new AggregateError(result.logs, "bundling web comparison");
await Bun.write(resolve(".tmp/js/compare.mjs"), result.outputs[0]);
