// Values that borrow another, in each engine: `Page` lends to its `Reader`, and a `Vec<u8>` to its `Label`. No recorded call has these.
// It asks of JavaScript what ../swift/kept.swift asks of Swift, but for one difference that docs/snek-ffi.md has: a program that ends a
// lender by hand while something borrows it gets a `TypeError`, and the lender stays. In C and Go that works, and ends the borrow.
import { garbage, hex, ok, refuses } from "./misuse.mjs";

const bytesOf = (...bytes) => new Uint8Array(bytes);

// `kept` is the package's API, `raw` the native functions under it, `table` what its `index.json` says, and `collect()` collects garbage.
export async function borrowers({ kept, raw, table, collect }) {
	reads(kept);
	disposal(kept);
	outlives(kept, collect);
	labels(kept);
	arguments_(kept, raw);
	reentrant(kept);
	native(raw);
	leaves(kept, collect);
	await lost(raw, collect);
	garbage(raw, table, (n) => raw["Page::new"](new Uint8Array(n)));
}

function api(kept) {
	const { Page, Reader } = kept.kept;
	const { Option_u8: Option, Slice_u8: Slice, Vec_u8: Vec } = kept.types;
	return {
		...kept.kept,
		Vec,
		page: (...bytes) => Page.new(kept.borrowBytes(bytesOf(...bytes))),
		next: (reader) => {
			const { tag, fields } = Option.split(Reader.next(reader));
			return tag === "Some" ? fields._0 : undefined;
		},
		// It takes what it reads, unless that is refused.
		says: (lent, want) => ok(hex(Slice.bytes(lent)) === want, `not ${want}`),
		rest: (reader) => hex(Slice.bytes(Reader.rest(reader))),
		dispose: (it) => it[Symbol.dispose](),
	};
}

function reads(kept) {
	const { Page, Reader, sum, page, next, says, rest, dispose } = api(kept);
	const own = page(7, 8);
	const reader = Page.reader(own);
	refuses(() => Page.push(own, 9), TypeError, "borrowed");
	ok(next(reader) === 7, "the first");
	// What it lends is the page's, and lasts without the reader.
	const lent = Array.from({ length: 3 }, () => Reader.rest(reader));
	says(lent[0], "08");
	ok(next(reader) === 8 && next(reader) === undefined, "the last");
	dispose(reader);
	says(lent[1], "08");
	Page.push(own, 9);
	refuses(() => says(lent[2], "08"), TypeError, "expired borrow");

	// A call that takes it ends its borrow.
	const last = Page.reader(own);
	refuses(() => Page.push(own, 1), TypeError, "borrowed");
	ok(sum(last) === 24n, "the sum");
	refuses(() => next(last), TypeError, "moved handle");
	dispose(last);
	Page.push(own, 1);
	// Any number may read it, and each is a borrow.
	const [one, two] = [Page.reader(own), Page.reader(own)];
	ok(next(one) === 7 && next(one) === 8 && next(two) === 7, "each reads by itself");
	dispose(one);
	refuses(() => Page.push(own, 1), TypeError, "borrowed");
	ok(rest(two) === "080901", "the other");
	dispose(two);
	Page.push(own, 1);
	dispose(own);
}

// The contract of `[Symbol.dispose]()`, which waits for no collection.
function disposal(kept) {
	const { Page, Reader, sum, page, next, says, rest, dispose } = api(kept);
	const own = page(1, 2, 3);
	const reader = Page.reader(own);
	for (let i = 0; i < 3; i++) refuses(() => dispose(own), TypeError, "borrowed");
	// A refused one leaves both as they were.
	ok(next(reader) === 1 && rest(reader) === "0203", "the reader after its page wasn't disposed");
	const other = Page.reader(own);
	ok(sum(other) === 6n, "the page after it wasn't disposed");
	const [lent, late] = [Reader.rest(reader), Reader.rest(reader)];
	dispose(reader);
	dispose(reader);
	for (const use of [() => next(reader), () => rest(reader), () => sum(reader)]) refuses(use, TypeError, "moved handle");
	says(lent, "0203");
	Page.push(own, 4);
	dispose(own);
	dispose(own);
	for (const use of [() => Page.reader(own), () => Page.push(own, 1)]) refuses(use, TypeError, "moved handle");
	refuses(() => says(late, "0203"), TypeError, "expired borrow");

	// A borrow of bytes is no reader: it keeps nobody from ending the page, and is over then.
	const again = page(5);
	const over = (() => {
		const reader = Page.reader(again);
		const lent = Reader.rest(reader);
		dispose(reader);
		return lent;
	})();
	dispose(again);
	refuses(() => says(over, "05"), TypeError, "expired borrow");
	dispose(over);
	dispose(over);
}

