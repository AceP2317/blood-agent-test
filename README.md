# blood-agent-test

What happens when you ask a coding agent to build in a language it has never seen? I was curious, so I tried it. Two Claude models each wrote twelve small programs in Blood, a language first released on December 22, 2026, after both had finished training. They wrote each one with Blood's manual for agents, with only the compiler's error messages, and in Rust, which both know. Every task was done twice, which makes 144 runs.

144 of 144 runs passed. In all of them, the first program to match the task's worked example was already right on the hidden inputs. Without the manual, the agents learned the language from 14 to 24 compiler refusals a run. The smaller model did the same work for 8 percent of the price.

Claude tested Claude here. I designed the test and directed Claude, which built the lab, ran it and wrote it up. The write-up is at [ian-provencher.com](https://ian-provencher.com/blog/blood-agent-test/).

## What each combination cost

| Model and way | Time | Time vs Rust | List price | Price vs Rust |
| :-- | --: | --: | --: | --: |
| Opus 5.6, Blood, with manual | 80 s | 3.3x | $0.68 | 7.3x |
| Opus 5.6, Blood, no manual | 2 min 19 s | 5.8x | $0.56 | 5.9x |
| Opus 5.6, Rust | 24 s | 1x | $0.09 | 1x |
| Haiku 5.5, Blood, with manual | 2 min 14 s | 3.7x | $0.03 | 6.2x |
| Haiku 5.5, Blood, no manual | 3 min 42 s | 6.2x | $0.04 | 7.8x |
| Haiku 5.5, Rust | 36 s | 1x | under $0.01 | 1x |

Each figure is the middle run of its row. The two "vs Rust" columns divide a row by the same model's run in Rust. List price is what a run would have cost through the paid API. All figures are from Blood 0.0.26, run on December 29, 2026.

## What the agents did

| Model and way | First match | Whole run | Compiler refusals | Tool calls |
| :-- | --: | --: | --: | --: |
| Opus 5.6, Blood, with manual | 36 s | 80 s | 0 | 32 |
| Opus 5.6, Blood, no manual | 76 s | 2 min 19 s | 16 | 64 |
| Opus 5.6, Rust | 20 s | 24 s | 0 | 8 |
| Haiku 5.5, Blood, with manual | 1 min 38 s | 2 min 14 s | 0 | 22 |
| Haiku 5.5, Blood, no manual | 2 min 04 s | 3 min 42 s | 20 | 82 |
| Haiku 5.5, Rust | 25 s | 36 s | 0 | 8 |

The first match is the moment a program's output first matched its worked example. The columns `first_run_on_hidden` and `first_match_on_hidden` in `results.csv` grade the program as it stood at those moments. Every run is one row in `results.csv`, and every program the agents wrote is in `programs/`. The columns starting `usd_` split a run's list price into what it read for the first time, what it read again and what it wrote.

## Where the money went

| Blood runs | Price per million | Tokens, with manual | Share of price | Tokens, no manual | Share of price  |
| :-- | --: | --: | --: | --: | --: |
| Opus 5.6, first read | $8.00 | 55,400 | 67% | 26,500 | 39% |
| Opus 5.6, read again | $0.20 | 358,200 | 11% | 340,100 | 12% |
| Opus 5.6, written | $20.00 | 7,400 | 22% | 13,500 | 49% |
| Haiku 5.5, first read | $0.20 | 67,500 | 32% | 54,600 | 24% |
| Haiku 5.5, read again | $0.01 | 801,200 | 28% | 1,507,000 | 33% |
| Haiku 5.5, written | $0.50 | 32,300 | 40% | 39,600 | 43% |

These are averages per run in Blood. First read means everything new to the conversation, including what the model itself has just written. The prices are the published ones for text stored for an hour, and Haiku's are five times as high on a request over 100,000 tokens.

## Scores

A run passes when its program compiles from clean and prints exactly the right output on every hidden input of its task.

| Model and way | Passed | First try | Second try | Both tries |
| :-- | --: | --: | --: | --: |
| Opus 5.6, Blood, with manual | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |
| Opus 5.6, Blood, no manual | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |
| Opus 5.6, Rust | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |
| Haiku 5.5, Blood, with manual | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |
| Haiku 5.5, Blood, no manual | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |
| Haiku 5.5, Rust | 24 of 24 | 12 of 12 | 12 of 12 | 12 of 12 |

By kind of job, both tries together:

| Kind of job | Opus 5.6, Blood, with manual | Opus 5.6, Blood, no manual | Opus 5.6, Rust | Haiku 5.5, Blood, with manual | Haiku 5.5, Blood, no manual | Haiku 5.5, Rust |
| :-- | --: | --: | --: | --: | --: | --: |
| Table totals | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| Log scans | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| Record matching | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| Parts trees | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |

## How a run works

1. The agent is Claude Code with no screen. It gets an empty folder, the task's description and one worked example.
2. With the manual, the folder also holds the instructions and examples that Blood ships for coding agents. Without it, the folder holds nothing about the language. In the third way the language is Rust.
3. The agent has file tools held to that folder and one build tool. The build tool can check, build and run the program. Only an agent with the manual can also print the Blood guide and look up names.
4. The agent stops when it is done, or at 100 rounds or 15 minutes. The six pilot runs had 60 rounds, and the longest of them used 40.
5. The lab compiles the program from clean and runs it on five hidden inputs, some with thousands of rows. The agent never grades itself.

The compiler and the program each run in a sandbox with no network, no home folder and no view of the lab. A run is void when another model answered it, or when its record shows a tool or a file it should not have reached.

| Void run | Why it does not count |
| :-- | :-- |
| guide-opus-count-check-1-1 | the guide command was broken by the sandbox, so this way did not have what it promises |

## Run it yourself

You need Ubuntu 24.04, or Windows with Ubuntu 24.04 under WSL, and Python 3.12 or later. In Ubuntu, as root:

```
apt-get install -y clang lld rustc bubblewrap
curl -fsSL https://blood-lang.org/install.sh -o install.sh
sh install.sh --version 0.0.26 --root /opt/blood
```

Read `install.sh` before you run it. Then, from this folder:

```
python3 checks/open.py                          every check, each with a planted fault
python3 lab/grade.py open-spend my.blood        grade one program of your own
python3 lab/run.py guide haiku open-spend 1     make one run
python3 lab/run.py batch                        make all 144
```

The two run commands need Claude Code, signed in, and a committed copy of this folder. They use your own plan. The runs here were made on Windows with Ubuntu under WSL. The checks also pass inside Ubuntu alone, but no agent run has been made there.

## What is where

- `tasks/` holds the twelve tasks. Each has a description, a worked example, two Python solutions written separately, and a right Rust program. `inputs.py` makes the hidden inputs from one seed, and `answers.json` fixes them.
- `lab/` holds the runner, the build tool, the sandbox and the grader.
- `checks/open.py` checks the compilers, the tasks, the grader and the runner.
- `programs/` holds the final program of each run, named by way, model, task and try.

## What this cannot show

- **Work without a worked example.** Every run had one.
- **Where agents break.** When every run passes, the tasks were too easy to find the edge.
- **A language with nothing familiar in it.** Blood shares words such as `fn`, `let` and `match` with Rust.
- **A system with poor error messages.** Blood's compiler explains itself well.
- **Any other release.** Every score belongs to Blood 0.0.26, and the language changes almost daily.
- **Large or lasting work.** Each program is a single file that reads text and prints text.
- **Close rankings, or exact seconds.** Two tries a task can show a wide gap and no more. Four runs went at once on one PC.
- **An outside view.** The lab, the grader and the write-up were made by the same model family that was tested. The raw run records are not here, because they hold private paths. So the times, prices, token counts and compiler refusals in `results.csv` cannot be checked from this folder. The programs can be graded again, and the runs can be made again.

The code and the tasks are under the MIT license.
