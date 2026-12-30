const copy = document.querySelector("[data-prompt]");
copy.addEventListener("click", async () => {
	const label = copy.textContent;
	copy.disabled = true;
	try {
		await navigator.clipboard.writeText(copy.dataset.prompt);
		copy.textContent = "Copied";
	} catch {
		// Some browsers inside of apps refuse, so show it to copy by hand.
		copy.textContent = "Couldn’t copy";
		const text = document.querySelector(".prompt") ?? document.createElement("textarea");
		text.className = "prompt";
		text.readOnly = true;
		text.ariaLabel = "Agent prompt";
		text.value = copy.dataset.prompt;
		copy.parentElement.after(text);
		text.select();
	}
	setTimeout(() => {
		copy.textContent = label;
		copy.disabled = false;
	}, 1600);
});

// The page has its code as plain text. One set of rules is enough for the languages in it.
const syntax = new RegExp(
	[
		/(?<comment>\/\/.*|# .*)/,
		/(?<attribute>#\[.*?\])/,
		/(?<string>b?"[^"\n]*")/,
		/(?<number>\b\d\w*)/,
		/(?<contract>\b(?:requires|ensures)\b)/,
		/(?<keyword>\b(?:as|auto|const|defer|let|mut|pub|fn|try|val|while)\b)/,
		/(?<call>\w+(?=\())/,
		/(?<type>\b(?:[a-z]+_)?[A-Z]\w*|\b(?:u8|u64|usize)\b)/,
	].map((it) => it.source).join("|"),
	"g",
);
if (CSS.highlights) {
	for (const { firstChild: text } of document.querySelectorAll("pre code")) {
		for (const { index, 0: token, groups } of text.data.matchAll(syntax)) {
			const kind = Object.keys(groups).find((it) => groups[it]);
			if (!CSS.highlights.has(kind)) CSS.highlights.set(kind, new Highlight());
			CSS.highlights.get(kind).add(
				new StaticRange({ startContainer: text, startOffset: index, endContainer: text, endOffset: index + token.length }),
			);
		}
	}
}
