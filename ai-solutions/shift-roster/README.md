# Weekly shift roster (AI solution 24)

A café or a shop with a dozen part-timers spends hours each week on the roster, and still ends up with someone
closing at 22:00 and opening at 06:00, or one person on 16 hours while another does 48. This demo builds the
week's roster from the rules and checks it against them. No language model.

## How it works

1. **Slots.** Each day has a morning (6–14) and an afternoon (14–22) shift, each needing baristas, cashiers and
   kitchen staff; Friday afternoon and weekends need more.
2. **Hard rules**, checked by one function that explains every breach: available that day, trained for the role,
   one shift a day, at most six days, within contract hours, never closing then opening the next morning (8 hours
   of rest).
3. **Capacity first.** Slots are compared with the shifts the contracts can cover; if there are more slots than
   contract shifts, no roster can fill them all, and the demo says so instead of searching forever.
4. **Greedy start**: hardest slots first (fewest people who could take them), to the least-loaded person.
5. **Local search**: 30,000 random moves (give a slot to someone else, or swap two people), keeping legal
   changes that do not raise the cost: unfilled slots first, then distance from contract hours, then broken
   shift preferences.

## What the code guarantees (tests in `src/lib.rs`)

- The roster breaks no hard rule and fills every slot of the sample week.
- Local search lowers the cost below the greedy start.
- Closing on Monday and opening on Tuesday is reported as a breach.

## Run it

```sh
cargo run --release -p shift-roster   # the roster, and hours per person before and after local search
cargo test -p shift-roster
```

## Measured

On 24 December 2026, sample week of 49 slots and 12 staff (contracts cover 51 shifts): **0** rule breaches,
**0** unfilled slots, built in 0.1 s. Greedy alone left Nga on 16 of 32 contract hours and Dũng on 24 of 40;
after local search everyone is at their contract except two people 8 hours short (cost 6,147 → 20), and every
stated morning/afternoon preference is met.

The first sample week had 53 slots for 48 contract shifts; the search correctly left 5 slots empty. The capacity
line now shows that before anyone wonders why.

## Limits

- Random local search finds a good roster, not a proven best one. For large sites, a constraint solver (OR-Tools
  CP-SAT) proves optimality; the rules and cost here carry over.
- Labour-law limits (overtime caps, night work, rest days) must be checked for your contracts; the rules here
  are examples.
- People swap shifts after the roster is published; re-run the check on every swap.

Synthetic data only: staff, contracts and availability are invented.
