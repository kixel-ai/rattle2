"""Writes what the root README.md has of the other pages, and checks all of them. `just docs` runs it, and `just ci` with `--check`.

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
- a link in any page of ours to a file or a heading that isn't there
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
        # Each crate by its name, which is its folder's.
        self.crates = {}
        for file in sorted(self.files):
            if re.fullmatch(r"rattle/.+/snek\.toml", file):
                self.crates[Path(file).parent.name] = dirname(file)
        self.pages = sorted(it for it in self.files if re.fullmatch(r"docs/[^/]+\.md|rattle/.+/README\.md", it))
        self.pages = [it for it in self.pages if not FOREIGN.match(it)]

    def text(self, file):
        return (self.root / file).read_text()

    def axioms(self, crate):
        """The files of the axioms that the proof of a crate takes, and None if it says it has foreign code and lacks them."""
        folder = self.crates[crate]
        found = {it for it in self.files if dirname(it) == folder and it.endswith(".axioms")}
        if not found and "foreign" in tomllib.loads(self.text(f"{folder}/snek.toml")):
            self.errors.append(f"{folder}: `[foreign]` in its snek.toml, but no `.axioms`")
        return found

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
            pinned = OTHERS.get(dirname(page))
            for where, line, is_proven in rows:
                linked = {it[0] for link in links(line) if (it := target(page, link)) and it[0].endswith(".axioms")}
                taken = set().union(*(axioms[it] for it in crates))
                if linked - taken:
                    self.errors.append(f"{where}: links axioms that no crate of this table takes")
                if is_proven and taken - linked:
                    self.errors.append(f"{where}: only holds with {', '.join(sorted(taken - linked))}, and doesn't link that")
                if is_proven and not crates and f"{dirname(page)}/{pinned}" not in self.files:
                    self.errors.append(f"{where}: is `**Proven**` of no crate, and what isn't one is only tested")
                if is_proven:
                    proven.update([it for it in crates if f"`{it}`" in line] or ([own] if own else []))
                out.append(LINK.sub(lambda it: f"]({self.from_root(page, it[1])})", line))
        for crate, folder in self.crates.items():
            if (axioms[crate] or f"{folder}/mir/rpkg.sha256" in self.files) and crate not in proven:
                self.errors.append(f"{folder}: no `**Proven**` row is about it. One has to name `{crate}`, below a `<!-- proven: {crate} -->`")
        return HEADER + out

    def from_root(self, page, link):
        if (found := target(page, link)) is None:
            return link
        path, anchor = found
        return relpath(path, ".") + (f"#{anchor}" if anchor else "")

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
        for name, lines in (("catalog", self.table()), ("index", self.index())):
            parts = re.split(rf"(?m)^(<!-- /?{name}\b.*-->)$", text)
            if len(parts) != 5 or not parts[3].startswith(f"<!-- /{name}"):
                self.errors.append(f"README.md: needs one `<!-- {name} -->` and one `<!-- /{name} -->`")
                continue
            parts[2] = "\n" + "\n".join(lines) + "\n"
            text = "".join(parts)
        return text

    def check_links(self, readme):
        """Each link of each page of ours, with README.md as it will be."""
        pages = {it: self.text(it) for it in self.files if it.endswith(".md") and not FOREIGN.match(it)}
        pages["README.md"] = readme
        anchors = {}
        for page, text in sorted(pages.items()):
            for number, line in prose(text):
                for link in links(line):
                    if (found := target(page, link)) is None:
                        continue
                    path, anchor = found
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
    repo.check_links(readme)
    is_new = readme != repo.text("README.md")
    if check and is_new:
        repo.errors.append("README.md: isn't what the pages say. `just docs` writes it")
    for error in repo.errors:
        print(error, file=sys.stderr)
    if repo.errors:
        return 1
    if is_new:
        (repo.root / "README.md").write_text(readme)
    return 0


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit("usage: docs/catalog.py [--check]")
    sys.exit(main(Path(__file__).resolve().parent.parent, bool(sys.argv[1:])))
