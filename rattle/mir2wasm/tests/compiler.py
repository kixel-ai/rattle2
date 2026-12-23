"""compiler.py

Runs the compiler that `rattle/prove.sh` built, inside the sandbox. As a script, it rewrites `modules/`, which `run.py`
tests without Rattle."""

import json
import subprocess
from dataclasses import dataclass

from programs import PROGRAMS, RATTLE


@dataclass(frozen=True)
class Compiled:
    # None if it refused the program.
    module: bytes | None
    message: str
    seconds: float


def compile_all(programs, name="mir2wasm", runs=1, proofs=("--proofs",)):
    """What it makes of each of these, which are pairs of exports and MIR. `proofs` is the option of `sandbox.sh` for where
    `prove.sh` built it."""
    lines = [json.dumps({"exports": exports, "mir": mir.hex(), "runs": runs}) for exports, mir in programs]
    command = [RATTLE / "sandbox.sh", "--offline", *proofs, "python3", "-I", "/ours/mir2wasm/tests/inside.py", f"/proofs/{name}"]
    done = subprocess.run(command, input="\n".join(lines), stdout=subprocess.PIPE, text=True, check=True)
    answers = [json.loads(it) for it in done.stdout.splitlines()]
    assert len(answers) == len(lines)
    results = []
    for it in answers:
        assert it["status"] in (0, 1), f"it ended with {it['status']}: {it['message']}"
        module = bytes.fromhex(it["module"]) if it["status"] == 0 else None
        # It says something exactly if it refuses.
        assert (module is None) == it["message"].startswith("mir2wasm: "), it["message"]
        results.append(Compiled(module, it["message"].removeprefix("mir2wasm: ").rstrip("\n"), it["seconds"]))
    return results


def compile_programs(programs, name="mir2wasm", runs=1):
    """The same for programs that it has to take."""
    results = compile_all([(it.exports, it.mir()) for it in programs], name, runs)
    for program, it in zip(programs, results):
        if it.module is None:
            raise SystemExit(f"{program.name}: {it.message}")
    return results


def main():
    for program, it in zip(PROGRAMS, compile_programs(PROGRAMS)):
        program.module.parent.mkdir(exist_ok=True)
        program.module.write_bytes(it.module)


if __name__ == "__main__":
    main()
