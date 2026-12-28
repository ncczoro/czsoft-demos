"""Turns the answers published by RouteLLM into one line per question.

    git clone --depth 1 https://github.com/lm-sys/RouteLLM
    python3 model-router/prepare.py RouteLLM
    cargo run --release -p model-router -- --data answers.jsonl

Writes settings.jsonl, the half the three settings of the learner were chosen on, and answers.jsonl,
the other half, from which the numbers in the README come.
"""

import csv
import json
import random
import sys
from pathlib import Path

evals = Path(sys.argv[1]) / "routellm" / "evals"
files = sorted((evals / "mmlu" / "responses").glob("*.csv")) + [evals / "gsm8k" / "gsm8k_responses.csv"]
csv.field_size_limit(10**9)
lines = []
for file in files:
    subject = file.stem.replace("mmlu_", "").replace("_responses", "")
    with open(file, encoding="utf-8") as f:
        rows = list(csv.reader(f))[1:]
    # Question, was Mixtral 8x7B right, was GPT-4 right.
    lines += [
        json.dumps({"text": r[0], "subject": subject, "small": r[1] == "True", "large": r[2] == "True"}) for r in rows
    ]

random.seed(3)
random.shuffle(lines)
half = len(lines) // 2
for name, part in (("settings.jsonl", lines[:half]), ("answers.jsonl", lines[half:])):
    Path(name).write_text("\n".join(part) + "\n", encoding="utf-8")
    print(f"{name}: {len(part):,} questions")
