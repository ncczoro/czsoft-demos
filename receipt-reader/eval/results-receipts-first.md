# Receipt reading: tuning set

Model qwen3-vl:4b-instruct through Ollama, temperature 0. 16 synthetic receipt photos. "Today" for the date check: 2026-12-23.

| Measure | Result |
| --- | --- |
| Fields right (10 per receipt) | 147/160 |
| Item lines fully right (name, quantity, unit price, amount) | 71/71 |
| Item lines with the numbers right | 71/71 |
| Total right | 15/16 |
| Receipts with every number right | 12/16 |
| Receipts with everything right | 7/16 |
| Readings with a wrong number that the checks flagged | 4/4 |
| Correct readings of correct receipts that were flagged (false alarms) | 0/11 |
| Receipts with a printed arithmetic mistake that were flagged | 1/1 |
| Median time per receipt | 19.3 s |

## By field

| Field | Right |
| --- | --- |
| merchant | 16/16 |
| number | 16/16 |
| date | 14/16 |
| time | 16/16 |
| payment | 10/16 |
| subtotal | 16/16 |
| discount | 16/16 |
| vat | 16/16 |
| vatAdded | 12/16 |
| total | 15/16 |

## By receipt

| Receipt | Layout | Photo | Fields | Lines | Numbers | Checks | Time |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T01 | minimart | crumple, fade, rotate | 10/10 | 4/4 | right | pass | 20.3 s |
| T02 | cafe | perspective, rotate | 10/10 | 3/3 | right | pass | 15.2 s |
| T03 | restaurant | noise, perspective, rotate | 9/10 | 5/5 | wrong | flagged: total | 22.4 s |
| T04 | pharmacy | noise, rotate | 8/10 | 3/3 | wrong | flagged: total, vat | 15.1 s |
| T05 | minimart | fade, rotate | 9/10 | 5/5 | right | pass | 19.3 s |
| T06 | cafe | crumple, rotate | 10/10 | 3/3 | right | pass | 14.8 s |
| T07 (printed sum mistake) | restaurant | noise, perspective, rotate | 10/10 | 5/5 | right | flagged: sum, vat | 21.1 s |
| T08 | pharmacy | fade, rotate, shadow | 9/10 | 6/6 | right | pass | 20.1 s |
| T09 | minimart | blur, perspective, rotate | 10/10 | 6/6 | right | pass | 21.1 s |
| T10 | cafe | crumple, rotate | 10/10 | 5/5 | right | pass | 18.6 s |
| T11 | restaurant | rotate, shadow | 10/10 | 4/4 | right | pass | 19.8 s |
| T12 | pharmacy | blur, fade, rotate | 7/10 | 2/2 | wrong | flagged: total, vat | 13.8 s |
| T13 | minimart | blur, perspective, rotate | 9/10 | 3/3 | right | pass | 15.9 s |
| T14 | cafe | rotate, shadow | 9/10 | 5/5 | right | pass | 18.5 s |
| T15 | restaurant | noise, perspective, rotate | 9/10 | 7/7 | right | pass | 26.4 s |
| T16 | pharmacy | crumple, fade, rotate | 8/10 | 5/5 | wrong | flagged: total, vat | 18.9 s |

## What was wrong

- **T03**: vatAdded: false (true true)
- **T04**: payment: "cash" (true "ewallet"); vatAdded: true (true false)
- **T05**: payment: "cash" (true "card")
- **T08**: payment: "cash" (true "card")
- **T12**: payment: "cash" (true "ewallet"); vatAdded: true (true false); total: 81143 (true 66000)
- **T13**: payment: "cash" (true "card")
- **T14**: date: "2026-02-09" (true "2026-09-02")
- **T15**: date: "2026-11-11" (true "2026-12-11")
- **T16**: payment: "cash" (true "card"); vatAdded: true (true false)
