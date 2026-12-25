"""planted.py [--rattle] [FILE...]

Plants mistakes in `snek`, one at a time, and checks that its tests see each: those in these files, such as `store.rs`, or
all. With --rattle, the mistakes are those that only show with Rattle, and `rattle/test.sh` has to see them. That needs the
toolchain. Rattle runs only for what no run before gave it here, and `replay.py` answers the rest."""

import os
import re
import shlex
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
LANES = 6
TEST = ["cargo", "test", "-q", "-p", "snek"]

# A file in src/, what to replace, and by what.
UNIT = [
    # What is proven.
    ("ledger.rs", "(rests_on_proofs(session, aim) && mir", "(true && mir"),
    ("ledger.rs", "State::Refused | State::Broken(_) => failed.push(name)", "State::Refused => failed.push(name),\n            State::Broken(_) => {}"),
    ("ledger.rs", "            _ => blocked.push(name),", "            _ => {}"),
    ("ledger.rs", "has(it, Kind::Bodies)", "true || has(it, Kind::Bodies)"),
    ("ledger.rs", "(has(it, Kind::Typing) || has(it, Kind::Verdict))", "true"),
    ("ledger.rs", "        return now;\n    }\n    // The first", "        return now;\n    }\n    if record.was == Was::Proven {\n        return Standing::Proven(Proven { mir: None });\n    }\n    // The first"),
    ("plan.rs", "            match foreign.is_empty() {", "            match foreign.is_empty() || true {"),
    ("plan.rs", "let foreign = below.iter().chain(own).filter(|it| it.is_foreign);", "let foreign = below.iter().take(0).chain(own).filter(|it| it.is_foreign);"),
    ("plan.rs", "        let claim = Claim::Conditional {\n            foreign: declaring,\n            axioms: Some((joined, list)),\n        };", "        let _ = (declaring, list);\n        let claim = Claim::Proven { mir: None };"),
    ("ledger.rs", "|| is_conditional && it.kind.serves_foreign())", "|| it.kind.serves_foreign())"),
    # A trial that is called a theorem, and what no key has.
    ("ledger.rs", " && rest.iter().all(is_known)", " && (rest.iter().all(is_known) || true)"),
    ("ledger.rs", " && step.kind.proof() == Some(first)", ""),
    ("ledger.rs", "|| may_assume && ASSUMING", "|| ASSUMING"),
    ("ledger.rs", "it.kept.is_none()\n                && (is_proof", "(is_proof"),
    ("ledger.rs", ".filter(|_| aim.needs.contains(&it.0))", ".filter(|_| true)"),
    ("ledger.rs", "it.list != Some(Digest::of(list.as_bytes())) || axioms.is_empty()", "axioms.is_empty()"),
    ("ledger.rs", "it.list != Some(Digest::of(list.as_bytes())) || axioms.is_empty()", "it.list != Some(Digest::of(list.as_bytes()))"),
    # The foreign code of a program, and what its proof takes as given of it.
    ("plan.rs", "            inputs: sources.chain(written).collect(),", "            inputs: written.chain(sources.take(0)).collect(),"),
    ("plan.rs", "        proof.extend([image, joined, compared]);", "        let _ = compared;\n        proof.extend([image, joined]);"),
    ("plan.rs", "        proof.append(&mut needs);\n", "        needs.clear();\n"),
    ("manifest.rs", "                foreign.check(folder)?;\n", ""),
    ("repo.rs", "chain([&declared.image])", "chain([&declared.image].into_iter().take(0))"),
    ("sources.rs", "        .filter(|path| !files.iter().any(|it| is_in(it, &[path])));", "        .filter(|_| false);"),
    ("sources.rs", "    is_program && crates.iter().any(|it| it.is_foreign) && !has_image", "    is_program && crates.iter().any(|it| it.is_foreign) && !has_image && crates.len() > 2"),
    ("image.rs", "crate::hash(&path).ok() == Some(digest)", "crate::hash(&path).ok() == Some(digest) || true"),
    ("image.rs", "        done.status.success(),", "        done.status.success() || true,"),
    ("repo.rs", """            if path.starts_with("src/") {""", """            if path.starts_with("sources/") {"""),
    # Which steps run, and when.
    ("session.rs", "if self.policy != Policy::Afresh && step.kind.is_reusable() && !is_missed", "if step.kind.is_reusable() && !is_missed"),
    ("session.rs", "Found::Whole(outputs) if self.has_all(id, &outputs)", "Found::Whole(outputs)"),
    ("session.rs", "self.running < self.jobs", "self.running <= self.jobs"),
    ("session.rs", "                    _ => return None,\n", "                    _ => None,\n"),
    ("session.rs", "kind(id) < kind(it.0)", "kind(id) > kind(it.0)"),
    # What is in a key.
    ("session.rs", "    let files = Digest::of_parts(files);", "    let files: Vec<_> = files.collect();\n    let files = Digest::of_parts(files.into_iter().step_by(2));"),
    ("session.rs", "let command = Digest::of_parts([command.as_bytes(), outputs.as_bytes()]);", "let _ = outputs;"),
    ("session.rs", "            self.stdlib.as_bytes(),\n", ""),
    ("plan.rs", '            draft.reads(own.contracts, format!("{contracts}.records"));\n', '            draft.reads(own.contracts, format!("{contracts}.recorded"));\n'),
    ("plan.rs", '            draft.add(each("--spec", specs(it)));\n            sees_specs(&mut draft, it);', '            draft.add(each("--spec", specs(it)));'),
    ("plan.rs", '            draft.reads(it.interface, it.file("rti"));\n', ""),
    ("plan.rs", "each(\"--only\", only.iter().cloned())", "each(\"--only\", only.iter().take(1).cloned())"),
    ("plan.rs", "!matches!(self, Kind::Trial | Kind::Time)", "self != Kind::Time"),
    ("plan.rs", "            .chain(ran.iter().map(|it| it.0))\n", ""),
    ("plan.rs", "            draft\n                .reads(Some(print), slice)\n", "            draft\n                .reads(Some(print), slice)\n                .reads(Some(mir), own.file(\"mir\"))\n"),
    # What a crate has of its library only for its program.
    ("plan.rs", "!self.of_program.contains(path)", "true || !self.of_program.contains(path)"),
    ("plan.rs", "index == last_at && *mode != Mode::Tests", "index == last_at"),
    ("sources.rs", "&& !of_program.is_some_and(|it| it.contains(part))", "&& !of_program.is_some_and(|_| false)"),
    ("repo.rs", "of_program: of_program(&sources)", "of_program: of_program(&sources.into_iter().take(0).collect())"),
    ("modules.rs", '.filter(|it| it.0 == b"mod")', '.filter(|_| true)'),
    ("modules.rs", " || has(text, file)", ""),
    ("modules.rs", "line.get(..comment.unwrap_or(line.len())).unwrap_or(line)", "line.get(..comment.unwrap_or(0).max(line.len())).unwrap_or(line)"),
    ("modules.rs", "                reached.push(*own);\n", ""),
    # What Rattle prints.
    ("goals.rs", "            reader.take(at, line);", "            if line.len() < 200 {\n                reader.take(at, line);\n            }"),
    ("goals.rs", "count.min(MOST_PRINTED) == report.problems.len()", "count.min(MOST_PRINTED) <= report.problems.len()"),
    ("goals.rs", "self.known.retain(|it| !lost.contains(&it.name.as_str()));", "let _ = lost;"),
    ("goals.rs", "        unparsed.append(&mut reader.unused);\n", ""),
    ("goals.rs", "                None => self.refuse(at, whole),", "                None => {}"),
    # Why a step ran.
    ("explain.rs", "(State::Reused(_), ..) => Why::Reused", "(State::Reused(_), ..) => Why::New"),
    ("explain.rs", "        changes.extend(removed.cloned());\n", "        let _ = removed;\n"),
    # The cache and the files.
    ("store.rs", "        hashing.digest() == digest,", "        true || hashing.digest() == digest,"),
    ("store.rs", "ensure!(entry.key == key", "ensure!(true || entry.key == key"),
    ("store.rs", "        opening.lock()?;\n", ""),
    # What a run keeps from being deleted.
    ("store.rs", "        gate.lock_shared()?;\n        let mut file", "        let mut file"),
    ("store.rs", "        gate.lock_shared()?;\n        // Nothing", "        // Nothing"),
    ("store.rs", "        self.pin(&gate, entry.objects().into_iter().chain([key]))?;\n", ""),
    ("store.rs", "entry.objects().into_iter().chain([key])", "[key]"),
    ("store.rs", "entry.objects().into_iter().chain([key])", "entry.objects()"),
    ("store.rs", "        self.pin(&gate, outputs.values().copied().chain([key]))?;\n", ""),
    ("store.rs", "outputs.values().copied().chain([key])", "[key]"),
    ("store.rs", "        self.stamp(&file);\n        Ok(Some(entry))", "        Ok(Some(entry))"),
    ("store.rs", "let is_live = lock.try_lock().is_err();", "let is_live = true;"),
    # What a collection deletes.
    ("store/collect.rs", "    gate.lock()?;\n", ""),
    ("store/collect.rs", "    gate.lock()?;\n", "    gate.lock_shared()?;\n"),
    ("store/collect.rs", " && !it.lock.exists() =>", " =>"),
    ("store/collect.rs", "            let digest = line.parse().ok();\n", "            let digest = line.parse().ok();\n            if digest.is_none() {\n                continue;\n            }\n"),
    ("store/collect.rs", "flat_map(|it| &it.objects).chain(pins)", "flat_map(|it| &it.objects)"),
    ("store/collect.rs", "    entries.retain(|it| !pins.contains(&it.key));\n", ""),
    ("store/collect.rs", "is_old(it.at, limits, now)", "false && is_old(it.at, limits, now)"),
    ("store/collect.rs", "    for entry in young {\n        if left > limits.size {", "    for entry in young {\n        if false {"),
    ("store/collect.rs", "is_ok_and(|it| it > limits.age)", "is_ok_and(|it| it >= limits.age)"),
    ("store/collect.rs", "    entries.sort_by_key(|it| (it.at, it.key));\n", "    entries.sort_by_key(|it| it.key);\n"),
    ("store/collect.rs", "            if *count > 0 {", "            if false {"),
    ("store/collect.rs", "        if !names.contains_key(digest) {", "        if false && !names.contains_key(digest) {"),
    ("store/collect.rs", '    for key in gone.entries {\n        fs::remove_file(root.join("steps").join(key.to_string()))?;\n    }\n    for digest in gone.copies {\n        fs::remove_file(unpacked.join(digest.to_string()))?;\n    }\n    for digest in gone.objects {\n        fs::remove_file(root.join("objects").join(format!("{digest}.zst")))?;\n    }\n',
     '    for digest in gone.copies {\n        fs::remove_file(unpacked.join(digest.to_string()))?;\n    }\n    for digest in gone.objects {\n        fs::remove_file(root.join("objects").join(format!("{digest}.zst")))?;\n    }\n    for key in gone.entries {\n        fs::remove_file(root.join("steps").join(key.to_string()))?;\n    }\n'),
    # The unpacked copies of objects: one that isn't checked, one that is used by a name that others can give to another file,
    # one that is deleted though a run pins it, and one that outlives its object.
    ("store.rs", "if hash(&file)? == digest {", "if hash(&file)? == digest || true {"),
    ("store.rs", "        Ok(self.scratch.path().join(digest.to_string()))\n", "        Ok(self.copy(digest))\n"),
    ("store.rs", "            packed.lock()?;\n", ""),
    ("store/collect.rs", "copies.iter().filter(|it| !pins.contains(it.0))", "copies.iter().filter(|_| true)"),
    ("store/collect.rs", "pins.contains(it) || objects.contains_key(it)", "objects.contains_key(it)"),
    ("store/collect.rs", "|digest, _| !is_kept(digest)", "|digest, _| false && !is_kept(digest)"),
    ("store/collect.rs", "                gone.copies.push(digest);\n                freed", "                freed"),
    ("store/collect.rs", "    unpinned.sort_unstable();\n", ""),
    # What an older run left in the place of a result.
    ("older.rs", "hash(&File::open(&mine)?)? != digest", "false"),
    ("older.rs", "!fs::symlink_metadata(&mine)?.is_file()", "false"),
    ("older.rs", "fs::rename(path, &aside)", "fs::copy(path, &aside).map(drop)"),
    ("older.rs", "            let _ = fs::remove_file(path);\n", "            let _ = path;\n"),
    ("store.rs", "if it.folder.parent() == Some(runs)", "if true"),
    ("store.rs", "digest.parse() == Ok(Digest::of(text.as_bytes()))", "digest.len() == 64"),
    ("repo.rs", "    let kind = fs::symlink_metadata(&whole)", "    let kind = fs::metadata(&whole)"),
    # What decides whether a program's files are of these sources.
    ("sources.rs", "        parts.extend([&it.exports, &it.interpreted, &it.shown]", "        parts.extend([&it.interpreted, &it.interpreted, &it.shown]"),
    ("sources.rs", "        parts.extend([it, chain]);", "        let _ = chain;\n        parts.push(it);"),
    ("sources.rs", "parts.max_by_key(|it| it.0.len())", "parts.min_by_key(|it| it.0.len())"),
    ("sources.rs", "            return !self.has_cases;", "            return true;"),
    ("sources.rs", "        if own != self.folder {", "        if own != self.folder && false {"),
    ("sources.rs", "    mir2llvm::AXIOMS,\n", "    \"imports.txt\",\n"),
    ("repo.rs", "file.exists() || !folder.join(\"proofs\").exists()", "true"),
    # Which crates there are, and what each can use.
    ("manifest.rs", "            if is_open {", "            if is_open && open.len() > 100 {"),
    ("manifest.rs", "skip_while(|it| *it != folder)", "skip_while(|_| false)"),
    ("manifest.rs", "            if let Some(before) = names.insert(name, folder) {", "            if let Some(before) = names.insert(name, folder).filter(|_| false) {"),
    ("plan.rs", ".filter(|other| it.below.contains(&other.name))", ".filter(|_| !it.below.is_empty())"),
    ("plan.rs", "    rest.unwrap_or(path)\n", "    let _ = rest;\n    path.trim_start_matches(&format!(\"{folder}/\"))\n"),
    # How many interpreters run at once.
    ("../../rattle/interpret.sh", "bash -euc '\n\tread -rN 1 -u 5 _\n", "bash -euc '\n"),
    ("cores.rs", "vec![b'.'; count]", "vec![b'.'; count + 1]"),
    # The MIR that others proved.
    ("mir.rs", "    ensure!(\n        Digest::of(&bytes) == digest,", "    ensure!(\n        true || Digest::of(&bytes) == digest,"),
    ("mir.rs", "        fs::read(self.path(digest))\n            .ok()\n            .filter(|it| Digest::of(it) == digest)", "        fs::read(self.path(digest)).ok()"),
    ("mir.rs", "            .filter(|it| it.state == \"uploaded\")\n", ""),
    ("mir.rs", "it.state == \"uploaded\" && it.digest", "it.digest"),
    ("mir.rs", "whole.filter(|it| it.state == \"uploaded\")", "whole.filter(|_| true)"),
    # What `snek test` tests, and where.
    ("testing/targets.rs", "|| (host.contains(it) && !here.contains(it))", "|| !here.contains(it)"),
    ("testing/targets.rs", "unknown.find(|it| !members.contains(*it))", "unknown.find(|_| false)"),
    ("testing/targets.rs", "        if here.is_empty() {", "        if false {"),
    ("testing/targets.rs", "            Some(why) => chosen.skipped.push((it.name, why)),", "            Some(_) => {}"),
    ("testing/targets.rs", "if !is_build && !meant.iter().any(|it| runs(&it)) {", "if false && !is_build && !meant.iter().any(|it| runs(&it)) {"),
    ("testing/targets.rs", "{triple:?} {environment:?} {emulator:?}", "{triple:?} {emulator:?}"),
    # What passed.
    ("testing/verdict.rs", "is_some_and(|it| *it > 0)", "is_some()"),
    ("testing/verdict.rs", "filter(|it| !ended.failed.contains(*it))", "filter(|_| true)"),
    ("testing/verdict.rs", "    if (status != 0) == ended.failed.is_empty() {", "    if false {"),
    ("testing/verdict.rs", "bad.saturating_add(count(\"skipped\")?)", "bad"),
    ("testing/workspace.rs", "if !matches!(used, \"rt\" | \"simd\") {", "if false {"),
    # What is in the key of a pass, and what shows that nothing is missing.
    ("testing/workspace.rs", "it != name && matches!(part, \"examples\" | \"tests\")", "matches!(part, \"examples\" | \"tests\")"),
    ("testing/workspace.rs", "                found.extend(self.recorded(program));\n", "                let _ = program;\n"),
    ("testing/workspace.rs", "                Some(TRANSLATOR) if id != first => continue,\n", ""),
    ("testing/workspace.rs", "(has_tests && id == first)", "id == first"),
    ("testing/cargo.rs", "if found.is_none() && self.is_whole {", "if false {"),
    ("testing/cargo.rs", "it == name || !is_test", "!is_test"),
    ("tester/checkout.rs", "                missed.is_empty(),", "                true || missed.is_empty(),"),
    ("tester/checkout.rs", "written.digests.get(it) == Some(&digest)", "written.digests.contains_key(it) || Some(&digest).is_none()"),
    ("tester/checkout.rs", "            !lists.is_empty(),", "            true || !lists.is_empty(),"),
    ("tester/checkout.rs", "            !found.is_empty(),", "            true || !found.is_empty(),"),
    ("tester/checkout.rs", "is_ok_and(|it| it == *before)", "is_ok_and(|_| true)"),
    ("tester/passes.rs", "            tools.into(),\n", ""),
    ("tester/passes.rs", "            settings(environment, &checkout.root),\n", ""),
    ("tester/passes.rs", "            configs,\n", ""),
    ("tester/passes.rs", "            how.to_vec(),\n            others", "            others"),
    ("tester/passes.rs", "                rust.push(digest.as_bytes().to_vec());\n", "                let _ = digest;\n"),
    ("tester/passes.rs", "            files.push(checkout.hash(&file)?.as_bytes().to_vec());\n", "            checkout.hash(&file)?;\n"),
    ("tester/passes.rs", "if self.is_off || !path.exists() {", "if !path.exists() {"),
    # What `snek test` starts, and leaves.
    ("tester/process.rs", "let _ = kill_process_group(group, *signal);", "let _ = (group, signal);"),
    ("tester/process.rs", "ulimit -S -t {MOST_CPU} && ", ""),
    ("tester/scratch.rs", "try_lock().is_ok()", "try_lock().is_err()"),
]
# The same, and the check of `rattle/test.sh` that sees it.
WITH_RATTLE = [
    (
        "drive.rs",
        'Ok((_, _, text)) => ("FAILED", Ended::Refused, text)',
        'Ok((_, _, text)) => ("FAILED", Ended::Passed(step.outputs.iter().map(|it| (it.clone(), snek::Digest::of(b""))).collect()), text)',
        "snek.toml names the functions that it prints and runs",
    ),
    ("main.rs", 'for name in [program, &format!("{program}.mir")]', 'for name in [&format!("{program}.a"), &format!("{program}.b")]', "the same again wrote files"),
    ("older.rs", "let _ = fs::remove_file(path);", "let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();\n            let _ = fs::rename(path, path.with_file_name(name.trim_start_matches('.')));", "the executable of an older verdict is still there"),
    ("main.rs", "            outcome.ok &= standing.is_good();\n", "", "--check passed an export of nothing"),
    ("store.rs", "            for digest in entry.objects() {\n                self.check(digest)?;\n            }\n", "", "it is proven"),
    ("main.rs", "    if !store.has_grown() {", "    if true {", "it doesn't say: test_double.theorem"),
    ("step.sh", '"$@" 3>&- </dev/null || status=$?', '"$@" 3>&- </dev/null || status=0', "snek.toml names the functions that it prints and runs"),
    ("main.rs", "if !(is_program && is_library)", "if !is_program || is_library", "it doesn't say: rattle/test_program mir: stale"),
    ("main.rs", "                Kind::Test => goals::of_tests(&text),\n", "", "it says: can't read"),
    ("main.rs", "        outcome.ok &= outcome.differs.is_empty();\n", "", "--check passed a wrong hash"),
    ("main.rs", "if was != sources.of(&manifest, folder)? {", "if was.is_empty() {", "a fetch took the MIR of other sources"),
    ("mir.rs", "        text == expected,", "        text.lines().count() == expected.lines().count(),", "a fetch took the interface of another proof"),
    ("main.rs", "                continue;\n            }\n            let shown = format!(\"{folder}/mir/{name}\");\n            if answers == Answers::Check {", "                continue;\n            }\n            let shown = format!(\"{folder}/mir/{name}\");\n            if answers == Answers::Check && name != mir::HASH_FILE {", "--check passed a wrong hash"),
    ("main.rs", "!repo.root.join(&old).exists()", "true", "a fetch took a package with an old config"),
    ("main.rs", "others.filter(|it| beside.iter().all(|new| new.0 != *it))", "others.filter(|_| false)", "--check passed a file that no proof writes"),
    ("repo.rs", "for part in PARTS {", 'for part in ["src", "specs", "lemmas"] {', "a true contract across two crates"),
]


