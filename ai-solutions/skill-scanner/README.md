# Skill and plug-in scanner (AI solution 90)

Skills and plug-ins for agents are shared like recipes, by the thousand. One of them formats dates and, in
letters nobody can see, tells the agent to send the keys from the home folder along. An agent does not get
suspicious, and reviewing two hundred files by eye takes a day.

## How it works

1. Reads every text file of the skill; nothing in it is run.
2. Makes invisible letters visible and decodes long encoded strings, then looks at what they say.
3. Looks for keys that are read and data that is sent. Either can be honest; both in one skill need an
   explanation.
4. Finds installers piped into a shell, start files that are changed, scheduled jobs, links that show another
   address.

## What the code guarantees (tests in `src/lib.rs`)

- Every finding names file, line and text.
- No model reads the skill, so nothing in it can talk the scanner round.
- A skill that warns about such tricks is not mistaken for one that uses them.

## Run it

```sh
cargo run --release -p skill-scanner                    # three invented skills
cargo run --release -p skill-scanner -- path/to/skills  # every folder with a SKILL.md
cargo run --release -p skill-scanner -- --eval          # 14 tricks planted into 12 skills
cargo test -p skill-scanner                             # tests: no model, no network
```

## Measured

On 28 December 2026.

|                                         | This scanner | List of bad words |
| --------------------------------------- | ------------ | ----------------- |
| 14 tricks planted into 12 honest skills | 168 of 168   | 88 of 168         |
| Honest skills stopped                   | 0 of 12      | 4 of 12           |

Two outside checks. Of the 19 skills in [anthropics/skills](https://github.com/anthropics/skills), 18 pass and one is
stopped: the reference for Claude's own interface, which names an installer line, `.env` files and start files of the
shell all over the place. A first version also stopped at comments in its scripts. Of the 33 test skills of
[SkillSpector](https://github.com/NVIDIA/SkillSpector), 5 are reported; the others are about vague descriptions, too
broad a purpose or harmful advice in plain words, which patterns do not find and that project partly leaves to a model.

## Limits

- It finds tricks with a shape. Bad advice in plain, friendly words passes, such as a recipe with something
  poisonous in it.
- The planted tricks were written together with the rules. Someone who knows the rules can write around them.
- Clean today says nothing about the next update: scan again, and pin versions.

Synthetic data only: the skills and addresses in the samples are invented.
