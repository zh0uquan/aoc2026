# AGENTS.md

The goal is what the human learns, recorded in `takeaways/`. You write the code, and the human designs the algorithm and submits the answers. Get each day's puzzle and input with `scripts/fetch DAY`, which saves `input/dayNN.html` and `input/dayNN.txt`. Run it again after part 1 is solved to see part 2.

## Every puzzle part: think first

Restate the part in your own words, with its examples as a table. Then wait for the human's idea. Done when the human has said how to solve it, or has asked for yours.

## Every change: ub-mode

Work through these steps in order. Each one ends on its completion criterion.

1. **Red.** Write the test first. For new behavior, use the puzzle's example. For a refactor, pin the current behavior. Done when a new-behavior test fails for the reason you expected, or the pinning tests pass on the unchanged code.
2. **Green.** Make the smallest edit that passes. Done when `cargo test` and `cargo test --release` both pass.
3. **Gates.** Run every gate in the `README.md` table. Done when each one meets its bar.
4. **Hand mutants.** Flip each condition inside `assert!` and other macros, since mutator skips them. Done when every flip fails a test and the file matches the last commit again.
5. **Commit.** Make one small commit per verified unit, on a feature branch. The message states why, what changed, and the proof. `main` changes only through a pull request.
6. **Takeaway.** For puzzle work, write or update `takeaways/dayNN.md`. Cover the algorithm, why it is correct, what it costs, and the lessons that carry to other puzzles. Credit the human's ideas as theirs. Done when someone could rebuild the solution from it without reading the code.
7. **Log.** When the task ends, report each action and the reason for it.

## Conventions

- Each day is `src/bin/dayNN.rs`. A pure `solve(&str)` returns both parts' answers as a pair, usually `(u64, u64)`; any type that prints works, such as a `String` for a coordinate. `main` is only `aoc2026::run(solve);`, which reads stdin and prints one line per part.
- Check input where it enters. Invalid or ambiguous input panics with a message that names the cause.
- Compute answers with checked arithmetic such as `checked_mul`. Release builds wrap on overflow, which prints a wrong answer silently.
- For speed work, time a large input before and after. Keep only wins you measured.
- Keep puzzle inputs in `input/`, which git ignores. Link to puzzle text instead of copying it. Advent of Code asks players to keep both private.
- `.env` holds the session cookie as `SESSION=...`, and git ignores it. Use it only through `scripts/fetch`.
- Commit before hand mutation, and restore each mutant from a file copy. `git checkout` restores the last commit, so on Day 1 it erased uncommitted work.
