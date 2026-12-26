// What a script asks and `js/net` has no name for: that nothing comes any more, which `tryNextItem` leaves out, and that a group is
// too late by now, which only a read that waits finds.
export const patches: Record<string, [string, string]> = {
	"/net/src/track.ts": ['case "done":\n\t\t\t\treturn undefined;', 'case "done":\n\t\t\t\treturn recv as any;'],
	"/net/src/group.ts": ["\t#expire(): boolean {", "\tisLate(): boolean {\n\t\treturn this.#expire();\n\t}\n\n\t#expire(): boolean {"],
};
