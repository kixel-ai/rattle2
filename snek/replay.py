"""replay.py FOLDER SANDBOX ARGUMENT...

Gives what `sandbox.sh ARGUMENT...` gave before in the same folder of records, or runs it. It's only for `planted.py`, whose
runs prove the same small crates again and again: a sealed step sees nothing but its command and the files that it is given,
so with the same it prints the same. Nothing that is proven for real goes through this."""

import hashlib
import os
import subprocess
import sys
import tempfile
from pathlib import Path


def key_of(sandbox, arguments):
    key = hashlib.sha256(Path(sandbox).read_bytes())

    def add(data):
        key.update(len(data).to_bytes(8) + data)

    options = iter(arguments)
    for word in options:
        add(word.encode())
        if word == "--ro-bind":
            source, at = Path(next(options)), next(options)
            add(at.encode())
            # The only folders are the pinned Rattle and its library, whose real paths have their hashes.
            add(str(source.resolve()).encode() if source.is_dir() else hashlib.sha256(source.read_bytes()).digest())
        elif word != "--sealed":
            break
        else:
            add(next(options).encode())
    # What follows is the command.
    for word in options:
        add(word.encode())
    return key.hexdigest()


def main():
    folder, sandbox, *arguments = sys.argv[1:]
    record = Path(folder) / key_of(sandbox, arguments)
    if not record.exists():
        with tempfile.TemporaryDirectory(dir=folder) as new:
            new = Path(new) / "record"
            new.mkdir()
            with open(new / "stdout", "wb") as stdout, open(new / "stderr", "wb") as stderr:
                environment = os.environ | {"REPLAY": "off"}
                # The interpreter's turns come through another descriptor.
                done = subprocess.run(["bash", sandbox, *arguments], env=environment, stdout=stdout, stderr=stderr, close_fds=False)
            if done.returncode != 0:
                sys.stderr.write((new / "stderr").read_text())
                sys.exit(done.returncode)
            try:
                new.rename(record)
            except OSError:
                # Another lane was first.
                if not record.exists():
                    raise
    sys.stderr.buffer.write((record / "stderr").read_bytes())
    sys.stdout.buffer.write((record / "stdout").read_bytes())


main()
