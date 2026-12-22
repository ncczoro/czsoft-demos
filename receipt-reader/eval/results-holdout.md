# Receipt reading: held-out set

Model qwen3-vl:4b-instruct through Ollama, temperature 0. 10 synthetic receipt photos. "Today" for the date check: 2026-12-23.

| Measure | Result |
| --- | --- |
| Fields right (10 per receipt) | 100/100 |
| Item lines fully right (name, quantity, unit price, amount) | 35/36 |
| Item lines with the numbers right | 36/36 |
| Names with every accent right (shop and lines) | 40/46 |
| Total right | 10/10 |
| Receipts with every number right | 10/10 |
| Receipts with everything right | 9/10 |
| Readings with a wrong number that the checks flagged | 0/0 |
| Correct readings of correct receipts that were flagged (false alarms) | 0/9 |
| Receipts with a printed arithmetic mistake that were flagged | 1/1 |
| Median time per receipt | 18.5 s |

## By field

| Field | Right |
| --- | --- |
| merchant | 10/10 |
| number | 10/10 |
| date | 10/10 |
| time | 10/10 |
| payment | 10/10 |
| subtotal | 10/10 |
| discount | 10/10 |
| vat | 10/10 |
| vatAdded | 10/10 |
| total | 10/10 |

## By receipt

| Receipt | Layout | Photo | Fields | Lines | Numbers | Checks | Time |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H01 | minimart | blur, perspective, rotate | 10/10 | 3/3 | right | pass | 16.6 s |
| H02 | cafe | rotate, shadow | 10/10 | 2/2 | right | pass | 14.5 s |
| H03 | restaurant | blur, rotate | 10/10 | 5/5 | right | pass | 23.8 s |
| H04 | pharmacy | crumple, rotate, shadow | 10/10 | 6/6 | right | pass | 22.6 s |
| H05 (printed total mistake) | minimart | noise, rotate | 10/10 | 4/4 | right | flagged: total | 18.5 s |
| H06 | cafe | perspective, rotate | 10/10 | 2/2 | right | pass | 14.6 s |
| H07 | restaurant | noise, rotate | 10/10 | 3/3 | right | pass | 19.7 s |
| H08 | pharmacy | perspective, rotate | 10/10 | 6/6 | right | pass | 21.9 s |
| H09 | minimart | blur, perspective, rotate | 10/10 | 1/2 | right | pass | 14.4 s |
| H10 | cafe | noise, rotate | 10/10 | 3/3 | right | pass | 16.8 s |

## What was wrong

- **H09**: line 2: Nước ràu chén 750ml 2 × 28500 = 57000 (true Nước rửa chén 750ml 2 × 28500 = 57000)