// Nothing has the page any more, nor then the reader, but what borrows of them.
function outlives(kept, collect) {
	const { Page, Reader, Vec, sum, page, next, says } = api(kept);
	const reader = (() => Page.reader(page(1, 2, 3)))();
	const lent = (() => {
		const reader = Page.reader(page(4, 5, 6));
		ok(next(reader) === 4, "the first");
		return Reader.rest(reader);
	})();
	const over = (() => Reader.over(Vec.make([7, 8])))();
	for (let i = 0; i < 3; i++) {
		for (let n = 0; n < 1000; n++) Page.reader(page(9, 9, 9));
		collect();
	}
	ok(next(reader) === 1, "a reader outlived its page");
	says(lent, "0506");
	ok(next(over) === 7 && sum(over) === 8n, "a reader outlived its bytes");
}

function labels(kept) {
	const { Label, label, Reader, Vec, says, dispose } = api(kept);
	const bytes = Vec.make([4, 5, 6]);
	const first = label(bytes);
	// What lends stays as it is, and with its caller.
	refuses(() => Vec.split(bytes), TypeError, "borrowed");
	refuses(() => dispose(bytes), TypeError, "borrowed");
	// Its fields come out, and it borrows nothing more by itself.
	const { tag, fields } = Label.split(first);
	ok(tag === "Written" && fields.number === 4, "its fields");
	refuses(() => Label.split(first), TypeError, "moved handle");
	dispose(first);
	says(fields.text, "0506");
	const { text } = Label.split(label(bytes)).fields;
	ok(Vec.split(bytes).join() === "4,5,6", "the bytes after their label");
	refuses(() => says(text, "0506"), TypeError, "expired borrow");

	const none = Vec.make([]);
	const blank = label(none);
	const split = Label.split(blank);
	ok(split.tag === "Blank" && Object.keys(split.fields).length === 0, "a blank one");
	dispose(none);

	// Only what a call gives has a borrow, so nobody makes or copies one.
	ok(Label.make === undefined && Reader.make === undefined, "a borrower that others make");
	const written = label(Vec.make([1, 2]));
	const known = Array.from({ length: 20 }, (_, i) => i).filter((of) => {
		try {
			kept.make(of, "Written", null, 1);
		} catch (error) {
			return error instanceof TypeError && error.message.includes("only a function makes");
		}
		return false;
	});
	ok(known.length === 1, "`make` of a borrower");
	refuses(() => kept.duplicate(written), TypeError, "not Copy");
	refuses(() => kept.copyOut(written), TypeError, "no list");
	dispose(written);
}

// What a value keeps is never memory of JavaScript's, and a refused call leaves all of its arguments.
function arguments_(kept, raw) {
	const { Page, Reader, Vec, label, sum, page, next, dispose } = api(kept);
	const own = bytesOf(1, 2, 3);
	for (const it of [own, own.buffer, kept.borrowBytes(own), kept.copy(own), null, undefined, "abc"]) {
		refuses(() => Reader.over(it), TypeError, "");
		refuses(() => label(it), TypeError, "");
		refuses(() => raw["Reader::over"](it), TypeError, "");
		refuses(() => raw.label(it), TypeError, "");
	}
	kept.end();
	const lender = page(1, 2);
	const reader = Page.reader(lender);
	const bytes = Vec.make([5]);
	refuses(() => Reader.next(lender), TypeError, "wrong handle type");
	refuses(() => Page.reader(reader), TypeError, "wrong handle type");
	refuses(() => sum(bytes), TypeError, "wrong handle type");
	refuses(() => Page.push(lender, 256), RangeError, "out of range");
	ok(next(reader) === 1 && sum(reader) === 2n, "a reader after what was refused");
	Page.push(lender, 3);
	dispose(lender);
	dispose(bytes);
}

