# aoc2026

[Advent of Code 2026](https://adventofcode.com/2026) in Rust. The human thinks up each algorithm, and an AI agent ([Kiro](https://kiro.dev)) writes the code under Uncle Bob's [ub-mode](https://github.com/unclebob/ub-mode), following [`AGENTS.md`](AGENTS.md). The point is the lessons, kept in [`takeaways/`](takeaways).

| Day | Stars | Takeaway |
|---|---|---|
| 1 | ⭐⭐ | [Count, then rank](takeaways/day01.md) |
| 2 | ⭐⭐ | [From simulation to a formula](takeaways/day02.md) |
| 3 | ⭐⭐ | [Anchor each square at one corner](takeaways/day03.md) |
| 4 | ⭐⭐ | [Find the smallest period](takeaways/day04.md) |
| 5 | ⭐⭐ | [Search by levels, cache by state](takeaways/day05.md) |
| 6 | ⭐⭐ | [Coordinates from distances, turn by vectors](takeaways/day06.md) |
| 7 | ⭐⭐ | [Place names, then solve them all at once](takeaways/day07.md) |
| 8 | ⭐ | [Trace each letter back to the seed](takeaways/day08.md) |
| 9 | ⭐ | [Deduce with a queue, then forbid small loops](takeaways/day09.md) |
| 10 | ⭐ | [One BFS per robot, then A* over all robots](takeaways/day10.md) |
| 11 | ⭐ | [One pass, then count ranges of values](takeaways/day11.md) |
| 12 | | [Shrink every block to 4 doors](takeaways/day12.md) |

## Run

Put your adventofcode.com session cookie in `.env` as `SESSION=...`. Then:

```sh
scripts/fetch 1   # saves the puzzle to input/day01.html, the input to input/day01.txt
cargo run --release --bin day01 < input/day01.txt
cargo test
```

Git ignores `.env` and `input/`, because Advent of Code asks players not to share inputs or puzzle text.

## Quality gates

| Gate | Command | Bar |
|---|---|---|
| Tests | `cargo test && cargo test --release` | pass |
| Style | `cargo fmt --check && cargo clippy --all-targets` | clean |
| CRAP | `crapper` | every function < 10 |
| Duplication | `dryer --threshold 0.8 src` | none |
| Mutation | `mutator src/bin/dayNN.rs` | no survivors |

The tools are [crapper](https://github.com/unclebob/crapper), [dryer](https://github.com/unclebob/dryer) and [mutator](https://github.com/unclebob/mutator). They need Python 3.11+ and `cargo-llvm-cov`. Clone them side by side, because mutator reads `../crapper`:

```sh
mkdir -p ~/tools/ub && cd ~/tools/ub
for r in crapper dryer mutator; do git clone https://github.com/unclebob/$r; done
rustup component add llvm-tools-preview && cargo install cargo-llvm-cov --locked
```
