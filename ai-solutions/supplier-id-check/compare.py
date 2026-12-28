"""Has python-stdnum judge the same numbers.

    pip install python-stdnum
    cargo run --release -p supplier-id-check -- --samples 5000 | python3 supplier-id-check/compare.py
"""

import csv
import sys
from collections import Counter, defaultdict
from importlib import import_module

MODULES = {
    "iban": "iban",
    "lei": "lei",
    "gtin": "ean",
    "de-vat": "de.vat",
    "fr-vat": "fr.tva",
    "it-vat": "it.iva",
    "be-vat": "be.vat",
    "nl-vat": "nl.btw",
    "pl-vat": "pl.nip",
    "pt-vat": "pt.nif",
    "at-vat": "at.uid",
    "gb-vat": "gb.vat",
    "ch-uid": "ch.uid",
    "us-aba": "us.rtn",
    "au-abn": "au.abn",
    "in-gstin": "in_.gstin",
    "br-cnpj": "br.cnpj",
    "cn-uscc": "cn.uscc",
    "jp-cn": "jp.cn",
    "vn-tax": "vn.mst",
}
judges = {kind: import_module(f"stdnum.{name}") for kind, name in MODULES.items()}
agree, total, others = 0, Counter(), defaultdict(list)
for kind, number, verdict in csv.reader(sys.stdin):
    total[kind] += 1
    if judges[kind].is_valid(number) == (verdict == "true"):
        agree += 1
    else:
        others[kind].append(f"{number} (here {verdict})")

print(f"{agree:,} of {sum(total.values()):,} verdicts agree")
for kind, numbers in others.items():
    print(f"  {kind}: {len(numbers)} differ, for example {', '.join(numbers[:3])}")
