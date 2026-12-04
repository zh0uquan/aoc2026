# Day 3: Foggy Forest · 第 3 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/3)

## English

Count the grid-aligned squares that have a tree (`#`) on all 4 corners. What's inside a square doesn't matter.

### Part 1: anchor each square at one corner

**Your idea.** For each tree at `(x, y)`, try every side `l` with `x + l < w` and `y + l < h`. Check whether the other 3 corners are trees.

```rust
for l in 1..(h - y).min(w - x) {
    if tree(y, x + l) && tree(y + l, x) && tree(y + l, x + l) {
        count += 1;
    }
}
```

**Why it counts each square exactly once.** Every square has exactly one top-left corner. If you only look right and down from that corner, no square is found twice. This is **anchoring**: name each shape by one special point, so counting shapes becomes counting points.

**Cost.** Trees × sides: 1,398 trees × at most 140 sides is about 200k checks, with O(1) memory beyond the grid. A full grid would be O(n³). The real map is only 7% trees, so skipping empty starting cells does most of the work.

**Bounds as strict inequalities.** Indexes run 0..w−1, so the far corner `x + l` must be `< w`. Writing the range as `1..(h - y).min(w - x)` bakes both bounds into one place. `l` starts at 1, because side 0 would be a single point.

### How to trust it

- An **oracle** counts squares a different way: for every pair of trees on a diagonal, check the other 2 corners, and collect them in a set. Both agreed on 301 of 301 random maps, including the real input.
- **Hand mutants** found 2 gaps. Changing `==` to `>=` in the row-length check survived, because no test had a row longer than the first. A `trim_end()` survived too, because `str::lines` already strips `\r\n`. So one test was added, and the dead code was deleted.

### Lessons

- **Anchor, then count.** "Count shapes" often turns into "count points, each with its shape," which kills duplicates for free.
- **Start loops only from useful cells.** On a sparse grid, `filter(|&x| tree(y, x))` skips 93% of the starting points.
- **A surviving mutant is a finding.** Either a test is missing, or the code is dead.

## 中文

数出 4 个角上都有树（`#`）、且边与网格平行的正方形。正方形里面是什么都没关系。

### 第 1 部分：用一个角来锚定正方形

**你的思路。** 对每棵位于 `(x, y)` 的树，尝试所有满足 `x + l < w` 且 `y + l < h` 的边长 `l`，检查另外 3 个角是不是都是树。

```rust
for l in 1..(h - y).min(w - x) {
    if tree(y, x + l) && tree(y + l, x) && tree(y + l, x + l) {
        count += 1;
    }
}
```

**为什么每个正方形只数一次。** 每个正方形都只有一个左上角。如果只从这个角向右、向下看，就不会重复数到同一个正方形。这叫**锚定**：用一个特殊的点来代表每个形状，于是"数形状"就变成了"数点"。

**开销。** 树的数量 × 边长：1,398 棵树 × 最多 140 种边长，大约 20 万次检查，除了网格本身只用 O(1) 内存。如果网格是满的，会是 O(n³)。实际地图只有 7% 是树，所以跳过空地起点就省掉了大部分工作。

**边界写成严格不等式。** 下标是 0..w−1，所以远端的角 `x + l` 必须 `< w`。把范围写成 `1..(h - y).min(w - x)`，两个边界就放在了同一处。`l` 从 1 开始，因为边长 0 只是一个点。

### 怎样信任它

- 用**对照解**（oracle）换一种方式数：对每一对在同一条对角线上的树，检查另外 2 个角，并放进集合里去重。两种方法在 301 张随机地图上全部一致，包括实际输入。
- **手动变异**找出了 2 个漏洞。把行长度检查里的 `==` 改成 `>=` 后，测试仍然通过，因为没有测试用到比第一行更长的行。`trim_end()` 也能删掉而不被发现，因为 `str::lines` 已经会去掉 `\r\n`。于是加了一个测试，并删掉了这段多余的代码。

### 收获

- **先锚定，再计数。** "数形状"常常可以变成"数点，每个点对应一个形状"，重复问题自然就没有了。
- **循环只从有用的格子开始。** 在稀疏网格上，`filter(|&x| tree(y, x))` 跳过了 93% 的起点。
- **存活的变异体就是发现。** 要么缺了测试，要么有多余的代码。