// Code of the program's that runs within a call sees each handle as it is, and what it throws leaves them so.
function reentrant(kept) {
	const { Page, Vec, page, next, rest, dispose } = api(kept);
	const own = page(1, 2, 3);
	const reader = Page.reader(own);
	const thrown = new Error("of the program's");
	const items = function* (run) {
		yield 1;
		run();
		yield 2;
	};
	try {
		Vec.make(items(() => {
			ok(next(reader) === 1, "a call within another");
			refuses(() => dispose(own), TypeError, "borrowed");
			throw thrown;
		}));
		ok(false, "nothing was thrown");
	} catch (error) {
		if (error !== thrown) throw error;
	}
	ok(rest(reader) === "0203", "the reader after an exception");
	const made = Vec.make(items(() => {
		dispose(reader);
		dispose(own);
	}));
	refuses(() => next(reader), TypeError, "moved handle");
	refuses(() => Page.push(own, 1), TypeError, "moved handle");
	ok(Vec.split(made).join() === "1,2", "what the outer call made");
	// `using` ends what borrows first, and also where something throws.
	const pair = [];
	try {
		pair.push(page(1));
		pair.push(Page.reader(pair[0]));
		throw thrown;
	} catch (error) {
		if (error !== thrown) throw error;
	} finally {
		while (pair.length) dispose(pair.pop());
	}
}

// Without the API above, whose tokens keep each lender for as long as something borrows it.
function native(raw) {
	const free = raw["::free"];
	const page = raw["Page::new"](bytesOf(1, 2));
	const reader = raw["Page::reader"](page);
	refuses(() => free(page), TypeError, "borrowed");
	refuses(() => raw["Page::push"](page, 3), TypeError, "borrowed");
	// It runs no code of what isn't a number.
	refuses(() => raw["Page::push"](page, { valueOf: () => free(reader) }), TypeError, "");
	const proxy = new Proxy({}, { get: () => free(reader), getPrototypeOf: () => free(reader) });
	refuses(() => raw["Reader::next"](proxy), TypeError, "");
	ok(raw["Reader::next"](reader) === 1, "the first");
	const lent = raw["Reader::rest"](reader);
	free(reader);
	free(reader);
	for (const name of ["Reader::next", "Reader::rest", "sum"]) refuses(() => raw[name](reader), TypeError, "moved handle");
	ok(hex(raw["::read_Bytes"](lent)) === "02", "what it lent");
	ok(raw["Page::push"](page, 3) === null, "a page that nothing borrows");
	refuses(() => raw["::read_Bytes"](lent), TypeError, "expired borrow");
	free(page);
	free(page);
	refuses(() => raw["Page::reader"](page), TypeError, "moved handle");

	const label = raw.label(raw["::make_Bytes"](bytesOf(3, 4)));
	const [tag, text, number] = raw["::split_Label"](label);
	ok(tag === 1 && number === 3 && hex(raw["::read_Bytes"](text)) === "04", "the fields of a label");
	refuses(() => raw["::split_Label"](label), TypeError, "moved handle");
	free(label);
}

// What nobody disposes of goes with a collection, in any order.
function leaves(kept, collect) {
	const { Page, Reader, Label, label, Vec, page, next } = api(kept);
	for (let i = 0; i < 3; i++) {
		for (let n = 0; n < 500; n++) {
			const reader = Page.reader(page(1, 2, 3, 4));
			next(reader);
			Reader.rest(reader);
			const mine = label(Vec.make([1, 2, 3]));
			if (n % 2) Label.split(mine);
		}
		collect();
	}
}

// Here nothing keeps the lender. Once it is collected, its borrower is refused, and reads no memory that is gone.
async function lost(raw, collect) {
	const readers = Array.from({ length: 200 }, () => raw["Page::reader"](raw["Page::new"](new Uint8Array(4096).fill(3))));
	const tick = () => typeof setTimeout === "function" ? new Promise((resolve) => setTimeout(resolve, 1)) : Promise.resolve();
	const gone = new Set();
	// An engine may find some of them on its stack.
	for (let i = 0; i < 100 && gone.size < 100; i++) {
		collect();
		await tick();
		for (const it of readers) {
			try {
				const lent = raw["Reader::rest"](it);
				if (gone.has(it)) throw new Error("a page came back");
				ok(raw["::read_Bytes"](lent).every((it) => it === 3), "a reader read what is gone");
			} catch (error) {
				if (!(error instanceof TypeError && error.message.includes("expired borrow"))) throw error;
				gone.add(it);
			}
		}
	}
	ok(gone.size >= 100, `only ${gone.size} pages were collected`);
	for (const it of gone) refuses(() => raw["Reader::next"](it), TypeError, "expired borrow");
	// Each can still be ended, which frees what its page left. The last ones are for the collector.
	for (const it of readers.splice(0, 150)) {
		raw["::free"](it);
		raw["::free"](it);
		refuses(() => raw["Reader::next"](it), TypeError, "moved handle");
	}
}
