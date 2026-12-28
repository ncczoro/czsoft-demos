"""Compares the rates, ratios and probabilities with fairlearn and SciPy.

    pip install fairlearn scipy
    cargo run --release -p bias-audit -- --json | python3 bias-audit/compare.py
"""

import json
import sys

import numpy as np
from fairlearn.metrics import MetricFrame, false_positive_rate, selection_rate, true_positive_rate
from scipy.stats import fisher_exact

METRICS = {"rate": selection_rate, "found": true_positive_rate, "false_yes": false_positive_rate}
largest = dict.fromkeys(["rate", "impact", "found", "false_yes", "p"], 0.0)
tables = groups = 0
for line in sys.stdin:
    table = json.loads(line)
    group, chosen, deserved = (np.array(column) for column in zip(*table["people"]))
    chosen, deserved = chosen.astype(int), deserved.astype(int)
    by_group = MetricFrame(metrics=METRICS, y_true=deserved, y_pred=chosen, sensitive_features=group).by_group
    tables += 1
    for ours in table["groups"]:
        groups += 1
        theirs = by_group.loc[ours["name"]].to_dict()
        theirs["impact"] = theirs["rate"] / by_group["rate"].max()
        inside = group == ours["name"]
        yes, others = int(chosen[inside].sum()), int(chosen[~inside].sum())
        fourfold = [[yes, int(inside.sum()) - yes], [others, int((~inside).sum()) - others]]
        theirs["p"] = fisher_exact(fourfold)[1]
        for key in largest:
            # Without anybody who deserved it there is no share of them to compare.
            if ours[key] is not None:
                largest[key] = max(largest[key], abs(ours[key] - theirs[key]))

print(f"{tables} tables, {groups} groups. Largest difference:")
for key, difference in largest.items():
    print(f"  {key:<10} {difference:.1e}")
