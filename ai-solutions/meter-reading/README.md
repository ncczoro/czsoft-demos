# Meter photo reading (AI solution 26)

Staff photograph electricity or water meters each month, and someone types the numbers into the billing system.
A vision model can read the photos, but a misread digit becomes a wrong bill. This demo lets the model read each
photo twice and the code decide whether the reading can be used.

## How it works

1. **Two readings.** The model reads the display once as a whole number, then digit by digit (each digit an enum
   of "0"–"9", so the answer always has the right shape).
2. **Code checks** (`check` in `src/lib.rs`): both readings agree, have the meter's six digits, are not below last
   month's reading, and the month's use is not over 3× the household's usual use.
3. **Accepted** readings carry the month's use; everything else goes to a person with the photo and the reason
   ("the two readings disagree: 038416 and 038406", "20061 is below last month's 89903").

The 12 sample photos are drawn by the crate: seven-segment LCD displays with the faint unlit segments real LCDs
show, noise, glare, slant, low contrast and one dead segment. The PNG writer is about 60 lines (stored deflate
blocks, CRC-32, Adler-32), so the demo needs no image library. `--save DIR` writes the photos so you can look at
them.

## What the code guarantees (tests in `src/lib.rs`)

- PNG checksums match known values; a dead middle segment turns an 8 into a 0 on the display.
- A reading is accepted only when both readings agree and it passes the history checks; each failure gives its
  reason.
- Both model requests carry the photo.

## Run it

```sh
cargo run --release -p meter-reading                  # needs a vision model, see ../README.md#models
cargo run --release -p meter-reading -- --save photos # write the 12 sample photos
cargo test -p meter-reading                           # no model needed
```

## Measured

On 24 December 2026 with `qwen3-vl:4b-instruct` on Ollama (temperature 0, two runs, identical results), 12
photos, two requests each, 1 min 49 s in all:

| Photo            | Display shows | Model read       | Decision                                   |
| ---------------- | ------------- | ---------------- | ------------------------------------------ |
| Clear photo      | 004182        | 004182           | accepted, 151 kWh                          |
| Clear photo      | 012907        | 012907           | accepted, 147 kWh                          |
| Leading zeros    | 000958        | 000958 / 000096  | to a person: readings disagree             |
| Clear photo      | 038416        | 038416 / 038406  | to a person: readings disagree             |
| Clear photo      | 105273        | 005273 / 052730  | to a person: readings disagree             |
| Repeated digits  | 067789        | 067789           | accepted, 179 kWh                          |
| Low contrast     | 021450        | 024800 / 024880  | to a person: readings disagree             |
| Noise and glare  | 090061        | 020061           | to a person: below last month              |
| Below last month | 033120        | 033120           | to a person: below last month (correct)    |
| Four times usual | 054870        | 064870 / 054870  | to a person: readings disagree             |
| Strong slant     | 076543        | 076943           | to a person: over 3× usual use             |
| Dead segment     | 018036        | 018036           | to a person: below last month (true 18836) |

Both readings matched the display on 5 of 12 photos. Three readings were accepted, all right; **no wrong reading
was accepted**. Twice both readings agreed on the same wrong number (020061, 076943) and only the history check
stopped them.

Drawing the same photos at twice the size made things worse: 1 of 12 read right, and **two wrong readings were
accepted** (000988 for 000958, 038406 for 038416), because both readings agreed and the use looked normal. Two
readings from one model are not independent; a misread in the last digits passes every check that history can
offer. The photo size was chosen after seeing these results on the same 12 photos.

Claude was not measured (no API key was available on the test machine).

## Limits

- A 4-billion-parameter local model reads seven-segment digits poorly. Use a stronger model, or two different
  models that must agree, and have a person spot-check a sample of accepted readings each month.
- Real photos add angle, reflections, dirty glass and other numbers on the meter face (serial numbers, kWh
  labels). Test on your own photos before trusting any figure here.
- Billing should keep the photo with each reading so a customer's complaint can be checked.

Synthetic data only: meters, readings and households are invented, and the photos are drawn by code.
