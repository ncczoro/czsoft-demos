# Context compressor (AI solution 85)

What tools return is the largest part of what an agent reads, and is paid for again on every step. The usual
protection is to cut: the first and the last few thousand letters go in, the middle is gone, and with it the one
line that explains the fault. Summaries by a second model cost another call and can invent things.

## How it works

1. Lines with the same words apart from numbers and names become one line with a count.
2. A place that holds only a few values is a category: 499 answers with status 200 and one with 503 stay apart.
3. Tables in JSON name their columns once, and equal columns once.
4. Within the limit come the last lines first, then errors, then whatever occurred rarely.

## What the code guarantees (tests in `src/lib.rs`)

- Nothing is lost: the agent can fetch any line of the original by its number, or search in it.
- The text never exceeds the limit you set.
- It says how many kinds of lines it left out.

## Run it

```sh
cargo run --release -p context-compressor                             # a log and a table, shortened
cargo run --release -p context-compressor -- --limit 4000 build.log   # your own file
cargo run --release -p context-compressor -- --all loghub/*/*_2k.log  # the check against hand-made labels
cargo test -p context-compressor                                      # tests: no model, no network
```

## Measured

On 28 December 2026 with [Loghub](https://github.com/logpai/loghub), 2,000 lines each from 16 systems. People have noted
for every line what kind it is, so nobody has to trust our own patterns. The limit was 8,000 letters per log. A kind
counts as visible when four of five of its fixed words can be read.

Two settings were chosen on eight logs (Android, BGL, HealthApp, HPC, Mac, OpenStack, Spark, Windows). The other eight:

| Log         | Letters   | Shortened | Kinds shown | Trouble shown | Start and end: kinds, trouble | Search: trouble |
| ----------- | --------- | --------- | ----------- | ------------- | ----------------------------- | --------------- |
| Apache      | 171,239   | 1,324     | 6 of 6      | 4 of 4        | 4, 2                          | 2               |
| HDFS        | 287,848   | 6,864     | 14 of 14    | 2 of 2        | 5, 0                          | 2               |
| Hadoop      | 384,948   | 7,989     | 41 of 114   | 13 of 19      | 15, 2                         | 7               |
| Linux       | 216,485   | 7,971     | 80 of 118   | 13 of 13      | 35, 3                         | 4               |
| OpenSSH     | 225,216   | 3,817     | 25 of 27    | 15 of 17      | 15, 11                        | 10              |
| Proxifier   | 236,962   | 7,971     | 8 of 8      | 5 of 5        | 2, 0                          | 4               |
| Thunderbird | 325,192   | 7,927     | 39 of 149   | 8 of 9        | 7, 0                          | 7               |
| Zookeeper   | 279,891   | 7,971     | 33 of 50    | 8 of 10       | 16, 4                         | 1               |
| all         | 2,127,781 | 51,834    | 246 of 486  | 68 of 79      | 99, 22                        | 37              |

On the eight logs used for the settings: 305 of 877 kinds and 92 of 196 kinds of trouble, against 144 and 14 with start
and end. Two of them have over 70 kinds of trouble each, more than fit. A log takes 16 ms.

## Limits

- With 100 kinds of lines and room for 40, some stay out: 11 of 79 kinds of trouble in the test.
- Trouble is recognised by English words such as error, failed or refused.
- We counted letters, not tokens; the saving on your bill depends on your model.

The log and the table in the program are invented. The public logs are not part of this repository.
