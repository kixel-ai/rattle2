"""Writes the generated catalog and root README index, and checks all pages. `just docs` runs it, and `just ci` with `--check`.

It reads only files that Git tracks, and runs neither Rattle nor `snek`, so every host says the same: `git add` a new page first. A page is `docs/NAME.md` or
`rattle/**/README.md`. Its rows of the table are its own, between two marks, below the table's header:

    <!-- proven: CRATE CRATE -->
    | Claim | How we know |
    |---|---|
    | What holds | **Proven** by Rattle, about its MIR |
    <!-- /proven -->

The first mark names the crates that the rows are about, beside that of the page's own folder. A row is about those of them that it
names, as in `CRATE`, and about the folder's if it names none. A verdict starts with one of VERDICTS. **This can't tell whether the prose of a claim is
true.** It refuses:

- a translated crate, or one with axioms, that no `**Proven**` row is about
- a `**Proven**` row about a crate that takes axioms and doesn't link them, or one that links those of another crate
- a `**Proven**` row about no crate, such as in a page about a translator, which is only tested
- a `**Proven**` row about a crate that the root `snek.toml` has as `skipped`, or a `model-only` one if the row doesn't say `model-only`
- a `**Proven**` row about a crate with a `stand-ins.axioms` that it doesn't link, one of those files that isn't about the crate's `[rs.stand-ins]`, and a crate with those and no file
- a `**Validated**` row of any table that names a crate or links a `.mir` which mir2llvm-tv/coverage.toml doesn't have
- a count of COUNTS that isn't that of the files it is about
- a link in any page of ours, or from the website in site/, to a file or a heading that isn't there
- a root README.md that this would write differently

`--status FILE` also reads what `snek status --json` wrote there, on a host that proves. It then refuses a `**Proven**` row about a crate that isn't `proven`
or `conditional` now, and one that doesn't link exactly the axioms that a `conditional` crate rests on.
"""

import argparse
import hashlib
import json
import re
import shlex
import subprocess
import sys
import tomllib
from os.path import dirname, join, normpath, relpath
from pathlib import Path

VERDICTS = ("**Proven", "**Tested", "**Validated", "Checked", "Trusted")
HEADER = ["| Claim | How we know |", "|---|---|"]
# What others wrote and `just third-party-prove` proves isn't in a crate of ours. This file pins it.
OTHERS = {"rattle/corpus": "third_party.tsv"}
# Written by others: `quest`, and what we took with its licence.
FOREIGN = re.compile(r"\.claude/|\.agents/skills/quest-|.*/third_party/")
# Where the website, which isn't beside these files, links to one.
SITE_LINK = re.compile(
    r"https://(?:github\.com/kixel-ai/snek/(?:blob|tree)/main|raw\.githubusercontent\.com/kixel-ai/snek/main)/([^\s\"#)]+)(?:#([\w-]+))?"
)
COVERAGE = "mir2llvm-tv/coverage.toml"
# What a crate's Rust takes of the modules in place of its `[rs.stand-ins]`. Rattle proves the MIR with the real crates, so no proof rests on these.
STAND_INS = "stand-ins.axioms"
NUMBERS = """zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen
twenty""".split()
# The counts that a page has to state, each as a pattern with a group per number, and the method of Repo that counts them.
SITE_COUNTS = r"\bin (\S+) crates on native targets and (\S+) of those crates on wasm32\b"
COUNTS = (
    ("site/public/llms.txt", SITE_COUNTS, "site_crates"),
    ("site/public/index.html", SITE_COUNTS, "site_crates"),
    (
        "docs/mir2llvm.md",
        r"\*\*(\S+) crates and (\S+) \[MIR files\]\([^)]*\) pass on every native target, and (\S+) of those crates and the files on wasm32\.\*\*"
        r".* The other (\S+) crates are C, CPython, JNI and Node-API bindings\b",
        "covered",
    ),
    ("docs/mir2llvm.md", r"\*\*`just ci-release` validates (\S+) crates and (\S+) files for wasm32\*\*", "covered_wasm32"),
    ("docs/mir2llvm.md", r"\bin exactly one place\. Of (\S+) crates:$", "placed"),
    ("docs/mir2llvm.md", r"^\| Covered \| (\S+) \|", "covered_crates"),
    ("docs/mir2llvm.md", r"^\| `excluded` \| (\S+) \|", "excluded_crates"),
    ("docs/mir2llvm.md", r"^\| `shadow-exempt` \| (\S+) \|", "shadow_crates"),
    ("docs/development.md", r"\bfor (\S+) crates and (\S+) MIR fixtures on native targets and for (\S+) of those crates\b", "validated"),
    ("docs/mir2llvm.md", r"^\| `linux-x64` including C and JNI bindings\b[^|]* \| [\d,]+ \| ([\d,]+) \| ([\d,]+) \|$", "native_exceptions"),
    ("docs/mir2llvm.md", r"^\| `wasm32` including web wrappers \| [\d,]+ \| ([\d,]+) \| ([\d,]+) \|$", "wasm32_exceptions"),
)
LINK = re.compile(r"(?<!!)\]\(([^()\s]+(?:\([^()\s]*\))?[^()\s]*)\)")


