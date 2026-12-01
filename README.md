# aoc2026

[Advent of Code 2026](https://adventofcode.com/2026) in Rust. An AI agent writes all of the code, following ub-mode.

## Purpose

This repo is an experiment that asks two questions:

1. **Can an agent write all of the code?** A human pastes each puzzle and its input, then submits the answers. The agent writes, tests, measures and commits everything else. Here the agent is [Kiro](https://kiro.dev) (Kiro Crew, running Claude Opus 5.5).
2. **Does ub-mode make that code worth trusting?** [ub-mode](https://github.com/unclebob/ub-mode) is Uncle Bob's short rule set for changing code. First make it work: test first, then the smallest edit. Then make it right: complexity, duplication and mutation gates. Then follow practice: keep a log, and make small commits that state their proof.

The rules the agent follows here are in [`AGENTS.md`](AGENTS.md).

## Status

| Day | Puzzle | Part 1 | Part 2 |
|---|---|---|---|
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ |

## Run

You need Rust 1.85 or later (edition 2024). First save your own puzzle input as `input/dayNN.txt`. Git ignores `input/`, because Advent of Code asks players not to publish their inputs.

```sh
cargo run --release --bin day01 < input/day01.txt   # prints one line per part
cargo test
```

## Quality gates

A change is done when it passes every gate.

| Gate | Command | Bar |
|---|---|---|
| Tests | `cargo test && cargo test --release` | all pass |
| Style | `cargo fmt --check && cargo clippy --all-targets` | clean |
| CRAP (complexity × untested code) | `crapper` | every function under 10 |
| Duplication | `dryer --threshold 0.8 src` | no candidates |
| Mutation | `mutator src/bin/dayNN.rs` | zero survivors |

mutator skips code inside macros such as `assert!`. Those conditions are flipped by hand instead, and each flip must fail a test.

### Tool setup

[crapper](https://github.com/unclebob/crapper), [dryer](https://github.com/unclebob/dryer) and [mutator](https://github.com/unclebob/mutator) need Python 3.11 or later and `cargo-llvm-cov`. mutator looks for crapper in a sibling folder.

```sh
mkdir -p ~/tools/ub && cd ~/tools/ub
for r in crapper dryer mutator; do git clone https://github.com/unclebob/$r; done
rustup component add llvm-tools-preview && cargo install cargo-llvm-cov --locked
# Only if python3 is older than 3.11. Each launcher builds its .venv with python3.
for r in crapper dryer mutator; do uv venv --python 3.12 $r/.venv && uv pip install --python $r/.venv/bin/python -e $r; done
```

Run the tools from the repo root, for example `~/tools/ub/crapper/crapper`.

## Findings

Day 1 results. The commit messages hold the proof for each step.

- **ub-mode caught a real bug.** Release builds wrap on integer overflow, so a huge answer came out wrong with no error. A test failed first under `--release`, and `checked_mul` fixed it.
- **The agent measured before optimizing.** Splitting lines cost more than counting. One `split_ascii_whitespace()` call made 5M-line inputs about 1.35× faster. A sort-based tally was rejected: at most 15% faster, and only with many distinct IDs.
- **Part 2 reused part 1's design.** One tally serves both ends of the ranking. Its example test was written first and failed.
- **The gates held.** The worst CRAP score was 2.0, there was no duplication, and every mutant was killed.
- **The agent slipped once.** During hand mutation, `git checkout` erased uncommitted part 2 work. The agent rewrote it, committed it, and ran the check again. `AGENTS.md` now has a rule for this.
