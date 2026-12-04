# Day 3: Foggy Forest · 第 3 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/3)

## English

Count the squares that have a tree (`#`) on all 4 corners. What's inside a square doesn't matter. Part 1 counts only grid-aligned squares, and part 2 counts squares at any rotation.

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

**Cost.** At most trees × sides, 1,398 × 140. The real input needs 65,879 checks, because sides near the edge are cut short. A full grid would be O(n³). The real map is only 7% trees, so skipping empty starting cells does most of the work.

**Bounds as strict inequalities.** Indexes run 0..w−1, so the far corner `x + l` must be `< w`. Writing the range as `1..(h - y).min(w - x)` bakes both bounds into one place. `l` starts at 1, because side 0 would be a single point.

### Part 2: name the square by one side vector

**Your idea.** Start from the square's top corner. Look down a height `h` for its left and right corners, splitting `h` between them.

**What was right.** The left corner sits `a` below the top and the right corner sits `b` below, with `a + b = h`. So one of them is always in the top half, and the other is in the bottom half.

**Where it broke.** Fixing the left corner high and the right corner low misses the mirror image. Example 2 has its right corner at height 1 and its left corner at height 3.

**The refinement.** Drop `h`, and describe the square by its side from the top corner T to the right-hand corner: `a ≥ 1` right, `b ≥ 0` down. Turn that side 90° to get the rest:

```
          T
        /   \
T+(-b,a)     T+(a,b)          (right, down)
        \   /
    T+(a-b, a+b)
```

```rust
for b in 0..=if tilted { x } else { 0 } {             // b <= x keeps the left corner on the map
    for a in 1..(w - x).min((h - y).saturating_sub(b)) {
        let others = [(y + b, x + a), (y + a, x - b), (y + a + b, x + a - b)];
        count += u64::from(others.iter().all(|&(cy, cx)| tree(cy, cx)));
    }
}
```

**Why each square counts once.**

1. A tilted square (`b ≥ 1`) has exactly one topmost corner, so T is unique.
2. From T, exactly one neighbour lies down and to the right, so `(a, b)` is unique.
3. A grid-aligned square has a flat top. With `b = 0`, T is its top-left corner, which is part 1.

So part 1 is just part 2 with `b` fixed at 0. One function, `count_squares(grid, tilted)`, serves both.

**Cost.** Trees × `b` × `a`: 2,451,013 checks on the real input, still under 0.01 s.

### How to trust it

- **Part 1 oracle:** for every pair of trees on a diagonal, check the other 2 corners, and collect the squares in a set. It agreed on 301 of 301 random maps, including the real input.
- **Part 2 oracle:** try every pair of trees as one side, turn it both ways, and store each square as its set of 4 corners. It agreed on 301 of 301 maps.
- **Hand mutants.** On part 1 they found 2 gaps. Changing `==` to `>=` in the row-length check survived, because no test had a row longer than the first. A `trim_end()` survived too, because `str::lines` already strips `\r\n`. So one test was added, and the dead code was deleted. On part 2, all 7 were caught, including swapping a sign in a corner and turning tilting on for part 1.

### Lessons

- **Anchor, then count.** "Count shapes" often turns into "count points, each with its shape," which kills duplicates for free.
- **Use vectors, not cases.** One side vector `(a, b)` plus a 90° turn covers every rotation, so there's no left-versus-right case split to get wrong.
- **Pick a tie-break for the anchor.** "Topmost corner" is unique for tilted squares, but a flat top has two. "Then leftmost" settles it.
- **Part 1 is often a special case of part 2.** Here a flag that pins `b = 0` turns the general count back into the grid-aligned one.
- **Start loops only from useful cells.** On a sparse grid, `filter(|&x| tree(y, x))` skips 93% of the starting points.
- **A surviving mutant is a finding.** Either a test is missing, or the code is dead.

## 中文

数出 4 个角上都有树（`#`）的正方形，正方形里面是什么都没关系。第 1 部分只数边与网格平行的正方形，第 2 部分可以旋转成任意角度。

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

