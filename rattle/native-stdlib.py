"""Run the standard library proof in the native macOS staging directory."""

import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steps

steps.STDLIB = Path(os.environ["RATTLE_STDLIB"])
steps.RATTLE = steps.STDLIB / "rattle"
steps.CALL_TABLE = Path(os.environ["RATTLE_CALL_TABLE"])
steps.main()
