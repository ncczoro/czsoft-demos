"""Compares the test of Kolmogorov and Smirnov with SciPy.

    pip install scipy
    cargo run --release -p model-drift -- --json | python3 model-drift/compare.py
"""

import json
import sys

from scipy.special import kolmogorov
from scipy.stats import ks_2samp

pairs, distance, probability = 0, 0.0, 0.0
for line in sys.stdin:
    pair = json.loads(line)
    n, m = len(pair["a"]), len(pair["b"])
    pairs += 1
    distance = max(distance, abs(ks_2samp(pair["a"], pair["b"], method="asymp").statistic - pair["d"]))
    # The limit for large samples, which the demo uses as well.
    probability = max(probability, abs(kolmogorov(pair["d"] * (n * m / (n + m)) ** 0.5) - pair["p"]))

print(f"{pairs} pairs of samples. Largest difference: distance {distance:.1e}, probability {probability:.1e}")
