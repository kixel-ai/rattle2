#!/usr/bin/env python3
"""Writes the `paths` and `inputs` of quest.toml: which files each task reads, from what it runs.

    scripts/quest_paths.py          write them
    scripts/quest_paths.py --check  fail if that would change any
    scripts/quest_paths.py --all T  print all that task T reads, also what the setup steps before it have

A task that runs Cargo or `snek` reads what those need, so its list comes from:

- the packages that its `cargo` commands name, all that they use as `cargo metadata` says with those features, what their
  sources include by path, and `metadata.snek.inputs` for their tests
- what the JavaScript and TypeScript among all these import by path
- the crates of Rattle that its commands name, all that they use as each `snek.toml` says, their glue, and each `library.toml`
- what `snek/build.rs` bundles, if it builds `snek`
- the shells of the flake that its commands enter

Its commands are its `run` and each script that this names, and so on. scripts/quest_paths.toml adds what none of those say. A
list leaves out what a setup step before that task has, as `quest` puts those in its key too. A task that runs neither keeps the
list that quest.toml has by hand.

What it can't follow is an error, never a shorter list. So is a list that breaks a [[scope]] or [setup-users] of that file, which say
what an edit has to reach, and what it may not.
"""

import ast
import json
import re
import shlex
import subprocess
import sys
import tomllib
from fnmatch import fnmatchcase
from functools import cache
from pathlib import Path, PurePosixPath
from posixpath import dirname, join, normpath

EXTRA = "scripts/quest_paths.toml"
SNEK = "rattle/snek.sh"
MODES = {"build": "build", "check": "build", "run": "build", "clippy": "clippy", "test": "test", "nextest": "test"}
EXTRA_KEYS = {"crates", "except", "files", "glue", "libraries", "names", "packages", "unlisted"}


class Refused(Exception):
    """What nobody can derive, or a mistake in what somebody wrote."""


# ---- Patterns, as `quest` reads them


@cache
def covers(wide, narrow):
    """Whether one pattern has all files of another, whichever there are."""

    if not set("*?") & set(narrow):
        return files_of(wide).fullmatch(narrow) is not None

    def at(i, j):
        if i == len(a):
            return j == len(b)
        if a[i] == "**":
            # As a last part it has what is below, so something has to be there.
            return at(i + 1, j) and i + 1 < len(a) or j < len(b) and (i + 1 == len(a) or at(i, j + 1))
        if j == len(b) or b[j] == "**":
            return False
        return (a[i] == b[j] or not set("*?") & set(b[j]) and fnmatchcase(b[j], a[i])) and at(i + 1, j + 1)

    a, b = wide.split("/"), narrow.split("/")
    return at(0, 0)


@cache
def files_of(pattern):
    """The expression that the files of a pattern match."""
    parts = {"**/": "(?:[^/]+/)*", "**": ".+", "*": "[^/]*", "?": "[^/]"}
    return re.compile("".join(parts.get(it, re.escape(it)) for it in re.split(r"(\*\*/|\*\*|\*|\?)", pattern)))


def least(patterns, others=()):
    """These in order, without what another of them, or one of the others, has."""
    patterns = set(patterns) - set(others)
    wide = [it for it in others if set("*?") & set(it)]
    patterns = {it for it in patterns if not any(covers(other, it) for other in wide)}
    wide = [it for it in patterns if set("*?") & set(it)]
    return sorted(it for it in patterns if not any(other != it and covers(other, it) for other in wide))


# ---- Scripts


def uncommented(text, path=""):
    """A script without the lines that are comments, and with each command on one line."""
    if path in ("site/public/install.sh", "packaging/tests/install.test.sh"):
        # The installer prints a command and its test checks the message. Keep substitutions visible.
        text = re.sub(r'(?m)^[ \t]*says? "[^"$`\\\n]*"[ \t]*$', "", text)
    if path.endswith(".py"):
        # Drop only actual docstrings. A multiline string passed to a shell still runs.
        try:
            tree = ast.parse(text, filename=path)
        except SyntaxError as error:
            raise Refused(f"{path}:{error.lineno}: {error.msg}") from None
        lines = text.encode().splitlines(keepends=True)
        for node in ast.walk(tree):
            if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)) and ast.get_docstring(node) is not None:
                doc = node.body[0]
                for n in range(doc.lineno - 1, doc.end_lineno):
                    start = doc.col_offset if n == doc.lineno - 1 else 0
                    end = doc.end_col_offset if n == doc.end_lineno - 1 else len(lines[n].rstrip(b"\r\n"))
                    lines[n] = lines[n][:start] + b" " * (end - start) + lines[n][end:]
        text = b"".join(lines).decode()
    return re.sub(r"(?m)^\s*(#|//).*$", "", text).replace("\\\n", " ")


def words(text):
    return set(re.findall(r"\w+", text))


@cache
def includes(text):
    """What each include of some Rust is given."""
    text = re.sub(r"(?m)^\s*//.*$", "", text)
    return re.findall(r"(?:include(?:_str|_bytes)?!\s*\(|#\[path\s*=)\s*(?=([^;\]]*))", text)


# None of what this parses is changed after.
parsed = cache(tomllib.loads)


