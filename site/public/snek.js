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
