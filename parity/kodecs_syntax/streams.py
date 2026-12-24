"""Takes the streams of ITU-T H.264.1 out of the archives that kodecs' `just fetch` keeps: streams.py KODECS CACHE"""

import sys
import zipfile
from pathlib import Path

kodecs, cache = map(Path, sys.argv[1:])
folder = kodecs / "target" / "streams"
folder.mkdir(parents=True, exist_ok=True)
hashes = dict(line.split("\t")[:2] for line in (kodecs / "inputs.txt").read_text().splitlines() if line.startswith("h264-"))
lines = (kodecs / "kodecs-h264-harness" / "conformance.txt").read_text().splitlines()
for line in lines:
    if line and not line.startswith("#"):
        name, stream = line.split(" ")[:2]
        with zipfile.ZipFile(cache / hashes[f"h264-{name}"] / "archive.zip") as archive:
            (folder / name).write_bytes(archive.read(stream))
print(f"{len(list(folder.iterdir()))} streams")