class Checkout:
    """The files of a checkout, and the graphs that they say."""

    def __init__(self, root, quoted=(), forwards=()):
        self.root, self.quoted, self.forwards = Path(root), quoted, forwards
        listed = self.output("git", "ls-files", "-z", "-co", "--exclude-standard").split("\0")
        self.files = {it for it in listed if it and self.root.joinpath(it).is_file()}
        self.rust = [it for it in self.files if it.endswith((".rs", ".rt"))]
        self.scripts = {it for it in self.files if it.endswith((".js", ".mjs", ".mts", ".ts"))}
        self.folders = set()
        for it in self.files:
            while (it := dirname(it)) and it not in self.folders:
                self.folders.add(it)
        self.pins = tomllib.loads(self.read("snek.toml"))
        # One of these is the older name.
        legacy = self.pins.get("crates-dir", self.pins.get("crates_dir"))
        self.patterns = self.pins.get("crates", ["*" if legacy == "." else f"{legacy or 'rattle'}/*"])
        self.home = legacy or "rattle"
        self.load_cargo()
        self.load_rattle()

    def output(self, *command):
        done = subprocess.run(command, cwd=self.root, capture_output=True, text=True)
        if done.returncode:
            raise Refused(f"`{' '.join(command)}` failed: {done.stderr.strip()}")
        return done.stdout

    @cache
    def read(self, path):
        try:
            return self.root.joinpath(path).read_text()
        except (OSError, UnicodeDecodeError) as error:
            raise Refused(f"can't read {path}: {error}") from None

    def matches(self, pattern):
        return any(files_of(pattern).fullmatch(it) for it in self.files)

    def hidden(self, exclude, reads):
        """The files that a task reads and that this pattern leaves out. Only a README may be, unless the task reads it by its name."""
        left = [it for it in self.files if files_of(exclude).fullmatch(it) and (it in reads or not it.endswith("/README.md"))]
        return [it for it in left if any(files_of(own).fullmatch(it) for own in reads)]

    # ---- Cargo

    def load_cargo(self):
        found = json.loads(self.output("cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"))
        top = Path(found["workspace_root"])
        self.packages, self.at = {}, {}
        for package in found["packages"]:
            package["folder"] = Path(package["manifest_path"]).parent.relative_to(top).as_posix()
            for target in package["targets"]:
                target["file"] = normpath(Path(target["src_path"]).relative_to(top, walk_up=True).as_posix())
            self.packages[package["name"]] = package
            self.at[package["folder"]] = package["name"]
        for package in self.packages.values():
            for dep in package["dependencies"]:
                if dep.get("path"):
                    dep["member"] = self.at.get(Path(dep["path"]).relative_to(top, walk_up=True).as_posix())
        # Cargo loads the manifest of every member, whichever it builds.
        globs = [it for it in tomllib.loads(self.read("Cargo.toml"))["workspace"]["members"] if "*" in it]
        self.manifests = {"Cargo.*", "rust-toolchain.toml"}
        for folder in self.at:
            own = [it for it in globs if covers(it, folder)] or [folder if "/" in folder else "*"]
            self.manifests.add(f"{own[0]}/Cargo.toml")

    def inputs(self, name):
        return ((self.packages[name]["metadata"] or {}).get("snek") or {}).get("inputs", [])

    def features(self, name, wanted, has_default):
        """The features and optional dependencies that these turn on, and the features that they give each other package."""
        table = self.packages[name]["features"]
        on, given, waiting = set(), {}, list(wanted) + ["default"] * (has_default and "default" in table)
        while waiting:
            it = waiting.pop()
            if it in on:
                continue
            on.add(it)
            if "/" in it:
                dep, feature = it.split("/")
                given.setdefault(dep.removesuffix("?"), set()).add(feature)
                if not dep.endswith("?"):
                    waiting.append(f"dep:{dep}")
            elif not it.startswith("dep:"):
                if it not in table:
                    raise Refused(f"the package {name} has no feature {it}")
                waiting += table[it]
        return on, given

    def packages_below(self, roots):
        """Every member that these need, each root with its mode, features, and whether it has the default ones."""
        seen, waiting = {}, [(name, tuple(sorted(on)), default, mode == "build") for name, mode, on, default in roots]
        while waiting:
            name, wanted, default, is_built = waiting.pop()
            if (wanted, default, is_built) in seen.setdefault(name, set()):
                continue
            seen[name].add((wanted, default, is_built))
            on, given = self.features(name, wanted, default)
            for dep in self.packages[name]["dependencies"]:
                own = dep["rename"] or dep["name"]
                if "member" not in dep or dep["optional"] and f"dep:{own}" not in on:
                    continue
                if dep["member"] is None:
                    raise Refused(f"{name} uses {dep['name']} by a path outside of the workspace")
                if dep["kind"] != "dev" or not is_built:
                    asked = tuple(sorted({*dep["features"], *given.get(own, ())}))
                    waiting.append((dep["member"], asked, dep["uses_default_features"], True))
        return set(seen)

    def sources(self, name):
        """What a package is built from."""
        package, found = self.packages[name], set()
        for target in package["targets"]:
            if not {"lib", "bin", "proc-macro", "custom-build"} & set(target["kind"]):
                continue
            file = target["file"]
            source = f"{package['folder']}/src"
            if file.startswith(f"{source}/"):
                found.add(f"{source}/**")
                continue
            found.add(file)
            if re.search(r"(?m)^(?!#\[path).*\n\s*(pub )?mod \w+;", "\n" + self.read(file)):
                raise Refused(f"{file} has a module without `#[path]`, so its file isn't known")
        if package["folder"].startswith("generated/"):
            crate = (package["metadata"] or {}).get("rattle", name)
            found |= {f"{self.folder(crate)}/mir/**", f"{self.folder(crate)}/snek.toml"}
        if name == "snek":
            found |= self.bundled()
        return found

    def bundled(self):
        listed = re.search(r"const BUNDLED: &\[&str\] = &\[(.*?)\n\];", self.read("snek/build.rs"), re.S)
        listed = re.findall(r'"([^"]+)"', uncommented(listed[1])) if listed else []
        for it in listed:
            if it not in self.files | self.folders:
                raise Refused(f"snek/build.rs bundles {it}, which isn't there")
        if not listed:
            raise Refused("snek/build.rs has no list BUNDLED")
        return {it if it in self.files else f"{it}/**" for it in listed}

    @cache
    def included(self, file):
        """What a file of Rust includes by its path."""
        found = set()
        for given in includes(self.read(file)):
            whole = re.match(r'(?:r#*)?"([^"]+)"', given)
            manifest = re.match(r'concat!\(\s*env!\(\s*"CARGO_MANIFEST_DIR"\s*\),\s*"/([^"]+)"', given)
            if whole:
                path = normpath(f"{dirname(file)}/{whole[1]}")
            elif manifest:
                package = max((it for it in self.at if file.startswith(f"{it}/")), key=len)
                path = normpath(f"{package}/{manifest[1]}")
            elif "OUT_DIR" in given or given[:1] in ("$", "{") or '\\"' in given:
                # The last two are the text of other code.
                continue
            elif file not in self.quoted:
                raise Refused(f"{file} includes `{given.splitlines()[0]}`, which isn't a path")
            else:
                continue
            # rustc refuses one that isn't there, unless this is the text of another crate in a test.
            if path in self.files:
                found.add(path)
        return found

    def modules(self, file):
        """The files of the modules of one that another includes, whose folder is no source of a package."""
        names = re.findall(r"(?m)(?:^\s*(#\[path)[^\n]*\n(?:\s*#\[[^\n]*\n)*)?^\s*(?:pub(?:\([^)]*\))? )?mod (\w+);", self.read(file))
        names = [name for by_path, name in names if not by_path]
        parents = {dirname(file)}
        stem = Path(file).stem
        if stem not in {"mod", "lib", "main"}:
            parents.add(join(dirname(file), stem))
        near = {join(parent, f"{name}{end}") for parent in parents for name in names for end in (".rs", "/mod.rs")}
        return near & self.files

    def with_included(self, patterns):
        """These, and what their Rust includes."""
        found = set(patterns)
        any_of = re.compile("|".join(files_of(it).pattern for it in patterns))
        waiting = [it for it in self.rust if any_of.fullmatch(it)]
        seen, reached = set(waiting), set()
        while waiting:
            file = waiting.pop()
            for it in self.included(file) | (self.modules(file) if file in reached else set()):
                found.add(it)
                reached.add(it)
                if it.endswith((".rs", ".rt")) and it not in seen:
                    seen.add(it)
                    waiting.append(it)
        return found

    def with_imported(self, patterns):
        """These, and what their JavaScript and TypeScript import by a path."""
        found = set(patterns)
        any_of = re.compile("|".join(files_of(it).pattern for it in patterns))
        waiting = [it for it in self.scripts if any_of.fullmatch(it)]
        seen = set(waiting)
        while waiting:
            file = waiting.pop()
            for given in re.findall(r"""(?:\bfrom|\bimport|\bnew URL)\s*\(?\s*["'](\.\.?/[^"']+)["']""", self.read(file)):
                path = normpath(f"{dirname(file)}/{given}")
                # One that isn't there is written before it runs, or nothing could run this.
                if path in self.files:
                    found.add(path)
                    if path in self.scripts - seen:
                        seen.add(path)
                        waiting.append(path)
        return found

    def of_cargo(self, roots, owns):
        """What these commands of Cargo read."""
        found = set()
        workspace = [(wanted, default, mode) for name, mode, wanted, default in roots if name == "*"]
        roots = [it for it in roots if it[0] != "*"] + [
            (name, mode, tuple(
                feature for feature in (
                    self.packages[name]["features"] if wanted is None else
                    (it for it in wanted if it in self.packages[name]["features"])
                ) if default or feature != "default"
            ), default)
            for wanted, default, mode in workspace
            for name in self.packages
        ]
        for name, mode, *_ in roots:
            if mode == "examples":
                found.add(f"{self.packages[name]['folder']}/examples/**")
            elif mode == "test":
                found |= set(owns.get(name, [f"{self.packages[name]['folder']}/**"])) | set(self.inputs(name))
            elif mode == "clippy":
                found.add(f"{self.packages[name]['folder']}/**/*.rs")
        below = self.packages_below(roots)
        for name in below:
            found |= self.sources(name)
        if "mir2rs" in below and "snek" in below:
            found |= self.translator_sources()
        # Those of all are shorter, and stay as they are when there is one more.
        generated = {name for name, it in self.packages.items() if it["folder"].startswith("generated/")}
        if generated <= below:
            found |= {f"{self.home}/**/mir/**", f"{self.home}/**/snek.toml"}
        for mode, below in (("test", "**"), ("clippy", "**/*.rs")):
            if generated <= {name for name, its, *_ in roots if its == mode}:
                found.add(f"generated/{below}")
        return self.with_included(found) | self.manifests

    def translator_sources(self):
        # The key of `snek rs` has a hash of all these.
        listed = re.search(r"const TRANSLATOR_CRATES: [^=]*= \[(.*?)\];", self.read("snek/build/translator.rs"), re.S)
        if not listed:
            raise Refused("snek/build/translator.rs has no list TRANSLATOR_CRATES")
        return {f"{it}/src/**" for it in re.findall(r'"([^"]+)"', listed[1])}

    def clippy_inputs(self):
        """Quest scopes paths in member directories to their owners. Cross-member includes must reach the reader too."""
        # snek/build.rs hashes these even when they are not Cargo dependencies.
        shared = self.translator_sources() | {"**/*clippy.toml"}
        for name, package in self.packages.items():
            folder = package["folder"]
            own = self.sources(name) | {f"{folder}/**/*.rs"}
            for it in self.with_imported(self.with_included(own)):
                # Paths outside the workspace already reach every unit. Use the nearest owner for nested packages.
                owner = next((str(p) for p in PurePosixPath(it).parents if str(p) in self.at), None)
                if owner and owner != folder:
                    shared.add(it)
        return shared

    # ---- Rattle

    def load_rattle(self):
        self.crates = {}
        self.crate_modules = {}
        for file in self.files:
            if not file.endswith("/snek.toml"):
                continue
            folder = dirname(file)
            candidates = [folder]
            while "/" in candidates[-1]:
                candidates.append(candidates[-1].rsplit("/", 1)[0])
            if folder == "snek.toml" or not any(
                self.crate_pattern_matches(candidate, pattern)
                for candidate in candidates
                for pattern in self.patterns
            ):
                continue
            # `parsed` is cached by manifest text. Keep the folder annotation
            # local because identical manifests can belong to different crates.
            own = {**parsed(self.read(file)), "_folder": folder}
            key = folder.removeprefix(f"{self.home}/")
            module = key.rsplit("/", 1)[-1].replace("-", "_")
            if module in self.crate_modules and self.crates[self.crate_modules[module]]["_folder"] != folder:
                raise Refused(f"two crates are named {module}")
            self.crates[key] = own
            self.crate_modules[module] = key
        self.libraries = {dirname(it) for it in self.files if it.endswith("/library.toml")}

    def folder(self, crate):
        own = self.crates.get(crate)
        if own is None:
            key = self.crate_modules.get(crate.replace("-", "_"))
            own = self.crates.get(key)
        if own is None:
            raise Refused(f"no crate is in {self.home}/{crate}")
        return own["_folder"]

    def own(self, crate):
        own = self.crates.get(crate)
        if own is None:
            own = self.crates.get(self.crate_modules.get(crate.replace("-", "_")))
        if own is None:
            raise Refused(f"no crate is in {self.home}/{crate}")
        return own

    def has_crate(self, crate):
        return crate in self.crates or crate.replace("-", "_") in self.crate_modules

    @staticmethod
    def crate_pattern_matches(path, pattern):
        parent, _, leaf = pattern.rpartition("/")
        if "*" not in leaf:
            return path == pattern
        prefix, suffix = leaf.split("*", 1)
        got_parent, _, got_leaf = path.rpartition("/")
        return (
            got_parent == parent
            and got_leaf != ""
            and not got_leaf.startswith(".")
            and got_leaf != "target"
            and got_leaf.startswith(prefix)
            and got_leaf[len(prefix):].endswith(suffix)
        )

    def of_rattle(self, crates, libraries, glue):
        """What it takes to bind and to compile these."""
        found, roots, waiting = set(), set(), list(crates)
        libraries = set(libraries)
        while waiting or libraries:
            if libraries:
                library = libraries.pop()
                found.add(f"{library}/library.toml")
                if f"{library}/api.json" in self.files:
                    found.add(f"{library}/api.json")
                own = tomllib.loads(self.read(f"{library}/library.toml"))
                waiting += [it["crate"] for it in own["crates"]]
                # Their glue is a crate too.
                waiting += [f"{own['name']}_{it}" for it in glue if f"{own['name']}_{it}" in self.crates]
                continue
            crate = waiting.pop()
            if crate in roots:
                continue
            roots.add(crate)
            self.folder(crate)
            waiting += [f"{crate}_{it}" for it in glue if self.has_crate(f"{crate}_{it}")]
            if source := self.own(crate).get("generated", {}).get("from"):
                (libraries.add if source in self.libraries else waiting.append)(source)
        # The hashes that are beside the MIR of a crate are of all files of those that it uses, which `snek` compares.
        return found | {f"{self.folder(it)}/**" for it in self.crates_below(roots)}

    def crates_below(self, roots):
        found, waiting = set(), list(roots)
        while waiting:
            crate = waiting.pop()
            # The pin of one of another repository is in snek.toml.
            if crate in found or not self.has_crate(crate) and crate in self.pins.get("external", {}):
                continue
            self.folder(crate)
            found.add(crate)
            own = self.own(crate)
            waiting += own.get("deps", []) + own.get("program-deps", [])
        return found

    # ---- Commands

    def commands(self, run):
        """The text of a command and of each script that it names, and the paths that they name."""
        texts, named, waiting = [], set(), [uncommented(run)]
        while waiting:
            text = waiting.pop()
            texts.append(text)
            for token in re.findall(r"[\w./-]+", text):
                token = normpath(token.lstrip("/"))
                if token in self.files and token not in named:
                    named.add(token)
                    if token.endswith((".sh", ".py")) and token != SNEK:
                        script = uncommented(self.read(token), token)
                        # Only drop the fallback build in the branch guarded by the supplied binary.
                        if "SNEK_BIN=" in run:
                            script = re.sub(
                                r'(?m)^(if \[ -z "\$\{SNEK_BIN:-\}" \]; then\n|snek=\$\{SNEK_BIN:-\}\nif \[ -z "\$snek" \]; then\n)'
                                r'\s*cargo build -q (?:--target-dir "\$\{CARGO_TARGET_DIR:-\$PWD/\.tmp/targets/setup\}" )?-p snek(?: --bin snek)?\n',
                                r"\1", script,
                            )
                        waiting.append(re.sub(r"\bcargo\b", "", script) if token in self.forwards else script)
        return "\n".join(texts), named

    def cargo_roots(self, text):
        """The packages that the commands in a text name, and the folders of the workspaces that aren't ours."""
        roots, others = [], set()
        if hidden := re.search(r"""\bcargo[ \t]+[+$"'][^\n;|&]*""", text):
            raise Refused(f"`{hidden[0].strip()}` doesn't say its command first")
        for command, given in re.findall(r"\bcargo[ \t]+(?!=)([\w-]+)([^\n;|&]*)", text):
            if command == "fmt":
                continue
            if command not in MODES:
                raise Refused(f"`cargo {command}` is a command that this doesn't know")
            fragment = re.split(r"\s--(?=\s|$)", given)[0].rstrip()
            # The command matcher starts at `cargo`, so a shell quote that
            # wraps the whole command can leave one unmatched quote here.
            if fragment and fragment[-1] in "\"'" and fragment.count(fragment[-1]) % 2:
                fragment = fragment[:-1]
            try:
                given = shlex.split(fragment)
            except ValueError as error:
                raise Refused(f"`cargo {command}` has invalid quoting: {error}") from None
            expanded = []
            for token in given:
                if token.startswith(("-F=", "-p=")):
                    expanded += [token[:2], token[3:]]
                elif token.startswith("--") and "=" in token:
                    flag, value = token.split("=", 1)
                    expanded += [flag, value]
                elif token.startswith("-F") and token != "-F":
                    expanded += ["-F", token[2:]]
                elif token.startswith("-p") and token != "-p":
                    expanded += ["-p", token[2:]]
                else:
                    expanded.append(token)
            given = expanded
            after = lambda *flags: [given[i + 1] for i, it in enumerate(given[:-1]) if it in flags]
            names = after("-p", "--package") + ["*"] * ("--workspace" in given)
            if manifest := after("--manifest-path"):
                file = normpath(manifest[0])
                if file not in self.files:
                    raise Refused(f"`cargo {command}` has the manifest {manifest[0]}, which isn't a file here")
                folder = dirname(file)
                if folder in self.at:
                    names = names or [self.at[folder]]
                elif folder:
                    others.add(self.alone(folder))
                    continue
            if not names:
                raise Refused(f"`cargo {command} {' '.join(given)}` names no package")
            all_features = "--all-features" in given
            wanted = [it for value in after("--features", "-F") for it in re.split(r"[\s,]+", value) if it]
            for name in names:
                if name != "*" and name not in self.packages:
                    raise Refused(f"`cargo {command}` names {name}, which is no package")
            if "*" not in names:
                for it in wanted:
                    if not any(it in self.packages[name]["features"] for name in names):
                        raise Refused(f"`cargo {command}` has the feature {it}, which none of its packages has")
            elif wanted and not any(it in package["features"] for it in wanted for package in self.packages.values()):
                raise Refused(f"`cargo {command}` has the feature {wanted[0]}, which no workspace package has")
            for name in names:
                default = not ("--no-default-features" in given)
                on = (None if name == "*" else tuple(
                    it for it in self.packages[name]["features"] if default or it != "default"
                )) if all_features else tuple(
                    it for it in wanted if name == "*" or it in self.packages[name]["features"]
                )
                roots.append((name, MODES[command], on, default))
                if "--example" in given and self.has_example(name, after("--example")):
                    roots.append((name, "examples", on, default))
        return roots, others

    def alone(self, folder):
        """The folder of a workspace of its own, which can't use what is outside of it, as nothing here would follow that."""
        for file in self.files:
            if file.startswith(f"{folder}/") and file.endswith("Cargo.toml"):
                for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', uncommented(self.read(file))):
                    if not normpath(f"{dirname(file)}/{path}").startswith(f"{folder}/"):
                        raise Refused(f"{file} uses {path}, which is outside of its workspace")
        return folder

    def has_example(self, name, wanted):
        return any(it["name"] in wanted and "example" in it["kind"] for it in self.packages[name]["targets"])

    def of_flake(self, text):
        """The files of what the commands take from the flake, which aren't in a key of `quest`."""
        named = r"""nix (?:develop|build|shell|run)\b[^\n|;#]*?["' ](?:\.|path:\.|\$\{?\w+\}?)#([\w-]+)"""
        waiting = set(re.findall(named, text)) | ({"llvm"} if "nix/with-llvm.sh" in text else set())
        found = {"flake.lock", "flake.nix", "nix/shells/default.nix"} if waiting else set()
        waiting, seen = waiting - {"default"}, {"default"}
        discovered = set()
        while waiting:
            output = waiting.pop()
            seen.add(output)
            # In flake.nix only the selected attribute names its imports. The other outputs are lazy.
            it = re.escape(output)
            defines = re.compile(rf"(?<![\w-]){it} =[^;{{]*|\binherit\b[^;]*(?<![\w-]){it}(?![\w-])[^;]*;")
            own = {}
            for file in self.files:
                if file == "nix/shells/default.nix" and output != "default":
                    continue
                if file == "flake.nix" or file.startswith("nix/") and file.endswith(".nix"):
                    sets = defines.findall(uncommented(self.read(file)))
                    if sets:
                        own[file] = " ".join(sets)
            if not own:
                raise Refused(f"no file of the flake has the output `{output}`")
            discovered |= set(own)
            # Follow only relative imports from files reached for an output.
            # Absolute inputs such as `nixpkgs` are outside this checkout.
            imports = set(own)
            while imports:
                file = imports.pop()
                source = own[file] if file == "flake.nix" else uncommented(self.read(file))
                waiting |= set(re.findall(r"devShells\.\$\{system\}\.([\w-]+)", source)) - seen
                for to in re.findall(r"\b(?:import|importTOML)\s+([.]{1,2}/[\w./-]+)", source):
                    path = normpath(join(dirname(file), to))
                    if path in self.files and path not in discovered:
                        discovered.add(path)
                        imports.add(path)
        return found | discovered

    def crates_in(self, text, plain, given):
        """The crates that a text names. One whose name is a word too, or that is in the folder of another, has to be named by its
        path, or alone in one of these, which are where a name can only be a crate."""
        named = {it for it in words(text) & set(self.crates) if it not in plain}
        for path in re.findall(r"[\w/]+", text):
            inner = path.split(f"{self.home}/", 1)[-1]
            if "/" in path and inner in self.crates:
                named.add(inner)
            elif inner != path:
                # A file of one, which is in the innermost.
                parts = inner.split("/")
                named |= set(next(({it} for n in range(len(parts), 0, -1) if (it := "/".join(parts[:n])) in self.crates), ()))
        for it in self.crates:
            if it in given or it.rsplit("/", 1)[-1] in given:
                named.add(it)
        return named

    def libraries_in(self, text):
        """The libraries of several crates that a text names. `ffi` is a command and a feature of `snek` too."""
        text = re.sub(r"(--features|-F)[ =]+[\w,-]+", " ", text)
        text = re.sub(r"""(snek|snek\.sh|SNEK_BIN|\})["']*\s+ffi\b""", " ", text)
        return {it for it in self.libraries if re.search(rf"(?<![\w./-]){re.escape(it)}(?![\w./-])", text)}


