// What the declarations say of values that borrow, for `tsc`. kept.mjs has what they do.
import { type Api, type NativeApi, type U53, type U64, load } from "kept";

export async function run(): Promise<U64> {
	const api: NativeApi = await load();
	const { Page, Reader, Label, label, sum } = api.kept;
	const { Option_u8: Option, Slice_u8: Slice, Vec_u8: Vec } = api.types;
	using page = Page.new(api.borrowBytes(new Uint8Array([1, 2])));
	using reader = Page.reader(page);
	const next = Option.split(Reader.next(reader));
	const first: U53 | undefined = next.tag === "Some" ? next.fields._0 : undefined;
	using bytes = Vec.make([first ?? 0, 5]);
	const split = Label.split(label(bytes));
	if (split.tag === "Written") {
		const text: Uint8Array = Slice.bytes(split.fields.text);
		const number: U53 = split.fields.number;
		return sum(Reader.over(Vec.make([number, ...text])));
	}
	return sum(Page.reader(page));
}

// Each of these has to fail to compile.
export function wrong(api: Api) {
	const { Page, Reader, Label, label } = api.kept;
	const bytes = api.copy(new Uint8Array(1));
	// @ts-expect-error a value keeps no memory of JavaScript's
	Reader.over(bytes);
	// @ts-expect-error nor does this
	label(bytes);
	// @ts-expect-error only a function makes one
	Label.make("Blank", {});
	const page = Page.new(bytes);
	// @ts-expect-error of another type
	Reader.next(page);
}
