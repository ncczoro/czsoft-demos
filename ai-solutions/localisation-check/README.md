# Translation file check (AI solution 99)

A product in twelve languages has twelve files nobody in the team can read. The translator turned {name} into
{nombre}, the Polish text says "5 plik", the free trial lasts 14 days in Spain and 30 everywhere else. Customers
see it first, and they do not report it.

## How it works

1. Reads JSON files with {name}, {{name}}, %s and the plural format of ICU, or keys such as files_one and
   files_other.
2. Compares every text with the original: placeholders, tags and their order, numbers, blanks, marks at the end.
3. Knows which plural forms 34 languages need, and names numbers that would show wrongly.
4. Exits with a list the build can stop on; doubtful cases are marked for a person.

## What the code guarantees (tests in `src/lib.rs`)

- The plural rules give the right form for every example Unicode publishes for these languages.
- Numbers written differently, such as 1,000 and 1.000 or ٢٥ and 25, count as the same.
- Correct translations raise nothing: tested in eight languages, from German to Arabic.

## Run it

```sh
cargo run --release -p localisation-check                                          # five mistakes in five languages
cargo run --release -p localisation-check -- en.json pl.json --limits limits.json  # your own files; limits are optional
cargo run --release -p localisation-check -- en.json de.json fr.json ja.json       # several languages: a summary
cargo run --release -p localisation-check -- --cldr plurals.json                   # against the file of Unicode
cargo test -p localisation-check                                                   # tests: no model, no network
```

## Measured

On 28 December 2026.

| Check                                        | Result                       |
| -------------------------------------------- | ---------------------------- |
| Plural examples of CLDR 49, 34 languages     | 2,049 of 2,049               |
| Planted mistakes, 11 kinds, 8 languages      | 293 of 293 (keys alone: 80)  |
| False alarms in the correct texts            | 0                            |

The first comparison with CLDR gave 2,031: since version 49 Vietnamese has a form of its own for 0 and 1.

For a picture of real files we ran it over the public translations of
[Mastodon](https://github.com/mastodon/mastodon) (23 December 2026, 1,451 texts, 105 languages). Besides texts not
translated yet it reports 107 wrong placeholders, 13 texts with broken brackets or other tags, and 688 missing plural
forms, mostly Welsh, Irish and Russian. We looked at 20 of these findings, drawn at random. One was a false alarm and is
fixed; six are true but do no harm, for example Welsh texts that read the same for every number; the rest are mistakes,
such as a placeholder name that was translated along with the sentence.

## Limits

- It does not know whether a sentence is good, polite or the right term. That takes a native speaker.
- "Too long" needs a limit per text. Real screens need a look as well.

Synthetic data only: the ten sample texts and their translations are our own. Outside files are not copied into
this repository.