# ---- Tasks


def strings(text):
    """What a file of code has in quotes."""
    return re.findall(r'"([^"\n]*)"', re.sub(r"(?m)^\s*//.*$", "", text))


def bound(text):
    """The words of a script that can only be crates: those of its lists, and what it gives to the commands of `snek`."""
    lists = re.findall(r"\w+\+?=\(([^)$]*)\)", text)
    given = re.findall(r"""(?:snek|snek\.sh|SNEK_BIN|\})["']*\s+(?:ffi(?:\s+pack)?|c|js|fetch)\s+([^\n;|&]*)""", text)
    given += re.findall(r"(?:reproduce|consume)\.sh\s+([^\n;|&]*)", text)
    return {it for part in lists + given for it in re.split(r"[\s=\"']+", part)}


def operands(text):
    """Each command of `snek` in a text, and what it is given."""
    return re.findall(r"""(?:\bsnek|\bsnek\.sh|\bSNEK_BIN\}?)["']*[ \t]+([a-z]+)\b([^\n;|&]*)""", text)


HOST_STATE = re.compile(
    # Shell commands (including cargo run -p snek -- prove) and Python argument lists.
    r"""(?:\bsnek(?:\.sh)?|\bSNEK_BIN\}?)["']*(?:\s+|,\s*)(?:--\s+)?["']?(?:prove|cache|toolchain|fetch|upload)\b"""
    r"|rattle/test_runner\.sh\b"
    r"|runner::[^\n;|&]*--ignored\b|(?:~|\bHOME\}?)/\.cache\}?/snek\b|XDG_CACHE_HOME\}?/snek\b"
)


