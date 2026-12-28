# Release notes writer (AI solution 76)

On release day somebody scrolls through thirty merged changes and writes "bug fixes and improvements". Lists
made by tools repeat the developers' titles. A model that gets all thirty at once writes nicely, but it tells
customers about database indexes and tests, hides what they have to change somewhere in the list, and once
turned a tax rule into its opposite.

## How it works

1. Each change is read on its own, so none can be forgotten.
2. Fixed signs mark breaking changes; these appear first, in the developers' own words. Changes marked ci, test
   or chore stay inside.
3. For the others the model says whether a customer will notice, whether it is new or fixed, and writes one
   sentence.
4. Code compares the sentence with the change: every number and every name such as max_age or GET /orders must
   stand there.

## What the code guarantees (tests in `src/lib.rs`)

- Every change is accounted for: in the notes, or in the list of internal ones.
- A sentence with a number or name that is not in the change is replaced by the original title.
- The result is a draft in Markdown. Somebody reads it before customers do.

## Run it

```sh
cargo run --release -p release-notes            # eight invented changes
cargo run --release -p release-notes -- --all   # all thirty
cargo run --release -p release-notes -- --eval  # sections compared with what the team would have done
cargo test -p release-notes                     # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. A change belongs under "What you have to change", "New" or
"Fixed", or it is not shown at all.

| Changes                       | Number | In the right section | Lost | Sentences replaced by the title |
| ----------------------------- | ------ | -------------------- | ---- | ------------------------------- |
| used while writing the prompt | 30     | 29                   | 0    | 0                               |
| written after it was finished | 14     | 13                   | 0    | 0                               |

Both misplaced changes are fixes that stand under "New": Irish postcodes in the address form, and password mails that used to
end up in the spam folder.

For comparison the same model got all thirty changes at once, with the request to write release notes for customers. It left
out one change they would notice, told them about 5 of the 9 internal ones, among them a database index and a test, and had
no section for what they have to change. It also wrote that goods sold to businesses in Northern Ireland "are now correctly
charged with VAT". The fix does the opposite.

## Limits

- The check finds wrong numbers and names, not a wrong meaning. That is why somebody reads the draft.
- It is as good as the descriptions of the changes. A title like "fix stuff" stays "fix stuff".
- English only so far; a second language would be one more question per sentence.

Synthetic data only: every company, person and number here is invented.
