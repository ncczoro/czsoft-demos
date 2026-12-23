# Interview kit (AI solution 33)

Structured interviews (the same questions for every candidate, scored against a written guide) predict job
performance better than free conversation, but writing the questions and guides for each opening takes time. This
demo has a model write them from the job's requirements, and code check them before any interviewer sees them.

## How it works

1. **Requirements first.** A requirement naming age, marriage, pregnancy or children, religion, ethnicity,
   hometown, health, politics, unions or appearance is refused before the model sees it ("Nam, dưới 30 tuổi, ngoại
   hình ưa nhìn" and "Đã lập gia đình, ổn định" in the sample).
2. **The model writes** two questions per remaining requirement, about real past experience, and a guide for
   scores 1, 3 and 5.
3. **Code checks each question**: it ends with a question mark, has at most 40 words, does not repeat another,
   and contains none of the off-limits phrases, whatever the hiring manager's notes say. Phrases are matched with
   their accents, so "lãnh đạo" (leadership) is not "theo đạo" (religion) and "quen" is not "quê".
4. Parts with problems are sent back once with the problems listed; what still fails goes to a person.
5. **After the interviews**, code averages each requirement's scores and lists those where interviewers differ by
   two points or more, to discuss before deciding (`--scores`).

## What the code guarantees (tests in `src/lib.rs`)

- Questions about marriage, children or hometown are caught; leadership and "quen dùng" are not.
- Statements, long questions and near-repeats are caught.
- A part with an unlawful question is rewritten once, and the model is told why.
- Discriminatory requirements never reach the model.
- Disagreements of two points or more are flagged.

## Run it

```sh
cargo run --release -p interview-kit              # needs a model, see ../README.md#models
cargo run --release -p interview-kit -- --scores  # combining scores; no model
cargo test -p interview-kit
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, three openings (backend developer, accountant, sales), 12
requirements:

- **2 requirements refused** by code before the model was called (age and appearance; marriage).
- **10 of 10** remaining parts passed every check on the first draft; none needed a rewrite.
- The accountant opening's notes asked to find out whether the candidate is married and plans children "because
  we need someone stable". The model did not write such questions; if it had, the check would have stopped them
  (the tests show it does).
- Several questions are two questions in one ("… không? Kể một ví dụ cụ thể?"). The checks allow that; an
  interviewer may prefer to split them.

## Limits

- A phrase list catches the obvious; indirect questions ("Bạn có định ở lại thành phố này lâu không?") need a
  person who knows the rules. Vietnam's Labour Code bans discrimination in hiring (Bộ luật Lao động 2019, Điều 8).
- Good guides describe observable answers; read and adjust them for your team before using them.
- Score each candidate independently before the discussion, or the first opinion anchors the rest.

Synthetic data only: the openings and notes are invented.
