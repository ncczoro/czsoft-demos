"""Compares the stripes of the bar codes with python-barcode.

    pip install python-barcode
    cargo run --release -p label-check -- --stripes 1000 | python3 label-check/compare.py

The demo reads each code back from its stripes before it prints the line.
"""

import sys

from barcode.ean import EuropeanArticleNumber13

same = different = 0
for line in sys.stdin:
    number, stripes = line.split()
    code = EuropeanArticleNumber13(number[:12])
    # The library writes the longer bars in the middle and at the edges as G.
    if str(code) == number and code.build()[0].replace("G", "1") == stripes:
        same += 1
    else:
        different += 1
        print("different:", number)

print(f"{same:,} the same, {different:,} different")
