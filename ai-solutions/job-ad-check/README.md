# Job ad check (AI solution 73)

Research on job ads shows that words like "dominant" or "ninja" keep women from applying who could do the job.
Other sentences are simply illegal in many countries: an age, a mother tongue, a photo without headscarf. Since
June 2026 the pay transparency directive of the European Union adds two rules: applicants must learn the pay
range before the interview, and nobody may ask what they earned so far.

## How it works

1. A list of 62 words and phrases with a reason and a better word for each finds the known cases.
2. A language model reads only the sentences the list has nothing to say about.
3. It rewrites what was flagged. Code checks the new sentence: no flagged word, every number, every named skill.
4. Whether a pay range is given is decided by code: two amounts, or one with "from".

## What the code guarantees (tests in `src/lib.rs`)

- A rewritten sentence never loses or gains a number.
- What the model found must be gone in the eyes of the model as well, or a person writes the sentence.
- Every remark has a reason that can be read and disputed.

## Run it

```sh
cargo run --release -p job-ad-check            # two invented ads
cargo run --release -p job-ad-check -- ad.txt  # your own ad
cargo run --release -p job-ad-check -- --eval  # twelve ads with planted problems
cargo test -p job-ad-check                     # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. Six invented ads were used while writing the question for the
model, six were written afterwards.

| Ads                | Bad sentences found | By the list alone | Good sentences flagged | Rewritten by the model |
| ------------------ | ------------------- | ----------------- | ---------------------- | ---------------------- |
| used while writing | 11 of 11            | 8                 | 0 of 24                | 5 of 11                |
| written afterwards | 9 of 9              | 4                 | 0 of 26                | 4 of 9                 |

"The work is too hard for ladies" and "somebody who has no one waiting at home" hold no word from any list; the model
found them. More than half of the bad sentences stay for a person to rewrite: some are best left out, and for the others
the model did not find a sentence that keeps the numbers and passes its own question.

## Limits

- English ads only. Other languages need their own word list; the check for hidden meaning can stay.
- Exceptions exist: an actor of a certain age, an association for women. A person decides.
- Numbers and named skills are checked, other facts are not: an evening out once became a meeting. Read the
  proposal.
- It checks the text, not the hiring. An honest ad does not make a fair interview.

Synthetic data only: every company, person and number here is invented.