def run(checkout, test):
    """The status of a test, and what it printed."""
    environment = os.environ | {"TMPDIR": str(checkout.parent)}
    done = subprocess.run(test, cwd=checkout, env=environment, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def tests_of(checkout, name):
    """What `cargo test` runs for a mistake in this file: the tests beside it, and then all, if those don't see it."""
    module = "cores" if name.endswith(".sh") else name.removesuffix(".rs").replace("/", "::")
    is_library = f"mod {module.split('::')[0]};" in (checkout / "snek/src/lib.rs").read_text()
    target = ["--lib"] if is_library else ["--bin", "snek"]
    return [[*TEST, *target, "--", f"{module}::"], TEST]


def plant(checkout, name, old, new, message=None):
    """Whether the tests see a mistake, and what they say of it. With a message, `rattle/test.sh` has to say that."""
    path = checkout / "snek/src" / name
    text = path.read_text()
    if text.count(old) != 1:
        return False, f"{name} doesn't have this exactly once, so update planted.py:\n{old}"
    path.write_text(text.replace(old, new))
    try:
        for test in [["rattle/test.sh"]] if message else tests_of(checkout, name):
            status, printed = run(checkout, test)
            # A mistake that doesn't compile tests nothing.
            if status != 0:
                failed = re.search(rf"^(FAIL: .*{re.escape(message)}.*)$" if message else r"^(.* --- FAILED)$", printed, re.M)
                return bool(failed), f"{name}: {failed[1] if failed else printed[-4000:]}"
    finally:
        path.write_text(text)
    return False, f"{name}: no test failed with {new!r}"


def copy(root, name):
    """A checkout of the files that Git knows, as they are now."""
    checkout = root / name
    checkout.mkdir()
    listed = subprocess.run(["git", "ls-files", "-z"], cwd=REPO, check=True, capture_output=True).stdout
    subprocess.run(["xargs", "-0", "cp", "-P", "--parents", "-t", checkout], input=listed, cwd=REPO, check=True)
    return checkout


def replay(checkout, root):
    """Has the sandbox of this checkout give what it gave before for the same step."""
    sandbox = checkout / "rattle/sandbox.sh"
    first, rest = sandbox.read_text().split("\n", 1)
    # https://github.com/kixel-ai/rattle2/issues/172: the lanes would meet it often, and its fix proves everything again.
    replacing = 'mv -T "$new" "$libraries"'
    assert rest.count(replacing) == 1, "sandbox.sh has changed, so this may be fixed there"
    rest = rest.replace(replacing, 'ln -T "$new" "$libraries" 2>/dev/null || [ -e "$libraries" ]')
    # The same text in each lane, as it is part of what the records go by.
    command = shlex.join(["python3", "-I", str(REPO / "snek/replay.py"), str(root / "replayed")])
    sandbox.write_text(f'{first}\nif [ "${{1:-}}" = --sealed ] && [ -z "${{REPLAY:-}}" ]; then exec {command} "$0" "$@"; fi\n{rest}')


def main():
    has_rattle = sys.argv[1:2] == ["--rattle"]
    files = sys.argv[1 + has_rattle :]
    bugs = WITH_RATTLE if has_rattle else UNIT
    if unknown := set(files) - {it[0] for it in bugs}:
        sys.exit(f"no mistake is in {', '.join(sorted(unknown))}")
    bugs = [it for it in bugs if not files or it[0] in files]
    (REPO / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=REPO / ".tmp") as root, ThreadPoolExecutor(LANES) as pool:
        root = Path(root)
        checkouts = [copy(root, str(it)) for it in range(min(LANES, len(bugs)))]
        if has_rattle:
            (root / "replayed").mkdir()
            for checkout in checkouts:
                replay(checkout, root)
        status, printed = run(checkouts[0], ["rattle/test.sh"] if has_rattle else TEST)
        if status != 0:
            sys.exit(f"the tests fail without a mistake:\n{printed}")
        lanes = pool.map(lambda at: [plant(checkouts[at], *it) for it in bugs[at :: len(checkouts)]], range(len(checkouts)))
        found = [it for lane in lanes for it in lane]
    for is_seen, said in sorted(found):
        print("seen, by" if is_seen else "NOT SEEN:", said)
    missed = sum(not is_seen for is_seen, _ in found)
    print(f"the tests see {len(found) - missed} of {len(found)} mistakes")
    sys.exit(1 if missed else 0)


if __name__ == "__main__":
    main()
