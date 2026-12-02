# Day 2: Fulminating Farmland

[Puzzle](https://adventofcode.com/2026/day/2). A robot walks a loop of 6 colors (`roygbv`), starting on red. Each letter of the program sends it forward to the next stop of that color. Part 1 runs the program as written. In part 2 you reorder it greedily, so each move goes as far as it can.

## Part 1: distance on a loop

Number the colors 0 to 5. The distance forward from color `a` to color `b` is `(b − a) mod 6`, except that a gap of 0 means a full loop, which is 6.

```rust
let step = (next + n - now - 1) % n + 1; // same as (next - now + 5) % 6 + 1
```

- The `+5 … +1` shift turns gaps 0..5 into steps 1..6 in one expression, with no `if`.
- The terms are ordered `next + n - now - 1` so a `usize` never goes below 0. In Rust that would panic, or wrap in a release build.

One pass, O(n) time, O(1) memory. The robot only needs to know its current color, never its real position.

## Part 2: from simulation to a formula

**Your idea: take each color's letters as a group.** If any letters of the current color are left, picking one moves 6, the most any move can give. The robot ends up on the same color, so the same pick wins again. Taking all of them at once is safe.

**The insight that kills the loop.** Once a color runs out, the best pick is always the color just behind you on the loop. If that one is empty, it's the one behind that. So the robot only ever moves backward, and it never comes back to a color:

r → v → b → g → y → o (skip colors with no letters)

That order is fixed before you start, so your "stack" is just this list.

**Counting what's lost.** Every letter would move 6 if it never had to jump. A jump k colors back moves 6 − k, so it loses k. Moving only backward, the losses add up to the steps back from red to the last color you reach:

```
total = 6 × letters − (steps back from red to the farthest color present)
```

For the real input: 6 × 912 − 5 = 5467, since orange is present and sits 5 steps back.

## How to trust a formula

A closed form is easy to get subtly wrong. So check it against an **oracle**: a slow, obviously correct version.

1. Write the literal simulation: at each step, try every remaining letter and take the farthest.
2. Run both on hundreds of random programs. They agreed on 401 of 401, including the real input.
3. Keep edge cases as unit tests: only red (no jumps, loss 0), only orange (the whole way back, loss 5), and empty.

## Lessons

- **When a greedy choice leaves the state unchanged, batch it.** Repeating the same best move is one step with a count.
- **Look for monotone movement.** If something only ever moves one way and never revisits, a simulation often collapses into counting.
- **Count the loss, not the gain.** "Maximum possible minus what was given up" is often simpler than adding up what you got.
- **Pair every clever formula with a dumb oracle**, and test the two against each other on random inputs.