def check_cache(name, text, wrapper_ok):
    if hit := HOST_STATE.search(text):
        reason = hit[0]
    elif SNEK in text and not wrapper_ok:
        reason = SNEK
    else:
        return
    raise Refused(f"[tests.{name}] needs cache = false because it uses {reason}")


def derived(checkout, name, run, extra, given, *, cached=False, wrapper_ok=False):
    """All that a task reads, or nothing if quest.toml has its list by hand."""
    text, named = checkout.commands(run)
    if cached:
        check_cache(name, text, wrapper_ok)
    uses_snek = SNEK in named or "SNEK_BIN" in text or re.search(r"/debug/snek\b", text)
    if not uses_snek and not re.search(r"\bcargo\s", text):
        if extra:
            raise Refused(f"[{name}] in {EXTRA} is of a task that runs neither Cargo nor `snek`, so quest.toml has its list")
        return None
    unknown = set(extra) - EXTRA_KEYS
    if unknown:
        raise Refused(f"[{name}] in {EXTRA} has the unknown key {min(unknown)}")
    if "unlisted" in extra:
        if others := set(extra) - {"unlisted"}:
            raise Refused(f"[{name}] in {EXTRA} is unlisted, so its {min(others)} would say nothing")
        return None
    if SNEK in named and "SNEK_BIN=" not in run:
        raise Refused(f"[{name}] runs {SNEK} without SNEK_BIN, which would build `snek` again")
    for it in extra.get("files", []):
        if not checkout.matches(it):
            raise Refused(f"[{name}] in {EXTRA} has {it}, which no file matches")
    roots, others = checkout.cargo_roots(text)
    for it in extra.get("packages", []):
        # Those that `snek test` runs, which is all but our tools.
        tools = {n for n, p in checkout.packages.items() if ((p["metadata"] or {}).get("snek") or {}).get("role") == "tool"}
        for package in set(checkout.packages) - tools if it == "crates" else [it]:
            if package not in checkout.packages:
                raise Refused(f"[{name}] in {EXTRA} has {package}, which is no package")
            roots.append((package, "test", (), True))
    if uses_snek:
        # It reads them all, whichever crate it is for.
        found = {f"{checkout.home}/**/snek.toml"}
    else:
        found = set()
    found |= set(extra.get("files", [])) | named | checkout.of_flake(text) | {f"{it}/**" for it in others}
    if others:
        found.add("rust-toolchain.toml")
    if roots:
        found |= checkout.of_cargo(roots, given["packages"])
    crates = checkout.crates_in(text, given["words"], bound(text)) if "glue" in extra else set()
    libraries = checkout.libraries_in(text) if "glue" in extra else set()
    for it in extra.get("libraries", []):
        if it not in checkout.libraries:
            raise Refused(f"[{name}] in {EXTRA} has {it}, which has no library.toml")
        libraries.add(it)
    for command, its in operands(text) if "glue" not in extra else ():
        if command in ("ffi", "c", "js"):
            raise Refused(f"[{name}] runs `snek {command}`, so it needs `glue` in {EXTRA}")
        if "$" in its and not set(extra) & {"crates", "files", "names"}:
            raise Refused(f"[{name}] runs `snek {command}{its.rstrip()}`, whose crates {EXTRA} has to say")
        crates |= checkout.crates_in(its, given["words"], set(re.split(r"[\s=\"']+", its)))
    for file in extra.get("names", []):
        own = checkout.read(file)
        plain = re.sub(r"(?m)^\s*//.*$", "", own)
        found |= {file} | {it for it in re.findall(r"[\w./-]+", plain) if it in checkout.files}
        if file.endswith((".rs", ".toml")):
            quoted = strings(own)
            crates |= checkout.crates_in("\n".join(quoted), given["words"], set(quoted))
        else:
            own = uncommented(own, file)
            crates |= checkout.crates_in(own, given["words"], bound(own))
    excepted = set(extra.get("except", []))
    if excepted - crates:
        raise Refused(f"[{name}] in {EXTRA} leaves out {min(excepted - crates)}, which nothing names")
    crates = crates - excepted | set(extra.get("crates", []))
    return checkout.with_imported(found | checkout.of_rattle(crates, libraries, extra.get("glue", [])))