**开销。** 最多是树的数量 × 边长，即 1,398 × 140。实际输入只需要 65,879 次检查，因为靠近边缘的边长会被截短。如果网格是满的，会是 O(n³)。实际地图只有 7% 是树，所以跳过空地起点就省掉了大部分工作。

**边界写成严格不等式。** 下标是 0..w−1，所以远端的角 `x + l` 必须 `< w`。把范围写成 `1..(h - y).min(w - x)`，两个边界就放在了同一处。`l` 从 1 开始，因为边长 0 只是一个点。

### 第 2 部分：用一条边的向量来表示正方形

**你的思路。** 从正方形最上面的角出发，往下看一个高度 `h`，在 `h` 里分给左角和右角。

**对的地方。** 左角比顶角低 `a`，右角低 `b`，而且 `a + b = h`。所以两个角总是一个在上半部分，一个在下半部分。

**出问题的地方。** 如果固定左角在上、右角在下，就会漏掉镜像的情况。例子 2 里右角高度是 1，左角高度是 3。

**改进。** 去掉 `h`，改用从顶角 T 到右角的那条边来表示正方形：向右 `a ≥ 1`，向下 `b ≥ 0`。把这条边转 90° 就得到其他角：

```
          T
        /   \
T+(-b,a)     T+(a,b)          (向右, 向下)
        \   /
    T+(a-b, a+b)
```

```rust
for b in 0..=if tilted { x } else { 0 } {             // b <= x 保证左角在地图内
    for a in 1..(w - x).min((h - y).saturating_sub(b)) {
        let others = [(y + b, x + a), (y + a, x - b), (y + a + b, x + a - b)];
        count += u64::from(others.iter().all(|&(cy, cx)| tree(cy, cx)));
    }
}
```

**为什么每个正方形只数一次。**

1. 斜的正方形（`b ≥ 1`）只有一个最高的角，所以 T 是唯一的。
2. 从 T 出发，只有一个相邻的角在右下方，所以 `(a, b)` 也是唯一的。
3. 正的正方形顶边是平的。`b = 0` 时，T 是它的左上角，这就是第 1 部分。

所以第 1 部分就是把 `b` 固定为 0 的第 2 部分。一个函数 `count_squares(grid, tilted)` 就能同时算两部分。

**开销。** 树的数量 × `b` × `a`：实际输入需要 2,451,013 次检查，仍然不到 0.01 秒。

### 怎样信任它

- **第 1 部分的对照解：** 对每一对在同一条对角线上的树，检查另外 2 个角，并放进集合里去重。301 张随机地图全部一致，包括实际输入。
- **第 2 部分的对照解：** 把每一对树都当作一条边，往两个方向转，再把每个正方形存成 4 个角的集合。301 张地图全部一致。
- **手动变异。** 第 1 部分找出了 2 个漏洞。把行长度检查里的 `==` 改成 `>=` 后，测试仍然通过，因为没有测试用到比第一行更长的行。`trim_end()` 也能删掉而不被发现，因为 `str::lines` 已经会去掉 `\r\n`。于是加了一个测试，并删掉了这段多余的代码。第 2 部分的 7 个变异全部被抓到，包括把某个角的符号改反，以及让第 1 部分也允许旋转。

### 收获

- **先锚定，再计数。** "数形状"常常可以变成"数点，每个点对应一个形状"，重复问题自然就没有了。
- **用向量，不用分情况。** 一条边的向量 `(a, b)` 加上 90° 旋转就能覆盖所有角度，不需要分左右两种情况，也就不会分错。
- **给锚点定一个平局规则。** 斜的正方形"最高的角"是唯一的，但平顶的有两个。再加一条"取最左边的"就解决了。
- **第 1 部分常常是第 2 部分的特例。** 这里用一个开关把 `b` 固定为 0，通用的计数就退回到只数正的正方形。
- **循环只从有用的格子开始。** 在稀疏网格上，`filter(|&x| tree(y, x))` 跳过了 93% 的起点。
- **存活的变异体就是发现。** 要么缺了测试，要么有多余的代码。
