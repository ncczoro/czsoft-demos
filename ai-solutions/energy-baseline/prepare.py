"""Turns the hourly ComStock buildings that ship with OpenDSM into one line per building and day.

    pip install pyarrow
    curl -LO https://github.com/opendsm/opendsm/raw/main/data/hourly_data_0.parquet
    python3 energy-baseline/prepare.py hourly_data_0.parquet > comstock.csv
    cargo run --release -p energy-baseline -- --check comstock.csv
"""

import sys
from datetime import timedelta

import pyarrow.parquet

table = pyarrow.parquet.read_table(sys.argv[1]).to_pydict()
days = {}
for building, end, fahrenheit, before, after in zip(
    *(table[c] for c in ("id", "datetime", "temperature", "observed_baseline", "observed_reporting"))
):
    # The hour that ends at midnight belongs to the day before.
    total = days.setdefault((building, (end - timedelta(hours=1)).date()), [0, 0.0, 0.0, 0.0])
    for i, value in enumerate((1, fahrenheit, before, after)):
        total[i] += value

print("building,day,outside,before,after,open")
for (building, day), (hours, fahrenheit, before, after) in days.items():
    if hours == 24:
        celsius = (fahrenheit / hours - 32) / 1.8
        print(f"{building},{day},{celsius:.3f},{before:.3f},{after:.3f},{int(day.weekday() < 5)}")
