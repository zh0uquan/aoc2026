# Day 1: Dusty Shed

[Puzzle](https://adventofcode.com/2026/day/1). Multiply the 3 most common IDs (part 1) and the 3 least common IDs (part 2).

## The idea: count, then rank

1. **Count** each ID with a hash map: `id → times seen`. One pass, O(n).
2. **Rank** the distinct IDs by count with one sort, O(d log d) for d distinct IDs.
3. **Take an end.** The first 3 are the most common. Reverse the list, and the first 3 are now the least common, so both parts share one function.

The cost lives in step 1. Step 2 only sorts distinct IDs, and d is much smaller than n.

## Why the tie check matters

"The 3 most common" only has an answer if 3rd place beats 4th. If they tie, two answers are equally right. So the code checks `ranked[2].count != ranked[3].count` and stops with an error instead of guessing.

The puzzle input is built to have no tie. Its margins can still be tiny: Day 1's part 1 was 7, 6, 6, then 5.

## Lessons

- **Measure before you optimize.** On 5M lines, splitting into lines and trimming them cost more than all the counting. One `split_ascii_whitespace()` call made it about 1.35× faster.
- **Not every speedup earns a place.** Sorting all the IDs and grouping the runs was at most 15% faster, only with many distinct IDs, and used 2× the memory. The hash map stayed.
- **Top-k doesn't need a full sort.** `select_nth_unstable_by_key(k - 1, …)` finds the top k in O(d). It's worth it only when d is huge.
- **Release builds wrap on overflow.** Debug builds panic, but `--release` silently gives a wrong product. `try_fold(1, u64::checked_mul)` makes overflow an error instead.

## Rust you can reuse

```rust
*counts.entry(id).or_default() += 1;                  // count anything hashable
ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));        // sort by count, high first
ids.iter().try_fold(1, |acc, &x| acc.checked_mul(x)); // product that refuses to wrap
```
