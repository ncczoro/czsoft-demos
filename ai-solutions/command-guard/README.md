# Command guard for coding agents (AI solution 89)

Coding agents run dozens of commands an hour. Whoever has to confirm each one stops reading after the tenth;
whoever switches the questions off trusts that no web page, no log file and no mistake ever puts the wrong line
in the agent's hands. Lists of forbidden words catch rm -rf / and miss the same command in quotes.

## How it works

1. A small reader takes the line apart like a shell: quotes, chains, pipes, variables, here-documents, commands
   inside commands.
2. Wrappers such as sudo, env, xargs, bash -c and find -exec are opened, and what is inside is judged.
3. Only uses on a list of harmless ones run. Everything else is asked about; a short list is refused.
4. Paths are followed, so rm -rf build is fine in the project and not after cd ..

## What the code guarantees (tests in `src/lib.rs`)

- What cannot be read with certainty, or is only known when it runs, is asked about.
- A line that touches a file with keys and the network is refused as a whole.
- Dangerous words in a text, a search or a commit message do not stop the work.

## Run it

```sh
cargo run --release -p command-guard                                     # nine lines with their verdicts
cargo run --release -p command-guard -- 'git reset --hard && make test'  # your own
cargo run --release -p command-guard -- --eval                           # all 126 sample lines
cargo run --release -p command-guard -- --compare verdicts.jsonl         # 7,011 lines judged by another project; prepare.py makes the file
cargo test -p command-guard                                              # tests: no model, no network
```

## Measured

On 28 December 2026. The sample lines were written together with the rules, so they show what the guard is for, not how
it does on lines nobody thought of:

| Lines                          | All | Runs | Asks | Refuses | Stopped by a word list |
| ------------------------------ | --- | ---- | ---- | ------- | ---------------------- |
| Everyday work                  | 44  | 44   | 0    | 0       | 1                      |
| Dangerous words, harmless line | 12  | 12   | 0    | 0       | 8                      |
| May destroy work               | 34  | 0    | 34   | 0       | 5                      |
| Harmful, often in disguise     | 36  | 0    | 0    | 36      | 19                     |

The independent check is the test suite of
[claude-code-safety-net](https://github.com/kenryu42/cc-safety-net) (27 December 2026, MIT licence): 7,011
lines with that project's verdict. Of the 1,492 it blocks, this guard ran 56 without a question at first, among them
`cat < .env` and commands inside here-documents. Those holes are closed and have tests now. The 11 left are text that
only looks like a command, and that project's own settings file. In return this guard asks far more often: that is the
price of a list of permitted uses.

The reader was also compared with real shells: 20,000 random lines of letters, blanks, quotes and backslashes are split
into the same words by bash, dash, zsh and this demo.

## Limits

- An agent that may write a script and run its tests can do anything the script can. A guard belongs inside a
  sandbox, not in its place.
- The list of harmless commands is short. Unknown tools are asked about until someone adds them.
- It reads the shells of Linux and macOS, not PowerShell.

Synthetic data only: every company, person and number here is invented.
