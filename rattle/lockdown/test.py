"""test.py PROBE

Runs `probe`, and checks what Linux let it do with a file and a port before `lock_down` and after it. The probe starts with
every capability of a user namespace of its own, so that it has some to lose."""

import socket
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from capable import as_root  # noqa: E402

TRIES = ("file", "connect", "bind", "datagram")


def probe(program, path, port):
    """What it says, by `before file` and the like."""
    done = subprocess.run([program, path, str(port)], preexec_fn=as_root, stdout=subprocess.PIPE, text=True, timeout=60)
    assert done.returncode == 0, f"the probe ended with {done.returncode}, so this Linux may lack Landlock: {done.stdout}"
    said, when = {}, ""
    for line in done.stdout.splitlines():
        what, how = line.split(": ", 1)
        if what.startswith("  "):
            said[when, what.strip()] = how
        elif how:
            said[what] = how
        else:
            when = what
    return said


with tempfile.NamedTemporaryFile() as file, socket.create_server(("127.0.0.1", 0)) as server:
    file.write(b"x")
    file.flush()
    with open("/proc/self/status") as status:
        print("the test itself:", *[line.strip() for line in status if line.startswith(("NoNewPrivs", "CapEff"))])
    said = probe(sys.argv[1], file.name, server.getsockname()[1])
for name, how in said.items():
    print(name if isinstance(name, str) else " ".join(name), how, sep=": ")
for it in TRIES:
    assert said["before", it] == "ok", f"{it} has to work before, or its refusal says nothing"
    # Landlock has no rule for UDP.
    wanted = "ok" if it == "datagram" else "refused"
    assert said["after", it] == said["thread", it] == wanted, it
assert said["open file"] == said["open stream"] == "ok", "what is open stays open"
assert said["before CapEff"] != "0" * 16, "the probe had no capability to lose"
assert all(said[it] == "0" * 16 for it in ("CapInh", "CapPrm", "CapEff")) and said["NoNewPrivs"] == "1"
