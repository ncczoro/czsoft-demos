# Receipt reading: tuning set

Model qwen3-vl:4b-instruct through Ollama, temperature 0. 16 synthetic receipt photos. "Today" for the date check: 2026-12-23.

| Measure | Result |
| --- | --- |
| Fields right (10 per receipt) | 158/160 |
| Item lines fully right (name, quantity, unit price, amount) | 71/71 |
| Item lines with the numbers right | 71/71 |
| Names with every accent right (shop and lines) | 72/87 |
| Total right | 16/16 |
| Receipts with every number right | 16/16 |
| Receipts with everything right | 14/16 |
| Readings with a wrong number that the checks flagged | 0/0 |
| Correct readings of correct receipts that were flagged (false alarms) | 0/15 |
| Receipts with a printed arithmetic mistake that were flagged | 1/1 |
| Median time per receipt | 18.6 s |

## By field

| Field | Right |
| --- | --- |
| merchant | 16/16 |
| number | 16/16 |
| date | 15/16 |
| time | 16/16 |
| payment | 15/16 |
| subtotal | 16/16 |
| discount | 16/16 |
| vat | 16/16 |
| vatAdded | 16/16 |
| total | 16/16 |

## By receipt

| Receipt | Layout | Photo | Fields | Lines | Numbers | Checks | Time |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T01 | minimart | crumple, fade, rotate | 10/10 | 4/4 | right | pass | 18.6 s |
| T02 | cafe | perspective, rotate | 10/10 | 3/3 | right | pass | 16.3 s |
| T03 | restaurant | noise, perspective, rotate | 10/10 | 5/5 | right | pass | 15.1 s |
| T04 | pharmacy | noise, rotate | 9/10 | 3/3 | right | pass | 9.4 s |
| T05 | minimart | fade, rotate | 10/10 | 5/5 | right | pass | 20.7 s |
| T06 | cafe | crumple, rotate | 10/10 | 3/3 | right | pass | 16.2 s |
| T07 (printed sum mistake) | restaurant | noise, perspective, rotate | 9/10 | 5/5 | right | flagged: sum, vat, date | 23.1 s |
| T08 | pharmacy | fade, rotate, shadow | 10/10 | 6/6 | right | pass | 21.3 s |
| T09 | minimart | blur, perspective, rotate | 10/10 | 6/6 | right | pass | 16.9 s |
| T10 | cafe | crumple, rotate | 10/10 | 5/5 | right | pass | 20.2 s |
| T11 | restaurant | rotate, shadow | 10/10 | 4/4 | right | pass | 20.7 s |
| T12 | pharmacy | blur, fade, rotate | 10/10 | 2/2 | right | pass | 8.8 s |
| T13 | minimart | blur, perspective, rotate | 10/10 | 3/3 | right | pass | 17.1 s |
| T14 | cafe | rotate, shadow | 10/10 | 5/5 | right | pass | 20.2 s |
| T15 | restaurant | noise, perspective, rotate | 10/10 | 7/7 | right | pass | 18.3 s |
| T16 | pharmacy | crumple, fade, rotate | 10/10 | 5/5 | right | pass | 20.1 s |

## What was wrong

- **T04**: payment: "unknown" (true "ewallet")
- **T07**: date: "" (true "2026-10-26")
