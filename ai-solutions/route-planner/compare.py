"""Compares the plans for Solomon's problems with the best ones known.

    cargo run --release -p route-planner -- solomon/*_100.txt --steps 150000 > plans.txt
    python3 route-planner/compare.py plans.txt best.csv

best.csv has the columns Instance,Vehicles,Distance (c101,10,828.94) with the values of SINTEF's table:
https://www.sintef.no/projectweb/top/vrptw/100-customers/
"""

import csv
import re
import sys

with open(sys.argv[2], encoding="utf-8") as f:
    best = {row["Instance"].lower(): (int(row["Vehicles"]), float(row["Distance"])) for row in csv.DictReader(f)}
same, more, fewer, longest = [], [], 0, 0.0
with open(sys.argv[1], encoding="utf-8") as f:
    for line in f:
        plan = re.match(r"(?:.*/)?(\w+?)_100\.txt: (\d+) vans, distance ([\d.]+), ([\d.]+) s", line)
        if not plan:
            continue
        name, vans, distance, seconds = plan[1].lower(), int(plan[2]), float(plan[3]), float(plan[4])
        best_vans, best_distance = best[name]
        fewer += vans < best_vans
        longest = max(longest, seconds)
        (same if vans == best_vans else more).append((name, vans - best_vans, distance / best_distance - 1))

print(f"{len(same) + len(more)} problems, at most {longest} s each; fewer vans than known: {fewer} (must be 0)")
gaps = [gap for _, _, gap in same]
print(f"As few vans: {len(same)}, {100 * sum(gaps) / len(gaps):.2f}% longer on average, {100 * max(gaps):.2f}% at most")
exact = [name for name, _, gap in same if abs(gap) < 0.00005]
print(f"Exactly the best distance: {len(exact)}, with clustered customers {sum(name[0] == 'c' for name in exact)}")
if more:
    less = [-gap for _, _, gap in more]
    print(
        f"More vans: {len(more)}, at most {max(extra for _, extra, _ in more)} more, "
        f"driving {100 * sum(less) / len(less):.1f}% less on average ({100 * min(less):.1f} to {100 * max(less):.1f}%)"
    )
