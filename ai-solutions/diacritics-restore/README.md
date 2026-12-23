# Putting accents back on Vietnamese typed without them (AI solution 47)

Customers often type without a Vietnamese keyboard: "don hang giao toi bi thieu mot hop sua". Search, routing,
spelling checks and models all work better on "Đơn hàng giao tới bị thiếu một hộp sữa". This demo restores the
accents with a language model of syllable sequences, trained in a tenth of a second on public text, and runs in
**0.04 ms per sentence**. No neural model, no network.

## How it works

1. **Training text** (238,453 syllables): seven Vietnamese laws from [Wikisource](https://vi.wikisource.org/)
   (commercial, enterprise, consumer protection, accounting, VAT, advertising, e-transactions; legal texts are
   not protected by copyright under Article 15 of the Intellectual Property Law), the Vietnamese text of the other
   demos in this repository, and generated customer messages from message-triage and pii-redactor.
2. **Candidates**: every unaccented syllable maps to the accented forms seen in training ("hang" → hàng, hạng,
   hãng, háng…). Words that already carry accents, numbers and unknown words are kept as typed.
3. **Trigram model**: counts of one, two and three syllables in a row, scored with stupid backoff
   ([Brants et al., 2007](https://aclanthology.org/D07-1090/)): use the three-syllable count if it exists,
   otherwise 0.4 × the two-syllable score, and so on.
4. **Viterbi**: the best sequence of forms for a whole phrase, in time linear in its length. Punctuation ends a
   phrase; capitals are copied from the input ("KHONG" → "KHÔNG").

## What the code guarantees (tests in `src/lib.rs`)

- Stripping accents keeps capitals; restoring copies them back.
- Context picks the form: "con bao hanh" → "còn bảo hành", "trong bao bi moi" → "trong bao bì mới".
- Numbers, punctuation, unknown words and words that already have accents pass through unchanged.
- Results are deterministic: ties are broken in a fixed order.

## Run it

```sh
cargo run --release -p diacritics-restore              # no model needed
cargo run --release -p diacritics-restore -- --model   # also compare with a language model, see ../README.md#models
cargo test -p diacritics-restore
```

## Measured

On 24 December 2026, on two sets that were not used for training: 30 hand-written business sentences (written
before the model) and the 40 hand-written customer messages from message-triage and prompt-eval (chat style,
with "ko", "đc", "shop ơi"). Accents removed, then restored:

| Method | Business: syllables | whole sentences | Customer messages: syllables | whole sentences |
| --- | --- | --- | --- | --- |
| Left as typed | 16.1% | 0 of 30 | 18.4% | 0 of 40 |
| Most common form of each syllable | 70.1% | 0 of 30 | 72.4% | 1 of 40 |
| Bigram + Viterbi | 87.3% | 10 of 30 | 80.0% | 3 of 40 |
| **Trigram + Viterbi** | **89.3%** | **12 of 30** | **82.3%** | **5 of 40** |

- **Which text matters**: trained on the laws alone, 75.4% and 67.1%; on the demos' text and generated messages
  alone, 83.9% and 83.3%; on everything, 89.3% and 82.3%. The laws teach formal vocabulary but not chat: the best
  training text is your own customers' messages, typed with accents.
- **Compared with a local model** (qwen3:4b-instruct through Ollama, asked to add accents and change nothing):
  75.3% of syllables and 9 of 70 sentences whole, at 0.7 s per sentence; the trigram model got 85.5% and 17 of
  70 on the same sentences, about 17,000 times faster. Answers that added or dropped words were aligned word by
  word, not penalised for the shift.
- **Typical errors**: short words where both forms are common ("vì"/"vi", "mà"/"mã", "nghe"/"nghệ"),
  "phòng ban" → "phòng bán", "năm ngoái" → "nằm ngoài", and chat shorthand never seen with accents ("dc" for "đc").
  Only 9 of 885 test syllables were never seen in training; the errors come from choosing between known forms.
- The first version broke ties between equal scores in hash-map order, so results changed slightly from run to
  run (by up to 0.8 points); ties are now broken in a fixed order.

## Limits

- Whole-sentence accuracy is the honest measure for showing text to people: 12 of 30 business sentences came back
  perfect. Use the restored text for search, routing and as model input, and keep what the customer typed.
- Better smoothing (interpolated Kneser-Ney) and a few hundred thousand syllables of your own messages are the
  next steps; neural models reach well above 95% on news text but need a GPU or a service.
- Restoration does not fix spelling or expand shorthand; message-triage expands "ko", "dc" and "ck" first.

Synthetic data only: the test sentences and messages are invented; the laws are public texts.