def check_scopes(checkout, both, tests, patterns, scopes, users):
    """Refuse lists that leave out a test which an edit has to reach, or have one which it may not."""

    def steps(name):
        return {name}.union(*(steps(it) for it in both[name].get("after", [])))

    def reaches(file, name):
        """Whether an edit of this file has a task run again, by its own list or that of a step before it."""
        return any(
            any(files_of(own).fullmatch(file) for own in patterns[it])
            and not any(files_of(own).fullmatch(file) for own in both[it].get("exclude", []))
            for it in steps(name)
        )

    for step, marks in users.items():
        if step not in both or not marks:
            raise Refused(f"[setup-users] in {EXTRA} has {step}, which is no setup step or has no text to look for")
        for name, task in tests.items():
            if (step in steps(name)) != any(it in task["run"] for it in marks):
                raise Refused(f"[tests.{name}] has to run after [setup.{step}] if, and only if, it has {' or '.join(marks)}")
    for scope in scopes:
        if set(scope) - {"files", "reaches", "misses"} or not scope.get("files") or not scope.get("reaches"):
            raise Refused(f"a [[scope]] in {EXTRA} needs `files` and `reaches`, and may have `misses`")
        for name in scope["reaches"] + scope.get("misses", []):
            if name not in both:
                raise Refused(f"a [[scope]] in {EXTRA} has {name}, which is no task of quest.toml")
        for file in scope["files"]:
            if file not in checkout.files:
                raise Refused(f"a [[scope]] in {EXTRA} has {file}, which isn't a file here")
            for name in scope["reaches"]:
                if not reaches(file, name):
                    raise Refused(f"an edit of {file} has to reach [{name}], and doesn't")
            for name in scope.get("misses", []):
                if reaches(file, name):
                    raise Refused(f"an edit of {file} may not reach [{name}], and does")