def prose(text):
    """The lines of a page with their numbers, without its blocks of code."""
    fence = None
    for number, line in enumerate(text.splitlines(), 1):
        mark = re.match(r"\s*(`{3,}|~{3,})", line)
        if mark and (fence is None or line.strip().startswith(fence) and not line.strip().strip(fence[0])):
            fence = mark[1] if fence is None else None
        elif fence is None:
            yield number, line


def slugs(text):
    """The anchors that GitHub gives the headings of a page."""
    found = set()
    for _, line in prose(text):
        if heading := re.match(r"#{1,6} +(.*?)\s*$", line):
            title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading[1]).lower()
            slug = plain = re.sub(r"[^\w\- ]", "", title).replace(" ", "-")
            count = 0
            while slug in found:
                count += 1
                slug = f"{plain}-{count}"
            found.add(slug)
    return found


def links(line):
    """The targets in a line, but for those in code."""
    return LINK.findall(re.sub(r"(`+)(?:(?!\1).)+\1", "``", line))


def target(page, link):
    """The path in the repository and the anchor that a page's link leads to, or None if it leads out of it."""
    if re.match(r"[a-z][a-z+.-]*:", link):
        return None
    path, _, anchor = link.partition("#")
    if not path:
        return page, anchor
    return normpath(path[1:] if path.startswith("/") else join(dirname(page), path)), anchor


def cells_of(line):
    return re.split(r"(?<!\\)\|", line)


def asserted(verdict, mark):
    """The part of a verdict before what it says is only tested, where `mark` starts the claim."""
    if not (tested := re.search(r"\*\*tested\b", verdict, flags=re.IGNORECASE)):
        return verdict
    prefix = verdict[:tested.start()]
    start = prefix.find(mark)
    after = prefix[start:]
    # A comma-delimited introduction belongs to the assertion.  It must not
    # become the first clause boundary, or a crate named after it is treated as
    # tested along with the caveat.  Keep this narrow so ordinary first-clause
    # cuts still protect rows such as `**Proven** by Rattle, ...`.
    if introduction := re.match(rf"{re.escape(mark)}\*{{0,2}}\s*,\s*(?:by|on)\b[^,]*,", after, flags=re.IGNORECASE):
        mark_end = len(mark) + (2 if after[len(mark) :].startswith("**") else 0)
        after = after[:mark_end] + after[introduction.end() :]
    if sentences := list(re.finditer(r"[.!?](?=\**\s)", after)):
        removed = introduction.end() - mark_end if introduction else 0
        return prefix[:start + sentences[-1].start() + removed + 1]
    if clause := re.search(r",|;|\b(?:and|but|while)\b", after, flags=re.IGNORECASE):
        # `after` can have had an introduction removed.  Convert its boundary
        # back to an offset in the original verdict before slicing `prefix`.
        if introduction:
            removed = introduction.end() - mark_end
            return prefix[:start + clause.start() + removed]
        return prefix[:start + clause.start()]
    return prefix


def number(word):
    """What a number in prose is, as in `16`, `1,600` or `Sixteen`, or None."""
    if re.fullmatch(r"\d+|\d{1,3}(,\d{3})+", word):
        return int(word.replace(",", ""))
    return NUMBERS.index(word.lower()) if word.lower() in NUMBERS else None


