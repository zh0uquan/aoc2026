# aoc2026

[Advent of Code 2026](https://adventofcode.com/2026) in Rust, written entirely by an AI agent ([Kiro](https://kiro.dev)) under Uncle Bob's [ub-mode](https://github.com/unclebob/ub-mode). The human pastes puzzles and submits answers. The agent does the rest, following [`AGENTS.md`](AGENTS.md).

**Progress:** Day 1 ⭐⭐

## Run

Put your input in `input/dayNN.txt`. Git ignores it, because Advent of Code asks players not to share inputs.

```sh
cargo run --release --bin day01 < input/day01.txt
cargo test
```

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

## Findings (Day 1)

- ub-mode caught a release-only overflow bug that printed wrong answers silently.
- Measuring before optimizing made it 1.35× faster on 5M-line inputs.
- The agent slipped once: `git checkout` erased uncommitted work. `AGENTS.md` now has a rule for it.
