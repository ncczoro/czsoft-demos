# Pay gap check (AI solution 72)

The EU pay transparency directive asks employers for the pay gap in each category of equal work, and for a joint
assessment where 5% or more stays without a reason. A single figure for the whole company answers nothing: it
mostly shows who works in which job. A raw gap per category still mixes unequal pay with longer experience.

## How it works

1. Pay is brought to one hour of work, so that part-time work is not mistaken for low pay.
2. Per category, a regression takes out what experience, location and rating are worth. What is left between
   women and men needs an answer.
3. Each gap comes with its uncertainty, and small categories get "unclear" instead of a verdict.
4. For an open gap, the monthly cost of bringing people up to equal pay is worked out person by person.

## What the code guarantees (tests in `src/lib.rs`)

- Categories with fewer than six women or six men show no figures, so nobody can read a colleague's pay.
- A gap to the disadvantage of men is reported the same way.
- Raising pay by the stated percentage brings the gap to zero; a test checks it.

## Run it

```sh
cargo run --release -p pay-gap-check               # an invented company with 517 people
cargo run --release -p pay-gap-check -- staff.csv  # your file: category,sex,salary,hours,years,city,rating
cargo run --release -p pay-gap-check -- --eval     # 300 generated companies
cargo test -p pay-gap-check                        # tests: no model, no network
```

## Measured

On 28 December 2026, 300 generated companies with three categories of 80 people each.

| Pay in the category            | Raw gap of 5% or more | Demo says open | Unclear | Fine or explained |
| ------------------------------ | --------------------- | -------------- | ------- | ----------------- |
| Fair, equal experience         | 2%                    | 2%             | 0%      | 98%               |
| Fair, men have more experience | 84%                   | 5%             | 34%     | 62%               |
| 8 to 12% less for women        | 99%                   | 100%           | 0%      | 0%                |

One case in twenty raises a false alarm by design: that is what a 5% level of significance means.

## Limits

- A reason can itself be unfair. If women are rated lower for the same work, the rating hides the gap.
- Whether two jobs are of equal value is a judgement for the employer and the workers' representatives, not for
  a program.
- Not legal advice. Only a few member states had fully put the directive into law by October 2026, and national
  rules differ.

Synthetic data only: every company, person and number here is invented.