class Repo:
    def __init__(self, root):
        self.root = Path(root)
        names = ["git", "-C", str(root), "ls-files", "-z"]
        listed = subprocess.run(names, check=True, capture_output=True, text=True).stdout.split("\0")
        self.files = {it for it in listed if it and (self.root / it).is_file()}
        self.folders = {str(up) for it in self.files for up in Path(it).parents}
        self.sources = [it for it in self.files if it.endswith(".rt")]
        self.axiom_files_in = {}
        for file in self.files:
            if file.endswith(".axioms"):
                self.axiom_files_in.setdefault(dirname(file), set()).add(file)
        self.errors = []
        # Each crate by its basename. Dependency entries may instead use the
        # path below rattle/ (nested crates do), so resolution is explicit.
        self.crates = {}
        self.crate_paths = {}
        self.crate_names = {}
        self.duplicate_names = set()
        self.bad_dependencies = set()
        self.manifests = {}
        root_manifest = tomllib.loads(self.text("snek.toml")) if "snek.toml" in self.files else {}
        self.root_externals = set(root_manifest.get("external", {}))
        self.skipped = root_manifest.get("skipped", [])
        # The crates and files of MIR that mir2llvm-tv covers. The other two lists have the crates that it doesn't validate.
        self.coverage = tomllib.loads(self.text(COVERAGE)) if COVERAGE in self.files else {}
        self.excluded = self.coverage.pop("excluded", {})
        self.shadow = self.coverage.pop("shadow-exempt", [])
        # What each `**Proven**` row says: where, about which crates, and with which axioms.
        self.claims = []
        for file in sorted(self.files):
            if re.fullmatch(r"rattle/.+/snek\.toml", file):
                folder = dirname(file)
                path = str(Path(folder).relative_to("rattle"))
                name = Path(folder).name
                if name in self.crates:
                    self.errors.append(f"{folder}: crate key `{name}` is also {self.crates[name]}")
                    self.duplicate_names.add(name)
                else:
                    self.crates[name] = folder
                self.crate_paths[path] = name
                self.crate_names[path] = name
                self.manifests[path] = tomllib.loads(self.text(file))
        self.pages = sorted(it for it in self.files if re.fullmatch(r"docs/[^/]+\.md|rattle/.+/README\.md", it))
        self.pages = [it for it in self.pages if it != "docs/catalog.md"]
        self.pages = [it for it in self.pages if not FOREIGN.match(it)]

    def text(self, file):
        return (self.root / file).read_text()

    def own_axioms(self, folder):
        """The files in a folder with what its proof takes as given."""
        return {it for it in self.axiom_files_in.get(folder, ()) if not it.endswith("/" + STAND_INS)}

    def axiom_crates(self, file):
        """The crates of which a file has axioms."""
        return {name.partition("::")[0] for name in self.axiom_names(file)}

    def axiom_names(self, file):
        """The names in a list of axioms, each of the symbol or of the function that it goes on to say."""
        lines = [it.removeprefix("axiom ") for it in self.text(file).split("\n") if it.startswith("axiom ")]
        return [it.partition(", of the ")[0] for it in lines]

    def model_axioms(self, path):
        """The imports assumed by a sibling `<crate>_models` program, if any."""
        model_path = next((model_path for model_path, model_name in self.crate_paths.items()
                           if model_name.endswith("_models") and
                           self.manifests[model_path].get("deps", [])[:1] in ([path], [self.crate_names[path]])), None)
        if model_path is None:
            return set()
        model_folder = self.crates[self.crate_names[model_path]]
        return self.own_axioms(model_folder)

    def axioms(self, crate):
        """The direct and transitive axiom files used by a crate's proof."""
        path = self.resolve(crate)
        if path is None:
            return set()
        name = self.crate_names[path]
        folder = self.crates[name]
        found = self.own_axioms(folder)
        manifest = self.manifests[path]
        # FFI crates are proved by a sibling `<crate>_models` program. Its
        # imports.axioms are the proof assumptions for the library crate.
        found |= self.model_axioms(path)
        c = manifest.get("c", {})
        taking = [section for section, present in (
            ("[foreign]", "foreign" in manifest),
            ("[c.imports]", "imports" in c),
            ("[c.node]", "node" in c),
            ("host", "host" in c),
        ) if present]
        if taking and not found:
            self.errors.append(f"{folder}: {', '.join(taking)} in its snek.toml, but no `.axioms`")
        for dependency in manifest.get("deps", []) + manifest.get("program-deps", []):
            found |= self.axiom_files(dependency)
        return found

    def axiom_files(self, crate, seen=None):
        """A dependency's local and transitive axiom files, without repeating diagnostics."""
        seen = set() if seen is None else seen
        path = self.resolve(crate)
        if path is None or path in seen:
            return set()
        seen.add(path)
        name = self.crate_names[path]
        folder = self.crates[name]
        found = self.own_axioms(folder)
        manifest = self.manifests[path]
        # A library's proof can be exercised by a sibling `<crate>_models`
        # program.  Its imports are assumptions of the library too, including
        # when the library is reached through another crate's `deps`.
        found |= self.model_axioms(path)
        for dependency in manifest.get("deps", []):
            found |= self.axiom_files(dependency, seen)
        return found

    def resolve(self, dependency):
        """Resolve a local dependency by its rattle-relative path or unique name."""
        if dependency in self.crate_paths:
            return dependency
        if dependency in self.duplicate_names:
            if dependency not in self.bad_dependencies:
                self.errors.append(f"ambiguous dependency `{dependency}`")
                self.bad_dependencies.add(dependency)
            return None
        if dependency in self.crates:
            return next(path for path, name in self.crate_paths.items() if name == dependency)
        if dependency not in self.root_externals:
            if dependency not in self.bad_dependencies:
                self.errors.append(f"unknown dependency `{dependency}`")
                self.bad_dependencies.add(dependency)
        return None

    def dependencies(self, crate):
        path = self.resolve(crate)
        if path is None:
            return []
        return [resolved for dependency in self.manifests[path].get("deps", [])
                if (resolved := self.resolve(dependency)) is not None]

    def depends_on(self, crate, dependency, seen=None):
        """Whether a crate's local dependency graph reaches another crate."""
        seen = set() if seen is None else seen
        path = self.resolve(crate)
        wanted = self.resolve(dependency)
        if path is None or wanted is None or path in seen:
            return False
        seen.add(path)
        return any(child == wanted or self.depends_on(child, wanted, seen)
                   for child in self.dependencies(path))

    def declares_extern(self, crate, seen=None):
        seen = set() if seen is None else seen
        path = self.resolve(crate)
        if path is None or path in seen:
            return False
        seen.add(path)
        name = self.crate_names[path]
        folder = self.crates[name]
        nested = [self.crates[self.crate_names[nested]] for nested in self.crate_paths
                  if nested != path and nested.startswith(path + "/")]
        def own(file):
            return (file.startswith(folder + "/") and
                    not any(file.startswith(child + "/") for child in nested))
        def extern_block(text):
            text = re.sub(r"//[^\n]*|/\*.*?\*/", "", text, flags=re.DOTALL)
            return re.search(r"\b(?:unsafe\s+)?extern\s+\"[^\"]+\"\s*\{", text) is not None
        direct = any(extern_block(self.text(file))
                     for file in self.sources if own(file))
        return direct or any(self.declares_extern(dependency, seen) for dependency in self.dependencies(path))

    def rows(self, page):
        """The rows of a page, the crates that its mark names, and that of its folder, if any."""
        text, start, crates, rows = self.text(page), None, [], []
        own = {folder: name for name, folder in self.crates.items()}.get(dirname(page))
        for number, line in prose(text):
            where = f"{page}:{number}"
            if mark := re.fullmatch(r"<!-- proven(?:: ([\w -]+))? -->", line):
                if start is not None or crates or rows:
                    self.errors.append(f"{where}: a second table of what is proven")
                start = number
                crates = [own] if own else []
                for name in (mark[1] or "").split():
                    if name not in self.crates or name in crates:
                        self.errors.append(f"{where}: `{name}` is no crate, or is there twice")
                    else:
                        crates.append(name)
            elif line == "<!-- /proven -->":
                if start is None or number < start + 4:
                    self.errors.append(f"{where}: ends a table that has no rows")
                start = None
            elif re.match(r"<!--\s*/?proven", line):
                self.errors.append(f"{where}: neither `<!-- proven: CRATE CRATE -->` nor `<!-- /proven -->`")
            elif start is None:
                continue
            elif number <= start + 2:
                if line != HEADER[number - start - 1]:
                    self.errors.append(f"{where}: not the table's header, {HEADER[number - start - 1]}")
            else:
                cells = cells_of(line)
                if len(cells) != 4 or cells[0] or cells[3] or not cells[2].strip().startswith(VERDICTS):
                    self.errors.append(f"{where}: not `| claim | verdict |` with a verdict of {', '.join(VERDICTS)}")
                    continue
                rows.append((where, line, cells[2].strip().startswith("**Proven")))
        if start is not None:
            self.errors.append(f"{page}:{start}: a table without its end")
        return crates, rows, own

    def table(self):
        """The rows of all pages, once each is checked against what the crates have."""
        out, proven = [], set()
        axioms = {crate: self.axioms(crate) for crate in self.crates}
        stand_ins = self.stand_ins()
        for page in self.pages:
            crates, rows, own = self.rows(page)
            if page.startswith("rattle/") and not rows:
                self.errors.append(f"{page}: has no `<!-- proven -->` rows")
            pinned = OTHERS.get(dirname(page))
            for where, line, is_proven in rows:
                linked = {it[0] for link in links(line) if (it := target(page, link)) and it[0].endswith(".axioms")}
                cells = cells_of(line)
                claim = cells[1] + " " + asserted(cells[2], "**Proven")
                named = {
                    name for token in re.findall(r"`([^`]+)`", claim)
                    for path, name in self.crate_paths.items()
                    if token in (name, f"rattle/{path}")
                }
                omitted = named - set(crates)
                if is_proven and omitted:
                    self.errors.append(
                        f"{where}: `**Proven**` names {', '.join(f'`{it}`' for it in sorted(omitted))}, "
                        "which is omitted from its `<!-- proven: ... -->` table "
                        f"({', '.join(self.crates[it] for it in sorted(omitted))}) and has no `**Proven**` row"
                    )
                about = named or (set(crates) if crates else ({own} if own else set()))
                taken = set().union(*(axioms[it] for it in about))
                conditional = {crate for crate in about
                               if any(crate != program and self.depends_on(program, crate) and
                                      linked & axioms[program] for program in crates)}
                conditional_files = {axiom for program in crates
                                     if any(crate != program and self.depends_on(program, crate)
                                            for crate in about)
                                     for axiom in axioms[program]}
                effective = taken | (linked & conditional_files)
                given = set().union(*(stand_ins[it] for it in about))
                if linked - effective - given:
                    self.errors.append(f"{where}: links axioms that no crate of this row takes")
                if is_proven and effective - linked:
                    self.errors.append(f"{where}: only holds with {', '.join(sorted(effective - linked))}, and doesn't link that")
                if is_proven and given - linked:
                    self.errors.append(f"{where}: its Rust only holds with {', '.join(sorted(given - linked))}, and doesn't link that")
                if is_proven and not about and f"{dirname(page)}/{pinned}" not in self.files:
                    self.errors.append(f"{where}: is `**Proven**` of no crate, and what isn't one is only tested")
                if is_proven:
                    self.claims.append((where, about, linked - given))
                    for crate in about:
                        folder = self.crates[crate]
                        path = str(Path(folder).relative_to("rattle"))
                        if any(folder == it or folder.startswith(it + "/") for it in self.skipped):
                            self.errors.append(f"{where}: `**Proven**` of `{crate}`, which the root snek.toml has as `skipped`")
                        if self.manifests[path].get("model-only") and "model-only" not in line:
                            self.errors.append(f"{where}: `**Proven**` of `{crate}`, and doesn't say that it is `model-only`")
                        if self.declares_extern(crate) and not axioms[crate] and crate not in conditional:
                            self.errors.append(f"{where}: `**Proven**` of `{crate}` declares `extern` but links no direct or transitive `.axioms`")
                    proven.update(about)
                out.append(LINK.sub(lambda it: f"]({self.from_root(page, it[1])})", line))
        for crate, folder in self.crates.items():
            if (axioms[crate] or f"{folder}/mir/rpkg.sha256" in self.files) and crate not in proven:
                self.errors.append(f"{folder}: no `**Proven**` row is about it. One has to name `{crate}`, below a `<!-- proven: {crate} -->`")
        return HEADER + out

    def stand_ins(self):
        """The `stand-ins.axioms` of each crate, once it is about what the crate's `[rs.stand-ins]` replaces."""
        found = {}
        for crate, folder in self.crates.items():
            file = f"{folder}/{STAND_INS}"
            found[crate] = {file} if file in self.files else set()
            replaced = set(self.manifests[str(Path(folder).relative_to("rattle"))].get("rs", {}).get("stand-ins", {}))
            if not found[crate]:
                if replaced:
                    self.errors.append(f"{folder}: has `[rs.stand-ins]` and no {STAND_INS}. `snek prove --write` writes it")
                continue
            listed = self.axiom_crates(file)
            if not replaced or listed != replaced:
                self.errors.append(f"{file}: is stale. It has axioms of {sorted(listed)}, and `[rs.stand-ins]` replaces {sorted(replaced)}")
        return found

    def check_coverage(self):
        """Each `**Validated**` row, in any table of a page, is about what mir2llvm-tv covers."""
        own = {folder: name for name, folder in self.crates.items()}
        for page in self.pages:
            for at, line in prose(self.text(page)):
                if not line.startswith("|"):
                    continue
                cells = cells_of(line)
                verdict = next((it for it in cells if re.match(r"\s*\*\*(SMT-)?validated\b", it, flags=re.IGNORECASE)), None)
                if verdict is None:
                    continue
                mark = re.match(r"\s*(\*\*(?:SMT-)?validated)", verdict, flags=re.IGNORECASE)[1]
                claim = " ".join(asserted(it, mark) if it is verdict else it for it in cells)
                named = {
                    folder for path, name in self.crate_paths.items()
                    if any(token in (name, f"rattle/{path}") for token in re.findall(r"`([^`]+)`", claim))
                    for folder in [self.crates[name]]
                }
                named |= {it[0] for link in links(claim) if (it := target(page, link)) and it[0].endswith(".mir")}
                if not named and dirname(page) in own:
                    named = {dirname(page)}
                for it in sorted(named - self.coverage.keys()):
                    self.errors.append(f"{page}:{at}: `**Validated**` of {it}, which {COVERAGE} doesn't have")

    def covered(self):
        """How many crates and files of MIR mir2llvm-tv covers, how many of those crates on wasm32, and how many are C bindings."""
        crates = {it: entry for it, entry in self.coverage.items() if not it.endswith(".mir")}
        bindings = {it for it, entry in crates.items() if entry.get("c")}
        wasm32 = [it for it, entry in crates.items() if it not in bindings and not self.untranslated_on_wasm32(it, entry)]
        return len(crates), len(self.coverage) - len(crates), len(wasm32), len(bindings)

    def untranslated_on_wasm32(self, folder, entry):
        """Whether no export of a crate has LLVM there, so that nothing of it is validated."""
        manifest = self.manifests.get(str(Path(folder).relative_to("rattle")), {})
        exports = {export for it in ("rs", "js") for export in manifest.get(it, {}).get("exports", [])}
        return bool(exports) and exports <= set(entry.get("wasm32", {}).get("untranslated", []))

    def covered_wasm32(self):
        _, files, wasm32, _ = self.covered()
        return wasm32, files

    def validated(self):
        return self.covered()[:3]

    def site_crates(self):
        native, _, wasm32, _ = self.covered()
        return native, wasm32

    def covered_crates(self):
        return self.covered()[:1]

    def excluded_crates(self):
        return (len(self.excluded),)

    def shadow_crates(self):
        return (len(self.shadow),)

    def placed(self):
        """How many crates the coverage file has, in whichever place."""
        return (self.covered()[0] + len(self.excluded) + len(self.shadow),)

    def native_exceptions(self):
        """How many items it has as unreached, and how many exports as untranslated."""
        return tuple(sum(len(it.get(key, [])) for it in self.coverage.values()) for key in ("unreached", "untranslated"))

    def wasm32_exceptions(self):
        return tuple(sum(len(it.get("wasm32", {}).get(key, [])) for it in self.coverage.values()) for key in ("unreached", "untranslated"))

    def check_counts(self):
        for page, pattern, count in COUNTS:
            if page not in self.files:
                continue
            stated = [(at, it.groups()) for at, line in prose(self.text(page)) if (it := re.search(pattern, line))]
            wanted = getattr(self, count)()
            if not stated:
                self.errors.append(f"{page}: doesn't state its {count} counts, {wanted}, as COUNTS of docs/catalog.py has it")
            for at, words in stated:
                if tuple(map(number, words)) != wanted:
                    self.errors.append(f"{page}:{at}: says {', '.join(words)}, and the {count} counts are {', '.join(map(str, wanted))}")

    def list_digest(self, file):
        """The hash that `snek status` gives a list of axioms. A verdict's own has no reasons, which `axioms` of snek/src/sandbox/run.rs leaves out."""
        text = (self.root / file).read_bytes()
        if file.endswith(".verdict.axioms"):
            text = b"".join(it for it in text.splitlines(keepends=True) if not it.startswith(b"    // Why: "))
        return hashlib.sha256(text).hexdigest()

    def check_status(self, file):
        """Each `**Proven**` row against what `snek status --json` says of the MIR of its crates."""
        standings = {}
        try:
            data = json.loads(Path(file).read_text())
            if isinstance(data, dict) and set(data) == {"runner_warning", "crates"}:
                warning = data["runner_warning"]
                if isinstance(warning, str) and warning.strip() and isinstance(data["crates"], list):
                    self.errors.append(f"{file}: status is from an unverified runner ({warning}); refusing to verify `**Proven**` rows")
                    return
            if not isinstance(data, list):
                raise ValueError("top-level status JSON value isn't a list")
            for it in data:
                if it["target"] == "mir":
                    if it["crate"] in standings:
                        raise ValueError(f"{it['crate']} is there twice")
                    standings[it["crate"]] = (it["status"], it)
        except (ValueError, KeyError, TypeError) as error:
            self.errors.append(f"{file}: isn't what `snek status --json` writes: {error!r}")
            return
        for where, about, linked in self.claims:
            for crate in about:
                folder = self.crates[crate]
                status, it = standings.get(folder, ("missing", {}))
                own = self.own_axioms(folder)
                if status == "proven":
                    if own:
                        self.errors.append(f"{where}: `{crate}` is `proven`, but has {', '.join(sorted(own))}")
                elif status != "conditional":
                    self.errors.append(f"{where}: `**Proven**` of `{crate}`, which is `{status}`")
                elif "list" in it:
                    # A program has the hash of its list, and the names in it.
                    if not any(self.list_digest(file) == it["list"] and set(self.axiom_names(file)) == set(it.get("axioms", []))
                               for file in own & linked):
                        self.errors.append(f"{where}: `{crate}` is `conditional` on {len(it.get('axioms', []))} axioms, and no linked file of its own has exactly those")
                else:
                    # A library, or a program that this host can't link, only has the crates that declare foreign functions.
                    listed = set().union(*map(self.axiom_crates, linked))
                    if not it.get("foreign") or (missing := set(it["foreign"]) - listed):
                        self.errors.append(f"{where}: `{crate}` is `conditional` on {', '.join(sorted(missing)) if it.get('foreign') else 'nothing named'}, of which no linked file has axioms")

    def from_root(self, page, link):
        if (found := target(page, link)) is None:
            return link
        path, anchor = found
        return relpath(path, "docs") + (f"#{anchor}" if anchor else "")

    def root_text(self):
        return tomllib.loads(self.text("snek.toml"))

    def index(self):
        """A link to each page, by its title."""
        def named(page):
            title = next((line[2:] for _, line in prose(self.text(page)) if line.startswith("# ")), None)
            if title is None:
                self.errors.append(f"{page}: has no title")
            return f"[{title}]({page})"

        def crate(page):
            return f"[`{relpath(dirname(page), 'rattle')}`]({page})"

        topics = [named(it) for it in self.pages if it.startswith("docs/")]
        crates = [crate(it) for it in self.pages if it.startswith("rattle/")]
        return ["- **Topics:** " + ", ".join(topics), "- **Crates:** " + ", ".join(crates)]

    def readme(self):
        """What the root README.md has to be."""
        text = self.text("README.md")
        for name, lines in (("index", self.index()),):
            parts = re.split(rf"(?m)^(<!-- /?{name}\b.*-->)$", text)
            if len(parts) != 5 or not parts[3].startswith(f"<!-- /{name}"):
                self.errors.append(f"README.md: needs one `<!-- {name} -->` and one `<!-- /{name} -->`")
                continue
            parts[2] = "\n" + "\n".join(lines) + "\n"
            text = "".join(parts)
        return text

    def catalog(self):
        """What docs/catalog.md has to be."""
        text = self.text("docs/catalog.md") if "docs/catalog.md" in self.files else "# Proven catalog\n\n<!-- catalog -->\n<!-- /catalog -->\n"
        parts = re.split(r"(?m)^(<!-- /?catalog\b.*-->)$", text)
        if len(parts) != 5 or not parts[3].startswith("<!-- /catalog"):
            self.errors.append("docs/catalog.md: needs one `<!-- catalog -->` and one `<!-- /catalog -->`")
            return text
        parts[2] = "\n" + "\n".join(self.table()) + "\n"
        return "".join(parts)

    def check_untracked(self):
        paths = [":(glob)docs/*.md", ":(glob)rattle/**/README.md", ":(glob)quest/**/*.md"]
        command = ["git", "ls-files", "-z", "--others", "--exclude-standard", "--", *paths]
        for path in subprocess.check_output(command, cwd=self.root, text=True).split("\0"):
            if path:
                self.errors.append(f"untracked page: run `git add -- {shlex.quote(path)}` then run `just docs`")

    def check_links(self, readme, catalog):
        """Each link of each page of ours, with README.md as it will be, and those of the website to our files."""
        pages = {it: self.text(it) for it in self.files if it.endswith(".md") and not FOREIGN.match(it)}
        pages["README.md"] = readme
        pages["docs/catalog.md"] = catalog
        found = []
        for page, text in sorted(pages.items()):
            for number, line in prose(text):
                found += [(page, number, link, target(page, link)) for link in links(line)]
        for page in sorted(it for it in self.files if re.match(r"site/public/[^/]+\.(html|txt)$", it)):
            for number, line in enumerate(self.text(page).splitlines(), 1):
                found += [(page, number, link[0], link.groups()) for link in SITE_LINK.finditer(line)]
        anchors = {}
        for page, number, link, place in found:
            if place is None:
                continue
            path, anchor = place
            if path not in self.files and path not in self.folders:
                self.errors.append(f"{page}:{number}: {link}: Git has no such file")
            elif anchor and path in pages:
                if path not in anchors:
                    anchors[path] = slugs(pages[path])
                if anchor not in anchors[path]:
                    self.errors.append(f"{page}:{number}: {link}: no such heading")


def main(root, check, status=None):
    repo = Repo(root)
    if check:
        repo.check_untracked()
    readme = repo.readme()
    catalog = repo.catalog()
    repo.check_links(readme, catalog)
    repo.check_coverage()
    repo.check_counts()
    if status is not None:
        repo.check_status(status)
    is_new = readme != repo.text("README.md") or catalog != (repo.text("docs/catalog.md") if "docs/catalog.md" in repo.files else "")
    if check and is_new:
        repo.errors.append("generated docs are stale. `just docs` writes README.md and docs/catalog.md")
    for error in repo.errors:
        print(error, file=sys.stderr)
    if repo.errors:
        return 1
    if is_new:
        (repo.root / "README.md").write_text(readme)
        (repo.root / "docs/catalog.md").write_text(catalog)
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(allow_abbrev=False)
    parser.add_argument("--check", action="store_true", help="refuse generated docs that are stale, and write nothing")
    parser.add_argument("--status", metavar="FILE", help="also check the claims against what `snek status --json` wrote")
    words = parser.parse_args()
    sys.exit(main(Path(__file__).resolve().parent.parent, words.check, words.status))
