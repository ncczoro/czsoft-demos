# Receipt reading: tuning set

Model qwen3-vl:4b-instruct through Ollama, temperature 0. 16 synthetic receipt photos. "Today" for the date check: 2026-12-23.

| Measure | Result |
| --- | --- |
| Fields right (10 per receipt) | 155/160 |
| Item lines fully right (name, quantity, unit price, amount) | 71/71 |
| Item lines with the numbers right | 71/71 |
| Names with every accent right (shop and lines) | 72/87 |
| Total right | 16/16 |
| Receipts with every number right | 16/16 |
| Receipts with everything right | 11/16 |
| Readings with a wrong number that the checks flagged | 0/0 |
| Correct readings of correct receipts that were flagged (false alarms) | 0/15 |
| Receipts with a printed arithmetic mistake that were flagged | 1/1 |
| Median time per receipt | 19.5 s |

## By field

| Field | Right |
| --- | --- |
| merchant | 16/16 |
| number | 16/16 |
| date | 16/16 |
| time | 16/16 |
| payment | 11/16 |
| subtotal | 16/16 |
| discount | 16/16 |
| vat | 16/16 |
| vatAdded | 16/16 |
| total | 16/16 |

## By receipt

| Receipt | Layout | Photo | Fields | Lines | Numbers | Checks | Time |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T01 | minimart | crumple, fade, rotate | 10/10 | 4/4 | right | pass | 18.2 s |
| T02 | cafe | perspective, rotate | 10/10 | 3/3 | right | pass | 10.2 s |
| T03 | restaurant | noise, perspective, rotate | 9/10 | 5/5 | right | pass | 22.3 s |
| T04 | pharmacy | noise, rotate | 9/10 | 3/3 | right | pass | 9.3 s |
| T05 | minimart | fade, rotate | 10/10 | 5/5 | right | pass | 20.1 s |
| T06 | cafe | crumple, rotate | 10/10 | 3/3 | right | pass | 15.9 s |
| T07 (printed sum mistake) | restaurant | noise, perspective, rotate | 9/10 | 5/5 | right | flagged: sum, vat | 21.8 s |
| T08 | pharmacy | fade, rotate, shadow | 10/10 | 6/6 | right | pass | 21.2 s |
| T09 | minimart | blur, perspective, rotate | 10/10 | 6/6 | right | pass | 22.5 s |
| T10 | cafe | crumple, rotate | 10/10 | 5/5 | right | pass | 14.1 s |
| T11 | restaurant | rotate, shadow | 10/10 | 4/4 | right | pass | 12.4 s |
| T12 | pharmacy | blur, fade, rotate | 9/10 | 2/2 | right | pass | 7.5 s |
| T13 | minimart | blur, perspective, rotate | 10/10 | 3/3 | right | pass | 16.5 s |
| T14 | cafe | rotate, shadow | 10/10 | 5/5 | right | pass | 20.1 s |
| T15 | restaurant | noise, perspective, rotate | 9/10 | 7/7 | right | pass | 25.9 s |
| T16 | pharmacy | crumple, fade, rotate | 10/10 | 5/5 | right | pass | 19.5 s |

## What was wrong

- **T03**: payment: "unknown" (true "card")
- **T04**: payment: "unknown" (true "ewallet")
- **T07**: payment: "unknown" (true "card")
- **T12**: payment: "unknown" (true "ewallet")
- **T15**: payment: "unknown" (true "cash")
