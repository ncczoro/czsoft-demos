"""Compares the plans with the lowest cost possible, found by a linear program.

    pip install scipy
    cargo run --release -p battery-scheduler -- --json | python3 battery-scheduler/compare.py

The linear program may charge and discharge at the same time, which no battery can, so its cost is a
lower bound: nobody can do better.
"""

import json
import sys

import numpy as np
from scipy.optimize import linprog

# The battery of the demo: kWh it holds, kW, losses there and back, euros of wear per kWh, kWh it keeps.
HOLDS, POWER, EFFICIENCY, WEAR, KEEPS = 20.0, 5.0, 0.9, 0.02, 2.0
ONE_WAY = EFFICIENCY**0.5

ours, best, gaps = 0.0, 0.0, []
for line in sys.stdin:
    day = json.loads(line)
    price, fee, start = np.array(day["price"]), day["fee"], day["start"]
    need = np.array(day["load"]) - np.array(day["sun"])
    hours = len(price)
    # For every hour: into the battery, out of it (both measured inside), bought, sold.
    cost = np.concatenate([np.zeros(hours), np.full(hours, WEAR), price + fee, -price])
    balance = np.zeros((hours, 4 * hours))
    for t in range(hours):
        balance[t, t] = 1 / ONE_WAY
        balance[t, hours + t] = -ONE_WAY
        balance[t, 2 * hours + t] = -1
        balance[t, 3 * hours + t] = 1
    limits, at_most = [], []
    for t in range(hours):
        level = np.zeros(4 * hours)
        level[: t + 1] = 1
        level[hours : hours + t + 1] = -1
        limits += [level, -level]
        at_most += [HOLDS - start, start - KEEPS]
    # At the end of the day the battery holds at least as much as in the morning.
    end = np.zeros(4 * hours)
    end[:hours], end[hours : 2 * hours] = -1, 1
    limits.append(end)
    at_most.append(0)
    bounds = [(0, POWER * ONE_WAY)] * hours + [(0, POWER / ONE_WAY)] * hours + [(0, None)] * (2 * hours)
    found = linprog(
        cost, A_ub=np.array(limits), b_ub=np.array(at_most), A_eq=balance, b_eq=-need, bounds=bounds, method="highs"
    )
    assert found.status == 0, found.message
    ours += day["cost"]
    best += found.fun
    gaps.append(day["cost"] - found.fun)

print(f"{len(gaps)} days: these plans {ours:.2f} euros, lower bound {best:.2f} euros")
print(f"More than the bound per day: {100 * np.mean(gaps):.1f} cents on average, {100 * max(gaps):.1f} at most")
print(f"Cheaper than the bound: {sum(g < -1e-6 for g in gaps)} days (must be 0)")
