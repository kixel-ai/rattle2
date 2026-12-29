"""Writes the generated catalog and root README index, and checks all pages. `just docs` runs it, and `just ci` with `--check`.

It reads only files that Git tracks, and runs neither Rattle nor `snek`, so every host says the same: `git add` a new page first. A page is `docs/NAME.md` or
`rattle/**/README.md`. Its rows of the table are its own, between two marks, below the table's header:

    <!-- proven: CRATE CRATE -->
    | Claim | How we know |
    |---|---|
    | What holds | **Proven** by Rattle, about its MIR |
    <!-- /proven -->

The first mark names the crates that the rows are about, beside that of the page's own folder. A row is about those of them that it
names, as in `CRATE`, and about the folder's if it names none. A verdict starts with one of VERDICTS. **This can't tell whether a claim is true.** It refuses:

- a translated crate, or one with axioms, that no `**Proven**` row is about
- a `**Proven**` row about a crate that takes axioms and doesn't link them, or one that links those of another crate
- a `**Proven**` row about no crate, such as in a page about a translator, which is only tested
- a link in any page of ours, or from the website in site/, to a file or a heading that isn't there
- a root README.md that this would write differently
"""

import re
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


class Repo:
    def __init__(self, root):
        self.root = Path(root)
        names = ["git", "-C", str(root), "ls-files", "-z"]
        listed = subprocess.run(names, check=True, capture_output=True, text=True).stdout.split("\0")
        self.files = {it for it in listed if it and (self.root / it).is_file()}
        self.folders = {str(up) for it in self.files for up in Path(it).parents}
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

    def axioms(self, crate):
        """The direct and transitive axiom files used by a crate's proof."""
        path = self.resolve(crate)
        if path is None:
            return set()
        name = self.crate_names[path]
        folder = self.crates[name]
        found = {it for it in self.files if dirname(it) == folder and it.endswith(".axioms")}
        manifest = self.manifests[path]
        # FFI crates are proved by a sibling `<crate>_models` program. Its
        # imports.axioms are the proof assumptions for the library crate.
        model_path = next((model_path for model_path, model_name in self.crate_paths.items()
                           if model_name.endswith("_models") and
                           self.manifests[model_path].get("deps", [])[:1] in ([path], [self.crate_names[path]])), None)
        if not found and model_path is not None:
            model_folder = self.crates[self.crate_names[model_path]]
            found |= {it for it in self.files if dirname(it) == model_folder and it.endswith(".axioms")}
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
        found = {it for it in self.files if dirname(it) == folder and it.endswith(".axioms")}
        manifest = self.manifests[path]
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
            return (file.startswith(folder + "/") and file.endswith(".rt") and
                    not any(file.startswith(child + "/") for child in nested))
        def extern_block(text):
            text = re.sub(r"//[^\n]*|/\*.*?\*/", "", text, flags=re.DOTALL)
            return re.search(r"\b(?:unsafe\s+)?extern\s+\"[^\"]+\"\s*\{", text) is not None
        direct = any(extern_block(self.text(file))
                     for file in self.files if own(file))
        return direct or any(self.declares_extern(dependency, seen) for dependency in self.dependencies(path))

    def rows(self, page):
        """The rows of a page, the crates that its mark names, and that of its folder, if any."""
        text, start, crates, rows = self.text(page), None, [], []
        own = {folder: name for name, folder in self.crates.items()}.get(dirname(page))
        for number, line in prose(text):
            where = f"{page}:{number}"
            if mark := re.fullmatch(r"<!-- proven(?:: ([\w ]+))? -->", line):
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
                cells = re.split(r"(?<!\\)\|", line)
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
        for page in self.pages:
            crates, rows, own = self.rows(page)
            if page.startswith("rattle/") and not rows:
                self.errors.append(f"{page}: has no `<!-- proven -->` rows")
            pinned = OTHERS.get(dirname(page))
            for where, line, is_proven in rows:
                linked = {it[0] for link in links(line) if (it := target(page, link)) and it[0].endswith(".axioms")}
                cells = re.split(r"(?<!\\)\|", line)
                verdict = cells[2]
                if tested := re.search(r"\*\*tested\b", verdict, flags=re.IGNORECASE):
                    prefix = verdict[:tested.start()]
                    proven_start = prefix.find("**Proven")
                    after = prefix[proven_start:]
                    sentences = list(re.finditer(r"[.!?](?=\**\s)", after))
                    if sentences:
                        boundary = proven_start + sentences[-1].start() + 1
                    elif clause := re.search(r",|;|\b(?:and|but|while)\b", after, flags=re.IGNORECASE):
                        boundary = proven_start + clause.start()
                    else:
                        boundary = -1
                    verdict = prefix[:boundary] if boundary >= proven_start else prefix
                claim = cells[1] + " " + verdict
                about = [it for it in crates if f"`{it}`" in claim] or ([own] if own else [])
                taken = set().union(*(axioms[it] for it in about))
                conditional = {crate for crate in about
                               if any(crate != program and self.depends_on(program, crate) and
                                      linked & axioms[program] for program in crates)}
                conditional_files = {axiom for program in crates
                                     if any(crate != program and self.depends_on(program, crate)
                                            for crate in about)
                                     for axiom in axioms[program]}
                effective = taken | (linked & conditional_files)
                if linked - effective:
                    self.errors.append(f"{where}: links axioms that no crate of this row takes")
                if is_proven and effective - linked:
                    self.errors.append(f"{where}: only holds with {', '.join(sorted(effective - linked))}, and doesn't link that")
                if is_proven and not about and f"{dirname(page)}/{pinned}" not in self.files:
                    self.errors.append(f"{where}: is `**Proven**` of no crate, and what isn't one is only tested")
                if is_proven:
                    for crate in about:
                        if self.declares_extern(crate) and not axioms[crate] and crate not in conditional:
                            self.errors.append(f"{where}: `**Proven**` of `{crate}` declares `extern` but links no direct or transitive `.axioms`")
                    proven.update(about)
                out.append(LINK.sub(lambda it: f"]({self.from_root(page, it[1])})", line))
        for crate, folder in self.crates.items():
            if (axioms[crate] or f"{folder}/mir/rpkg.sha256" in self.files) and crate not in proven:
                self.errors.append(f"{folder}: no `**Proven**` row is about it. One has to name `{crate}`, below a `<!-- proven: {crate} -->`")
        return HEADER + out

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


def main(root, check):
    repo = Repo(root)
    readme = repo.readme()
    catalog = repo.catalog()
    repo.check_links(readme, catalog)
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
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit("usage: docs/catalog.py [--check]")
    sys.exit(main(Path(__file__).resolve().parent.parent, bool(sys.argv[1:])))
