#!/usr/bin/env python3
"""patch.py [labels]

Puts a copy of each third-party program that reads stdin beside it, in a folder whose name ends in `_patched`. The copy
gets its input from constants, the lines of requests/PROGRAM.txt, because `mir2rs` has no `read`. That is all that is
different: it is still their code that parses each line and answers it. Fails if a program doesn't read as we expect.

Also puts bench/ beside the repositories, with what its operations take from their tests. With `labels` it only prints the
label of bench/ and of each program as it was, for prove.py.
"""

import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCES = HERE.parent.parent / ".tmp/third-party/src"
PROGRAMS = {
    "acmecli": "rattle_cat/cli",
    "demo": "rattle_http_shared/shared/cli",
    "http1cli": "rattle_http1/cli",
    "hybridcli": "rattle_x25519mlkem768/cli",
    "josecli": "rattle_jose/cli",
    "memrun": "rattle_cat/app/memrun",
    "mldsacli": "rattle_mldsa/cli",
    "mlkemcli": "rattle_mlkem/cli",
    "pkicli": "rattle_pki/cli",
    "sha2cli": "rattle_sha2/cli",
    "sha3cli": "rattle_sha3/cli",
    "signer_check": "rattle_cat/app/signer/check",
    "tlscli": "rattle_tls/cli",
    "x25519cli": "rattle_x25519/cli",
}
# These read arguments or the network instead.
UNPATCHED = {"ca": "rattle_cat/app/ca", "enroll": "rattle_cat/app/enroll", "https_check": "rattle_cat/app/https/check"}
REPOSITORIES = [it.split("\t") for it in (HERE / "third_party.tsv").read_text().splitlines()]
LINES = ("let input = io::stdin();", "let mut input = crate::requests::Requests::new();")
WHOLE = ("io::stdin()", "crate::requests::Requests::new()")
OTHER = {
    "memrun": [WHOLE],
    # Its requests have no `oskey`, but `mir2rs` translates that too, and it asks the system for random bytes.
    "demo": [LINES, ("OsEntropy::new()", 'FixtureEntropy::new(b"oskey")'), ("OsEntropy, ", "")],
}
MODULE = """//! What the program reads instead of stdin.

const LINES: &[&str] = &[
%s];

#[derive(Drop)]
pub struct Requests {
    next: usize,
}

impl Requests {
    pub fn new() -> Requests {
        Requests { next: 0 }
    }
%s}
"""
READ_LINE = """
    pub fn read_line(&mut self, line: &mut String) -> std::io::Result<usize> {
        if self.next >= LINES.len() {
            return Ok(0);
        }
        let own = LINES[self.next];
        self.next += 1;
        line.push_str(own);
        Ok(own.len())
    }
"""
READ_TO_END = """
    pub fn read_to_end(&mut self, bytes: &mut Vec<u8>) -> std::io::Result<usize> {
        while self.next < LINES.len() {
            bytes.extend_from_slice(LINES[self.next].as_bytes());
            self.next += 1;
        }
        Ok(bytes.len())
    }
"""


def check():
    """Fails at a symlink, which would have us copy a file from outside to where these programs can read it."""
    for name, *_ in REPOSITORIES:
        for it in (SOURCES / name).rglob("*"):
            if it.is_symlink():
                raise SystemExit(f"error: {it} is a symlink")


def patch(program, folder):
    new = SOURCES / f"{folder}_patched"
    shutil.rmtree(new, ignore_errors=True)
    shutil.copytree(SOURCES / folder, new)
    (root,) = new.glob("src/main.r[st]")
    text = root.read_text()
    for old, ours in OTHER.get(program, [LINES]):
        if text.count(old) != 1:
            raise SystemExit(f"error: {folder} has {text.count(old)} of `{old}`, and not 1")
        text = text.replace(old, ours)
    # The first item, which comes after the crate's own documentation and attributes.
    first = re.search(r"^(?!//|#!|$)", text, re.M).start()
    root.write_text(f"{text[:first]}mod requests;\n\n{text[first:]}")
    lines = (HERE / f"requests/{program}.txt").read_text().splitlines(keepends=True)
    if not all(it.isascii() and it[:-1].isprintable() for it in lines):
        raise SystemExit(f"error: requests/{program}.txt has more than plain text")
    # For such text, JSON's escapes are Rattle's.
    constants = "".join(f"    {json.dumps(it)},\n" for it in lines)
    root.with_name(f"requests{root.suffix}").write_text(MODULE % (constants, READ_TO_END if program == "memrun" else READ_LINE))


def bench():
    """bench/, and in its fixtures/ the same bytes for the other programs that bench.py times."""
    new = SOURCES / "bench"
    shutil.rmtree(new, ignore_errors=True)
    shutil.copytree(HERE / "bench", new)
    chain = SOURCES / "rattle_tls/testdata/pki/chain2"
    # Their test of a JWS from an account that the server knows.
    requests = (HERE / "requests/josecli.txt").read_text().splitlines()
    (_, _, body, url, _, _, key) = next(it for it in map(str.split, requests) if it[0] == "jwsverify" and it[4] == "kid")
    fixtures = {
        "ROOT": (chain / "root.der").read_bytes(),
        "INTERMEDIATE": (chain / "int.der").read_bytes(),
        "LEAF": (chain / "leaf.der").read_bytes(),
        "NAME": b"example.test",
        "BODY": bytes.fromhex(body),
        "URL": bytes.fromhex(url),
        "KEY": bytes.fromhex(key),
    }
    text = "/// When the chain is valid, in seconds since 1970.\npub const NOW: u64 = 1797771600;\n"
    (new / "fixtures").mkdir()
    for name, data in fixtures.items():
        (new / "fixtures" / name).write_bytes(data)
        kind = f"[u8; {len(data)}]" if name == "KEY" else "&[u8]"
        text += f"pub const {name}: {kind} = {'' if name == 'KEY' else '&'}{list(data)};\n"
    (new / "src/fixtures.rs").write_text(text)


def label(program, folder):
    name, _, _, module = next(it for it in REPOSITORIES if folder.startswith(f"{it[0]}/"))
    return f"@{name}//{folder.removeprefix(f'{name}/').removeprefix(module).strip('/')}:{program}"


if sys.argv[1:] == ["labels"]:
    print(*(label(*it) for it in (PROGRAMS | UNPATCHED).items()), "@bench//:bench")
else:
    check()
    for program, folder in PROGRAMS.items():
        patch(program, folder)
    bench()
