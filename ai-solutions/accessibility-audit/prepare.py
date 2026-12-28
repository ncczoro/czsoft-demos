"""Lists the W3C's test pages for the 13 rules the demo checks, for curl to download into pages/.

    curl -LO https://raw.githubusercontent.com/w3c/wcag-act-rules/main/content-assets/wcag-act-rules/testcases.json
    python3 accessibility-audit/prepare.py testcases.json | curl -sS --parallel --create-dirs -K -
    cargo run --release -p accessibility-audit -- --act pages

Each page is saved as rule_id_expected.html. The W3C adds and changes test cases, so later copies may
give other numbers.
"""

import json
import sys

SOURCE = "https://raw.githubusercontent.com/w3c/wcag-act-rules/main/content-assets/wcag-act-rules/"
RULES = "23a2a8 97a4e1 59796f c487ae e086e5 b5c3f8 2779a5 b4f0c3 cae760 674b10 afw4f7 ffd0e9 7d6734".split()

with open(sys.argv[1], encoding="utf-8") as f:
    cases = json.load(f)["testcases"]
for case in cases:
    if case["ruleId"] in RULES:
        name = f"{case['ruleId']}_{case['testcaseId'][:12]}_{case['expected']}"
        print(f'url = "{SOURCE}{case["relativePath"]}"\noutput = "pages/{name}.html"')