ARRAY = re.compile(r"(?ms)^(paths|inputs) = \[(?:[^\n]*\]|\n.*?^\])\n")


def split(text):
    """The tables of quest.toml, as text."""
    return re.split(r"(?m)^(?=\[)", text)


def settled(text):
    """quest.toml of a merge that stopped, with ours of each conflict that is only between whole lists."""
    ours = lambda it: it[1] if ARRAY.sub("", it[1]) == ARRAY.sub("", it[2]) else it[0]
    return re.sub(r"(?ms)^<{7}[^\n]*\n(.*?)(?:^\|{7}[^\n]*\n.*?)?^={7}\n(.*?)^>{7}[^\n]*\n", ours, text)


def written(key, patterns):
    """An array as `just fix` leaves it."""
    if not patterns:
        return ""
    quoted = [f'"{it}"' for it in patterns]
    line = f"{key} = [{', '.join(quoted)}]\n"
    return line if len(line) <= 81 else f"{key} = [\n" + "".join(f"  {it},\n" for it in quoted) + "]\n"


def generate(checkout, text, extra, whole=None):
    """quest.toml with the lists that it should have, or all that one task reads."""
    # The lists may have conflicts of a merge, as they are written anew.
    merged, text = text, settled(text)
    without = "".join(ARRAY.sub("", it) for it in split(text))
    if left := re.search(r"(?m)^<{7}.*\n(.*)", without):
        raise Refused(f"quest.toml has a conflict in more than its lists, before `{left[1]}`")
    tasks = tomllib.loads(without)
    wrappers = extra.pop("cached-wrappers", {})
    scopes, users = extra.pop("scope", []), extra.pop("setup-users", {})
    given = {"words": set(extra.pop("words", [])), "packages": extra.pop("packages", {})}
    for name, owns in given["packages"].items():
        if name not in checkout.packages:
            raise Refused(f"[packages] in {EXTRA} has {name}, which is no package")
        for it in owns:
            if not checkout.matches(it):
                raise Refused(f"[packages] in {EXTRA} has {it} of {name}, which no file matches")
    setups, tests = tasks.get("setup", {}), tasks.get("tests", {})
    both = setups | tests
    if stale := set(extra) - set(both):
        raise Refused(f"{EXTRA} has [{min(stale)}], which is no task of quest.toml")
    if stale := set(wrappers) - set(tests):
        raise Refused(f"{EXTRA} allows a cached wrapper for missing test {min(stale)}")
    reads, shared = {}, {}
    for name, task in both.items():
        run, more = task["run"], extra.get(name, {})
        if "workspace" in task:
            # Only a full all-targets lint has a known mapping to Quest units. Reject partial selections.
            lint = r'(?:CARGO_TARGET_DIR="[^"]+" )?cargo clippy \$QUEST_CARGO_PACKAGES --all-targets -- -D warnings'
            if (name not in tests or task["workspace"] != "cargo" or set(task) & {"exclude_units", "unit_inputs", "unit_after"}
                    or set(more) - {"files"} or not re.fullmatch(lint, run)):
                raise Refused(f"[{name}] unsupported workspace command or selection")
            run = run.replace("$QUEST_CARGO_PACKAGES", "--workspace")
            shared[name] = checkout.clippy_inputs() | set(more.get("files", []))
        reads[name] = derived(checkout, name, run, more, given,
                              cached=name in tests and task.get("cache") is not False, wrapper_ok=bool(wrappers.get(name)))
        # The drivers build generated glue and its raw dependencies in a fresh checkout.
        if name == "snek-ffi-drivers":
            for path in ("rattle/courier_raw/**", "rattle/courier_node/**"):
                if not any(covers(pattern, path) for pattern in reads[name] or ()):
                    raise Refused(f"[tests.{name}] misses {path}")
        if name in shared:
            reads[name] |= shared[name]

    for part in split(merged):
        head = re.match(r"\[(?:setup|tests)\.([\w-]+)\]", part)
        if "\n<<<<<<<" in part and not (head and reads[head[1]] is not None):
            raise Refused(f"quest.toml has a conflict in {part.splitlines()[0]}, whose list is by hand")
    # A list by hand is as quest.toml has it.
    patterns = {name: its for name, its in reads.items() if its is not None}
    for part in split(text):
        head = re.match(r"\[(setup|tests)\.([\w-]+)\]", part)
        if head and reads[head[2]] is None:
            own = tomllib.loads(part)[head[1]][head[2]]
            patterns[head[2]] = set(own.get("paths", [])) | set(own.get("inputs", []))
    check_scopes(checkout, both, tests, patterns, scopes, users)

    @cache
    def before(name):
        """What the setup steps that a task runs after have."""
        found = set()
        for it in both[name].get("after", []):
            found |= before(it)
            if it in setups:
                found |= reads[it] or set()
        return found

    if whole:
        if whole not in both:
            raise Refused(f"there is no task {whole}")
        return least(patterns[whole] | before(whole))
    parts = []
    for part in split(text):
        head = re.match(r"\[(setup|tests)\.([\w-]+)\]", part)
        key = {"setup": "inputs", "tests": "paths"}.get(head and head[1])
        if head and reads[head[2]] is not None:
            name = head[2]
            for it in both[name].get("exclude", []):
                if hidden := checkout.hidden(it, reads[name]):
                    raise Refused(f"[{head[1]}.{name}] excludes {it}, but reads {min(hidden)}")
            if name in tests and not least(reads[name], before(name)):
                raise Refused(f"[tests.{name}] reads nothing that its setup steps don't")
            common = shared.get(name, set())
            array = written(key, least(reads[name], before(name) | common))
            if name in shared:
                array += written("inputs", least(common, before(name)))
            found = ARRAY.search(part)
            if found:
                part = part[: found.start()] + array + ARRAY.sub("", part[found.end() :])
            else:
                lines = part.splitlines(keepends=True)
                at = next(i for i, it in enumerate(lines) if it.startswith("run ="))
                part = "".join(lines[:at]) + array + "".join(lines[at:])
        parts.append(part)
    return "".join(parts)


