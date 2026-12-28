"""Compares the calendar rules with Python's zoneinfo, hour by hour from 2026 to 2030.

    cargo run --release -p meeting-scheduler -- --json | python3 meeting-scheduler/compare.py

zoneinfo reads the time zone database of the operating system. If that is old, it misses changes of
law that this demo knows; `pip install tzdata` and PYTHONTZPATH="" use the current one.
"""

import sys
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

hours = different = zones = 0
for line in sys.stdin:
    name, start, offsets = line.split(" ")
    zone, moment, first = ZoneInfo(name), datetime.fromtimestamp(int(start), timezone.utc), None
    zones += 1
    for minutes in offsets.split(","):
        truth = moment.astimezone(zone).utcoffset().total_seconds() / 60
        hours += 1
        if truth != int(minutes):
            different += 1
            first = first or f"{moment:%Y-%m-%d %H:%M} UTC: here {minutes.strip()} minutes, there {truth:.0f}"
        moment += timedelta(hours=1)
    if first:
        print(f"{name}: first difference {first}")

print(f"{hours:,} hours in {zones} zones, {different:,} different")
