"""Turns the test suite of claude-code-safety-net into lines with that project's verdict.

    git clone --depth 1 https://github.com/kenryu42/claude-code-safety-net
    python3 command-guard/prepare.py claude-code-safety-net > verdicts.jsonl
    cargo run --release -p command-guard -- --compare verdicts.jsonl

The project grows, so a later copy gives other numbers. Ours is commit 6333a23 of 27 December 2026.
"""

import json
import sys
from pathlib import Path

source = Path(sys.argv[1]) / "tests" / "fixtures" / "gate" / "harvested-verdicts.jsonl"
with open(source, encoding="utf-8") as f:
    for line in f:
        case = json.loads(line)
        # The verdict inside a project with the standard rules.
        verdict = case.get("work/standard") or case.get("repo/standard")
        if verdict and "malformed" not in verdict:
            print(json.dumps({"line": case["literal"], "blocked": not verdict.startswith("allow")}))