def main(arguments, root):
    if arguments not in ([], ["--check"]) and not (len(arguments) == 2 and arguments[0] == "--all"):
        sys.exit(__doc__)
    try:
        extra = tomllib.loads(Path(root, EXTRA).read_text())
        checkout = Checkout(root, extra.pop("quoted", []), extra.pop("forwards", []))
        text = checkout.read("quest.toml")
        if arguments[:1] == ["--all"]:
            print("\n".join(generate(checkout, text, extra, arguments[1])))
            return 0
        wanted = generate(checkout, text, extra)
    except (Refused, tomllib.TOMLDecodeError) as error:
        print(f"quest.toml: {error}", file=sys.stderr)
        return 1
    if wanted == text:
        return 0
    if not arguments:
        Path(root, "quest.toml").write_text(wanted)
        return 0
    lists = lambda it: {split.splitlines()[0]: tomllib.loads(split) for split in split(it) if re.match(r"\[(setup|tests)\.", split)}
    try:
        had, has = lists(text), lists(wanted)
    except tomllib.TOMLDecodeError:
        had, has = {}, {}
    for head in had:
        kind, name = head.strip("[]").split(".")
        for key in ("paths", "inputs"):
            old, new = (set(it[head][kind][name].get(key, [])) for it in (had, has))
            for sign, ones in (("lacks", new - old), ("needs no", old - new)):
                for it in sorted(ones):
                    print(f"quest.toml: {head} {key} {sign} {it}", file=sys.stderr)
    print("Run `just fix` (or `just quest-paths`) to regenerate quest.toml", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], Path(__file__).resolve().parent.parent))
