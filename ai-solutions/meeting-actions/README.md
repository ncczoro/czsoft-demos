# Action items from meetings (AI solution 9)

After a meeting, tasks live in someone's memory or a chat thread, and "trước thứ Sáu" means different days to
different people. This demo turns a transcript into a table of who does what by which date, and flags what was
left vague instead of guessing.

## How it works

1. The model lists each task, picks the owner from the participant list (the schema allows only those names,
   or nobody), copies the words that set the deadline ("trước thứ Sáu tuần này") and the sentence the task was
   given in.
2. Code drops any item whose sentence or deadline words are not in the transcript.
3. Code turns the deadline words into a date counted from the meeting day: today, tomorrow, weekdays this week
   or next, "cuối tháng", "trong 3 ngày", "8/1". A weekday already past means next week. Words that do not fix
   a date ("tuần sau", "sau Tết") are shown with "ask", not guessed.

The model never computes a date. Date arithmetic is the part a small model gets wrong most often, and the part
code does perfectly.

## What the code guarantees (tests in `src/lib.rs`)

- Deadline words become the right date (twelve cases, including the turn of the year).
- Vague deadlines are never turned into a date.
- An item quoting a sentence that is not in the transcript, or a postponed idea dressed up as a task, is
  rejected with the reason.
- Owners can only be participants of the meeting.

## Run it

```sh
cargo run -p meeting-actions              # the sales meeting; needs a model, see ../README.md#models
cargo run -p meeting-actions -- --eval    # both meetings, compared with the expected items
cargo test -p meeting-actions
```

## Measured

With qwen3:4b-instruct (Ollama) on 24 December 2026, first run, no changes made after it: **8 of 9** expected
items found with the right owner and the right date, in 25 seconds for both meetings. The postponed survey and
the undecided catalogue reprint were correctly left out. The miss: "để anh hỏi phòng marketing" (Quân will
ask marketing) came out as "write the About page, nobody named, ask", so it reached a person rather than being
lost.

## Limits

- Needs a transcript. For recordings, run speech-to-text first (for example whisper.cpp), then this.
- Speaker labels matter: "anh sẽ…" is resolved to the speaker, so a transcript without names loses owners.
- Holidays are not counted: "trong 3 ngày" is three calendar days.

Synthetic data only: the meetings, people and companies are invented.
