# Meeting scheduler across time zones (AI solution 86)

A call between Lisbon, Singapore and San Francisco has no good hour. Usually the person who invites picks one
that suits them, every week, and the same colleague sits there at eleven at night. Language models are glad to
propose times, but they get the difference wrong as soon as one country has changed its clocks and another has
not.

## How it works

1. The model fills in a form: how long, which period, which weekdays not. It never works out a date or a time
   difference.
2. Code finds the names, checks that the length and the period really stand in the request, and asks back if
   not.
3. Time zones, summer time and weekends are rules in code. Every time gets a mark per person: none from 9 to 17,
   more the earlier or later it is.
4. What somebody has put up with so far counts next time, so the bad hours take turns.

## What the code guarantees (tests in `src/lib.rs`)

- Nobody is invited on a day off, between 22:30 and 6:00, or while another appointment runs.
- A weekday, a length or a period that is not written in the request does not count.
- The program proposes; a person sends the invitation.

## Run it

```sh
cargo run --release -p meeting-scheduler                                                                    # two requests, with proposals in everybody's local time
cargo run --release -p meeting-scheduler -- "45 minutes next week for Ana, Priya and Kenji, not on Friday"  # your own request
cargo run --release -p meeting-scheduler -- --eval                                                          # is the request read correctly?
cargo run --release -p meeting-scheduler -- --fair                                                          # 300 teams, 20 weekly meetings; no model
cargo run --release -p meeting-scheduler -- --json | python3 meeting-scheduler/compare.py                   # five years of clock changes against the time zone database
cargo test -p meeting-scheduler                                                                             # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. Each request has four details to get right: length, period,
weekdays that are possible, weekdays that are not. Names are found by code.

| Requests                      | Read without a mistake | Details right |
| ----------------------------- | ---------------------- | ------------- |
| used while writing the prompt | 10 of 10               | 40 of 40      |
| written after it was finished | 9 of 10                | 39 of 40      |

The one mistake: "a quarter of an hour" was not turned into 15 minutes, so the program would ask how long the meeting
is. Before a check was added that a period must stand in the request, the model once chose "today" on its own.

The calendar rules were compared with Python's `zoneinfo` for every hour from 2026 to 2030: 920,304 hours in 21 zones,
none different. The first run did find one mistake: British Columbia put its clocks forward in March 2026 and has left
them there since.

300 teams of three people from random cities, one meeting a week for 20 weeks. 290 of them share an hour between 6:00
and 22:30 at all. "Trouble" is zero between 9 and 17 and grows with every hour before or after:

| Way of choosing           | All together | Person hit hardest | Hardest minus luckiest |
| ------------------------- | ------------ | ------------------ | ---------------------- |
| hours of the organiser    | 5.75         | 4.48               | 4.37                   |
| least trouble every week  | 3.70         | 1.91               | 1.70                   |
| **shared over the weeks** | **3.75**     | **1.78**           | **1.48**               |

Sharing costs almost nothing in total. It cannot do magic: in many teams there is only one hour that works at all.

## Limits

- 21 cities on six continents, with the rules as they are known today. Countries change them at short notice; a
  product should use the operating system's database.
- Public holidays are not included; the calendar has to mark them as busy.
- Calendars are invented. A link to Google or Microsoft calendars is the first step of a real project.

Synthetic data only: every company, person and number here is invented.
