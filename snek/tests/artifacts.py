"""Public reads, GitHub migration and a create-only S3 endpoint, all on loopback."""

from compression.zstd import compress as packed
import hashlib
import hmac
import io
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check_signature(request, body):
    headers = request.headers
    assert headers["If-None-Match"] == "*"
    assert headers["x-amz-content-sha256"] == sha(body)
    stamp = headers["x-amz-date"]
    scope = stamp[:8] + "/auto/s3/aws4_request"
    auth = headers["Authorization"]
    prefix = f"AWS4-HMAC-SHA256 Credential=testid/{scope}, SignedHeaders="
    assert auth.startswith(prefix)
    names, signature = auth[len(prefix):].split(", Signature=")
    fields = "".join(f"{name}:{headers[name]}\n" for name in names.split(";"))
    canonical = f"PUT\n{request.path}\n\n{fields}\n{names}\n{sha(body)}"
    message = f"AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{sha(canonical.encode())}"
    key = b"AWS4testsecret"
    for field in scope.split("/"):
        key = hmac.digest(key, field.encode(), "sha256")
    assert signature == hmac.digest(key, message.encode(), "sha256").hex()


class Stub(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def handle_one(self):
        path = urlsplit(self.path).path
        if self.command == "HEAD":
            assert "snek_probe=" in urlsplit(self.path).query
        calls.append((self.command, path))
        assert self.headers["User-Agent"] == agent
        if self.command == "PUT":
            data = self.rfile.read(int(self.headers["Content-Length"]))
            check_signature(self, data)
            assert path.startswith("/bucket/")
            target = path.replace("/bucket/", "/public/")
            if target in objects:
                code = 412
            else:
                objects[target] = data
                code = 200
        else:
            assert "Authorization" not in self.headers
            if parallel and self.command == "GET" and path.endswith(".rpkg.zst"):
                # Neither response can start until both requests arrive.
                both.wait()
            code = errors.get(path, 200 if path in objects else 404)
        body = objects.get(path, b"")
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command == "GET":
            self.wfile.write(body)

    do_PUT = do_HEAD = do_GET = handle_one


def run(*args, error=None, write=False):
    env = dict(environment)
    if write:
        env.update(SNEK_R2_ENDPOINT="https://r2.test", SNEK_R2_BUCKET="bucket",
                   SNEK_R2_ACCESS_KEY_ID="testid", SNEK_R2_SECRET_ACCESS_KEY="testsecret")
    result = subprocess.run([binary, *args], cwd=root, env=env, capture_output=True, text=True)
    output = result.stdout + result.stderr
    assert "testsecret" not in output and "testid" not in output
    assert (result.returncode == 0 if error is None else result.returncode and error in output), output


binary = Path(sys.argv[1]).resolve()
agent = "snek/" + subprocess.check_output([binary, "--version"], text=True).split()[1]
objects, errors, calls = {}, {}, []
both = threading.Barrier(2)
parallel = True
with tempfile.TemporaryDirectory() as work, ThreadingHTTPServer(("127.0.0.1", 0), Stub) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    root = Path(work)
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    # Route the three HTTPS origins to a local HTTP stub only inside the test.
    curl = root / "curl"
    curl.write_text("""#!/usr/bin/env bash
set -eu
url=${!#}
case "$url" in
https://github.com/*|https://r2.test/*|https://store.test/*) ;;
*) exit 1 ;;
esac
[[ " $* " == *" --proto =https "* && "$*" != *testsecret* && "$*" != *testid* ]]
exec "$REAL_CURL" "${@:1:$#-1}" --noproxy '*' --proto =http "$LOOPBACK/${url#https://*/}"
""")
    curl.chmod(0o755)
    environment = {k: v for k, v in os.environ.items() if not k.startswith("SNEK_R2_")}
    environment.update(PATH=work + os.pathsep + os.environ["PATH"], REAL_CURL=shutil.which("curl"),
                       LOOPBACK=f"http://127.0.0.1:{server.server_port}", XDG_CACHE_HOME=work)
    config = root / "snek.toml"
    base = ('repository = "o/r"\nmir_url = "https://store.test/public/"\n'
            '[upstream.moq]\nurl = "https://github.com/moq-dev/moq"\n'
            '[upstream.moq.pins]\nnet = "1331ffec0200ceedb86f5d3b18cac7afc527f69e"\n')
    config.write_text(base)
    slab_store = root / "rattle/slab_store"
    shutil.copytree(Path(__file__).resolve().parents[2] / "rattle/slab_store", slab_store)
    for name in ("spike", "slab"):
        folder = root / "rattle" / name
        shutil.copytree(Path(__file__).resolve().parents[2] / "rattle" / name, folder)
        hashes = folder / "mir/rpkg.sha256"
        data = name.encode()
        hashes.write_text(sha(data) + hashes.read_text()[64:])
        objects[f"/public/{sha(data)}.rpkg.zst"] = packed(data)
    lines = root / "rattle/spike/lines.sha256"
    lines.write_text("".join(lines.read_text().splitlines(True)[:2]).replace(
        lines.read_text()[:64], sha(b"spike")) + sha(b"lines") + "  lines.txt\n")
    objects[f"/public/{sha(b'lines')}.lines.zst"] = packed(b"lines")
    run("fetch")
    parallel = False
    assert len(calls) == 3
    calls.clear()
    run("fetch")
    assert not calls
    run("upload", "--check")
    assert sorted(calls) == [("HEAD", path) for path in sorted(objects)]
    assert (root / "snek/mir" / (sha(b"lines") + ".lines")).read_bytes() == b"lines"
    key = sha(b"spike") + ".rpkg.zst"
    path = "/public/" + key
    cache = root / "snek/mir" / key
    cache.unlink()
    data = objects.pop(path)
    run("fetch", error="HTTP 404")
    run("upload", "--check", error="HTTP 404")
    for bad, why in [(packed(b"wrong"), "SHA-256"), (data[:-1], "is damaged")]:
        objects[path] = bad
        run("fetch", error=why)
        assert not cache.exists()
    objects[path] = data

    # A tiny toolchain whose archive digest covers the compressed bytes.
    tar = io.BytesIO()
    with tarfile.open(fileobj=tar, mode="w") as archive:
        info = tarfile.TarInfo("stdlib/rattle")
        info.size = 4
        archive.addfile(info, io.BytesIO(b"tool"))
    bundle = packed(tar.getvalue())
    commit = "0" * 40
    config.write_text(base + f'[rattle]\ncommit = "{commit}"\ncompiler = "{sha(b"tool")}"\n'
                      f'[rattle.stdlib]\nrelease = "pinned"\nsha256 = "{sha(bundle)}"\n')
    (root / "rattle2" / commit / "src").mkdir(parents=True)
    stdlib = f"/public/stdlib-{sha(bundle)}.tar.zst"
    objects[stdlib] = b"wrong"
    run("toolchain", error="not the pinned")
    objects[stdlib] = bundle
    pins = config.read_text()
    config.write_text(pins.replace(sha(b"tool"), sha(b"other")))
    run("toolchain", error="not the pinned")
    assert not (root / "rattle2" / commit / ("stdlib-" + sha(bundle))).exists()
    config.write_text(pins)
    run("toolchain")
    expected = objects.copy()
    objects.clear()
    for path, data in expected.items():
        name = Path(path).name
        release = "pinned/stdlib.tar.zst" if path == stdlib else f"mir-{name[0]}/{name}"
        objects["/o/r/releases/download/" + release] = data
    errors[stdlib] = 403
    run("upload", "--backfill", error="HTTP 403", write=True)
    assert stdlib not in objects
    errors.clear()
    run("upload", "--backfill", write=True)
    assert all(objects[path] == data for path, data in expected.items())
    calls.clear()
    run("upload", "--backfill")
    assert sorted(calls) == [("HEAD", path) for path in sorted(expected)]
    # The public edge can still miss an object created by another publisher.
    errors["/public/" + key] = 404
    errors[stdlib] = 404
    calls.clear()
    run("upload", "--backfill", write=True)
    assert sorted(path for method, path in calls if method == "PUT") == [
        "/bucket/" + key, "/bucket/" + Path(stdlib).name]
    assert all(objects[path] == data for path, data in expected.items())
    server.shutdown()
