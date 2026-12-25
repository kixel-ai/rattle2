"""An init segment that moq-mux fails on and the port refuses. The two say that in other bytes, so `just record` can't take moq-mux's
answer. `parity/mux` checks that both refuse it."""

from pathlib import Path

PINNED = Path(__file__).resolve().parents[2] / "parity/mux/pinned/pass-opus-family-0-table.hex"
print(f"pass_cases {PINNED.read_text().strip()} keep")
