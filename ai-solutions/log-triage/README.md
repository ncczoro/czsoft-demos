# Log triage: templates and spikes (AI solution 41)

A week of logs from a small online shop is a quarter of a million lines. Nobody reads them; people search them
after a customer complains. This demo turns the lines into a few dozen templates and points at what is new
today or far above its usual level for that hour, **without a language model**: it runs in under a second and
gives the same answer every time.

## How it works

1. **Mask the obvious variables**: IP addresses, UUIDs, emails, and any word containing a digit (order numbers,
   amounts, durations, HTTP codes).
2. **Group lines into templates with Drain** ([He et al., 2017](https://jiemingzhu.github.io/pub/pjhe_icws2017.pdf);
   [logpai/logparser](https://github.com/logpai/logparser)): bucket lines by length and first two words, join the
   most similar template if at least half the words match, and replace the words that differ with `<*>`. One pass,
   no training.
3. **Count each template per hour.** A template first seen in the last 24 hours with 10 or more lines in an hour
   is **new**. A count is a **spike** when it is at least 10, more than three times the usual count, and less likely
   than one in a million at the usual rate (Poisson), where the usual rate is the median of **the same hour on
   earlier days**, so the evening rush does not raise alarms.

## What the code guarantees (tests in `src/lib.rs`)

- Lines that differ only in variables share a template; IPs, emails and UUIDs are masked.
- On a generated week the grouping accuracy is above 80%, and there are at least as many templates as kinds of
  line.
- The grouping accuracy counts a line as right only if its template holds exactly the lines of its kind.
- The Poisson tail matches hand-computed values.
- On the last day, both planted incidents raise an alert and nothing else does.

## Run it

```sh
cargo run --release -p log-triage                  # no model needed
cargo run --release -p log-triage -- --seed 7      # another generated week
cargo test --release -p log-triage
```

## Measured

On 24 December 2026, four generated weeks (seeds 2026, 1, 2, 3) of about 240,000 lines each from 20 kinds of
message, with a lunch peak and an evening peak 3.2 times the daily average. Two incidents were planted on day 7:
a new error (payment gateway timeouts, 10:00–11:59) and a known error at 30 times its usual rate (inventory sync,
14:00–15:59).

- **Speed**: 0.3–0.4 s per week, including generating the lines.
- **Grouping accuracy 86.0–86.1%**. The only kind of line grouped imperfectly is search: queries of one, two, four
  and five words give four templates for one message. Every other kind gets exactly one template.
- **Alerts on days 4–7: both incidents found in all four weeks, no other alert** over 2,208 template-hours. For
  seed 2026:

  ```text
  day 7 10:00  NEW      97 lines  ERROR [payment] Payment gateway timeout after <*> ms for order <*> <*>
  day 7 14:00  SPIKE    61 lines (usual 1)  ERROR [inventory] Inventory sync failed for SKU <*> HTTP <*>
  day 7 15:00  SPIKE    44 lines (usual 2)  ERROR [inventory] Inventory sync failed for SKU <*> HTTP <*>
  ```

- **The simple rule** many teams start with, three times the template's average hour so far, also found both, but
  raised **61–67 other alerts** in the same period, nearly all at the evening peak.

## Limits

- Messages with a variable number of words (free text, product names, search queries) split into several
  templates. Mask them before parsing, or merge templates that differ only in length.
- Generated logs are cleaner than real ones: multi-line stack traces, mixed languages and changing formats after
  a deployment all need handling before Drain.
- The baseline needs three earlier days of the same hour; a new service has no history, so only "new template"
  alerts work in its first days.
- A language model is useful after this step, not instead of it: explaining one alert's template and a few sample
  lines is a small, cheap request; reading the raw week is neither.

Synthetic data only: the shop, orders and customers are generated.
