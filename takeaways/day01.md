# Day 1: Dusty Shed · 第 1 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/1)

## English

Multiply the 3 most common IDs (part 1) and the 3 least common IDs (part 2).

### The idea: count, then rank

1. **Count** each ID with a hash map: `id → times seen`. One pass, O(n).
2. **Rank** the distinct IDs by count with one sort, O(d log d) for d distinct IDs.
3. **Take an end.** The first 3 are the most common. Reverse the list, and the first 3 are now the least common, so both parts share one function.

The cost lives in step 1. Step 2 only sorts distinct IDs, and d is much smaller than n.

### Why the tie check matters

"The 3 most common" only has an answer if 3rd place beats 4th. If they tie, two answers are equally right. So the code checks `ranked[2].count != ranked[3].count` and stops with an error instead of guessing.

The puzzle input is built to have no tie. Its margins can still be tiny: Day 1's part 1 was 7, 6, 6, then 5.

### Lessons

- **Measure before you optimize.** On 5M lines, splitting into lines and trimming them cost more than all the counting. One `split_ascii_whitespace()` call made it about 1.35× faster.
- **Not every speedup earns a place.** Sorting all the IDs and grouping the runs was at most 15% faster, only with many distinct IDs, and used 2× the memory. The hash map stayed.
- **Top-k doesn't need a full sort.** `select_nth_unstable_by_key(k - 1, …)` finds the top k in O(d). It's worth it only when d is huge.
- **Release builds wrap on overflow.** Debug builds panic, but `--release` silently gives a wrong product. `try_fold(1, u64::checked_mul)` makes overflow an error instead.

### Rust you can reuse

```rust
*counts.entry(id).or_default() += 1;                  // count anything hashable
ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));        // sort by count, high first
ids.iter().try_fold(1, |acc, &x| acc.checked_mul(x)); // product that refuses to wrap
```

## 中文

把出现次数最多的 3 个 ID 相乘（第 1 部分），再把出现次数最少的 3 个 ID 相乘（第 2 部分）。

### 思路：先计数，再排名

1. **计数**：用哈希表记下每个 ID 出现的次数：`id → 次数`。遍历一遍，O(n)。
2. **排名**：把不同的 ID 按次数排序一次，O(d log d)，d 是不同 ID 的个数。
3. **取一端**：前 3 个就是最常见的。把列表反转，前 3 个就成了最少见的，所以两部分共用一个函数。

开销主要在第 1 步。第 2 步只排序不同的 ID，而 d 远小于 n。

### 为什么要检查并列

"最常见的 3 个"只有在第 3 名多于第 4 名时才有唯一答案。如果并列，两个答案都说得通。所以代码检查 `ranked[2].count != ranked[3].count`，并列时直接报错，而不是去猜。

题目输入会保证没有并列，但差距可能很小：第 1 天第 1 部分的次数依次是 7、6、6，然后是 5。

### 收获

- **先测量，再优化。** 在 500 万行的输入上，按行切分再去掉空白，比计数本身还慢。改成一次 `split_ascii_whitespace()` 后，快了约 1.35 倍。
- **不是每个提速都值得留下。** 把所有 ID 排序再分组，最多只快 15%，而且只在不同 ID 很多时才快，内存还多用一倍。所以保留了哈希表。
- **Top-k 不需要完整排序。** `select_nth_unstable_by_key(k - 1, …)` 能在 O(d) 内找出前 k 个。只有 d 很大时才值得用。
- **Release 构建溢出会回绕。** Debug 构建溢出会 panic，但 `--release` 会悄悄算出错误的乘积。`try_fold(1, u64::checked_mul)` 让溢出变成报错。

### 可复用的 Rust 写法

```rust
*counts.entry(id).or_default() += 1;                  // 给任何可哈希的值计数
ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));        // 按次数从高到低排序
ids.iter().try_fold(1, |acc, &x| acc.checked_mul(x)); // 溢出时报错的连乘
```
