# Accessibility audit (AI solution 79)

Since June 2025 the European Accessibility Act covers online shops, banks and many services sold to consumers in
the EU. The most common barriers are the simplest: a picture without a text, a field without a label, grey
letters on white. They come back with every release, because nobody checks before publishing.

## How it works

1. A small HTML reader builds the page the way a browser would, broken tags included.
2. Each element gets the name a screen reader would say, from labels, alt texts, titles and content.
3. Eighteen checks look for barriers that are certain, each tied to a criterion of WCAG 2.2.
4. What needs judgement, such as whether an alt text fits its picture, is listed for a person.
5. With --strict the check fails a build, so a barrier stops the release.

## What the code guarantees (tests in `src/lib.rs`)

- Every finding names line, criterion and repair.
- A page is never called accessible. The report says what was found and what a person still has to look at.
- Colours over pictures or shadows are never passed; they go to a person.

## Run it

```sh
cargo run --release -p accessibility-audit                                                    # a page with 13 barriers
cargo run --release -p accessibility-audit -- dist/index.html dist/about/index.html --strict  # your own pages, in a build
cargo run --release -p accessibility-audit -- --act pages                                     # test pages of the W3C, saved as rule_id_expected.html
cargo test -p accessibility-audit                                                             # tests: no model, no network
```

## Measured

On 28 December 2026 against the W3C's
[test cases](https://www.w3.org/WAI/standards-guidelines/act/) for the 13 rules these checks cover.

| Rule                             | Same verdict |
| -------------------------------- | ------------ |
| Pictures and drawings have a name | 28 of 28     |
| Buttons, links and fields        | 79 of 79     |
| Headings, frames, roles          | 37 of 37     |
| Language, title, zoom            | 36 of 36     |
| Contrast                         | 29 of 34     |

The five it misses are text over pictures, colour gradients and shadows, and one page built by a script. Nothing was
reported wrongly. The first run agreed on 157; the rest was learned from these pages, so other pages will show more
gaps. The 156 pages of czsoft.fyi gave one finding, on the sign-in page of the editor.

## Limits

- It reads HTML files and does not run scripts or outside style sheets. For finished pages in a browser, use
  axe-core.
- Programs find perhaps a third to a half of all barriers. The rest needs people, best of all people who use a
  screen reader.

Synthetic data only: every company, person and number here is invented.
