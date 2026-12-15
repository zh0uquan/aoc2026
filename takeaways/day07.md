# Day 7: Lava Flows · 第 7 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/7)

## English

Each line places a named spot in one of 3 ways: at fixed numbers, a step away from another name, or halfway between two names. Lines can use names that are defined later. Part 1 asks where `SHOVEL` is. Part 2 asks where `X` is, which only all the lines together can fix.

### Part 1: place names in rounds

**Your first idea: a formula library to compute, and nom to parse.** Both were left out after a look at the input:

| Finding on the real input | Number |
|---|---|
| Lines | 795 (122 `at`, 332 `from`, 341 `between`) |
| Names that appear more than once | 183, all consistent |
| Halfway spots that aren't whole | 0 |
| Rounds until nothing new | 12 |

Each name comes from names already known, by copying, adding or halving. That's a chain of lookups, not equations to solve. And 3 line shapes are covered by `split_once`.

**The rounds.** Sweep every line. Place each name whose inputs are known. Repeat until a round places nothing new.

```rust
loop {
    let mut placed = false;
    for &(name, ref rule) in lines {
        let Some(spot) = place(name, rule, &spots) else { continue };
        match spots.get(name) {
            Some(&known) => assert!(known == spot, "lines disagree about {name}"),
            None => { spots.insert(name, spot); placed = true; }
        }
    }
    if !placed { return spots; }
}
```

**Why it ends, and why it's right.**

1. Each round either places at least one new name or stops. There are only so many names.
2. A name is placed only from names already placed, so every spot comes from real data.
3. A name given twice is checked against itself, which catches a contradiction.
4. Names that depend on a loop with no fixed spot are never placed. If SHOVEL is one of them, the code says so.

**Cost.** At most `rounds × lines` = 12 × 795 checks here. In the worst case, a chain written backwards, it takes one round per link: O(lines²). A search that starts from SHOVEL and caches each name would be O(lines), but it needs to handle names defined more than once.

### Part 2: solve every line at once

The treasure is under "a giant X", the place named `X`. No line places it. It appears once, in `FRJKTS is -112,-25 from X`.

**Why going line by line fails here**

| Method | Names placed | Finds X? |
|---|---|---|
| Forward rounds (part 1) | 245 | ✗ |
| Forward and backward, one line at a time | 316 | ✗ |
| All lines at once, as equations | 795 rank | ✓ |

The lines that fix X form loops with no single line to start from. Pin X anywhere, and no line ever disagrees. Only solving them together shows that one value works.

**Your idea: a linear algebra library.** Each line is one equation, the same for x and for y:

| Line | Row of A · spots = b |
|---|---|
| `N is at p` | N = p |
| `N is d from F` | N − F = d |
| `N is between P and Q` | 2N − P − Q = 0 |

That's 795 equations and 893 unknowns, so most names stay free. With nalgebra:

1. **Solve.** The pseudo-inverse `A⁺` gives the shortest solution, `A⁺ b`.
2. **Check it solves the lines.** The leftover `|A·solution − b|` must be about 0, or the lines contradict.
3. **Check X is fixed.** `A⁺A` projects onto the space of what the lines pin down. X is fixed exactly when entry `(X, X)` is 1. Then every solution gives X the same value.
4. **Round.** The value must be a whole number.

**A float trap.** nalgebra's SVD (the decomposition behind `A⁺`) of the wide 795 × 893 matrix left a leftover of 268. Taking the pseudo-inverse of the tall `Aᵀ` instead, then transposing, left under 10⁻⁶. An exact-fraction elimination in Python gave the same 13630,11827.

**Cost.** A dense SVD of 795 × 893 takes about 2 s in release. A sparse or exact elimination would be faster, but this is fast enough.

### How to trust it

- **Part 2 tests:** a name only the equations can fix (`M at 2,2`, `M between X and Y`, `Y +2,+0 from X` gives X = 1,2), agreement with part 1 on the example, a name used twice in one line, and a contradiction, a free name, a missing name and a half spot.
- **Part 2 hand mutants.** Setting a coefficient instead of adding to it survived until the "used twice" test was added.
- Tests: the example and each of its steps, each line kind from the puzzle text, repeat lines that agree or disagree, an odd halfway gap, a loop with no fixed spot, blank lines and CRLF, and bad input.
- A separate Python check gives the same answer.
- **Hand mutants.** 2 of 7 survived until tests were added: checking only `x` for an odd halfway gap, and removing the blank-line filter.

### Lessons

- **Look at the input before picking tools.** A formula library would have been the right tool for equations. This input only has lookups.
- **Repeat until nothing changes.** It's a simple way to solve "values that depend on other values" when the order is unknown.
- **When data is given twice, check that it agrees.** It's free validation.
- **Ignore what you don't need.** 893 names are mentioned, and only 245 can be placed. The rest don't matter for SHOVEL.
- **Local rules can miss what a system fixes.** When values hang in loops, solve all equations together.
- **"Fixed" is a row-space question.** With more unknowns than equations, check `(A⁺A)[i][i] = 1` before trusting a value.
- **Floats need a check, not trust.** Measure the leftover, and confirm with an exact method once.

## 中文

每一行用 3 种方式之一给一个名字定位置：固定的坐标、离另一个名字一步、或者在两个名字的正中间。一行里可以用到后面才定义的名字。第 1 部分问 `SHOVEL` 在哪里。第 2 部分问 `X` 在哪里，只有把所有行放在一起才能确定它。

### 第 1 部分：一轮一轮地给名字定位置

**你最初的思路：用公式库来计算，用 nom 来解析。** 看过输入之后，这两个都没用上：

| 实际输入的情况 | 数值 |
|---|---|
| 行数 | 795（122 行 `at`、332 行 `from`、341 行 `between`） |
| 出现不止一次的名字 | 183 个，全部一致 |
| 不是整数的中点 | 0 |
| 直到没有新名字的轮数 | 12 |

每个名字都是从已知的名字算出来的：照抄、相加或取一半。这是一串查找，不是要解的方程。而且 3 种行的格式用 `split_once` 就能解析。

**一轮一轮地做。** 扫一遍所有行。只要某个名字需要的名字都已知，就给它定位置。重复，直到某一轮没有定出任何新名字。

```rust
loop {
    let mut placed = false;
    for &(name, ref rule) in lines {
        let Some(spot) = place(name, rule, &spots) else { continue };
        match spots.get(name) {
            Some(&known) => assert!(known == spot, "lines disagree about {name}"),
            None => { spots.insert(name, spot); placed = true; }
        }
    }
    if !placed { return spots; }
}
```

**为什么会结束，为什么是对的。**

1. 每一轮要么至少定出一个新名字，要么就停。名字的数量是有限的。
2. 只用已经定好的名字去定新名字，所以每个位置都来自真实数据。
3. 一个名字被给了两次时，会互相核对，矛盾就会被发现。
4. 依赖于一个没有固定点的环的名字，永远不会被定出来。如果 SHOVEL 是其中之一，代码会直接报错。

**开销。** 最多是 `轮数 × 行数`，这里是 12 × 795 次检查。最坏情况是链条倒着写，每一环要一轮：O(行数²)。如果从 SHOVEL 出发往回搜索并缓存每个名字，就是 O(行数)，但要处理同一个名字被定义多次的情况。

### 第 2 部分：把所有行一起解

宝藏埋在"一个巨大的 X"下面，也就是名叫 `X` 的地方。没有一行给出它的位置。它只出现一次：`FRJKTS is -112,-25 from X`。

**为什么一行一行地做找不到它**

| 方法 | 定出的名字 | 能找到 X？ |
|---|---|---|
| 正向一轮一轮（第 1 部分） | 245 | ✗ |
| 正向和反向，每次一行 | 316 | ✗ |
| 所有行一起当方程解 | 秩 795 | ✓ |

确定 X 的那些行形成了环，没有哪一行能作为起点。把 X 放在任何地方，都不会有哪一行冲突。只有把它们一起解，才能看出只有一个值行得通。

**你的思路：用线性代数库。** 每一行就是一个方程，x 和 y 用同一个：

| 行 | A · 位置 = b 中的一行 |
|---|---|
| `N is at p` | N = p |
| `N is d from F` | N − F = d |
| `N is between P and Q` | 2N − P − Q = 0 |

一共 795 个方程、893 个未知数，所以大多数名字仍然不确定。用 nalgebra：

1. **求解。** 伪逆 `A⁺` 给出最短的解 `A⁺ b`。
2. **检查它满足所有行。** 剩余量 `|A·解 − b|` 必须约等于 0，否则说明这些行互相矛盾。
3. **检查 X 是确定的。** `A⁺A` 会投影到"这些行能确定的部分"上。只有当 `(X, X)` 这个元素等于 1 时，X 才是确定的，这时所有解里 X 的值都一样。
4. **取整。** 这个值必须是整数。

**浮点数的坑。** 对宽的 795 × 893 矩阵做 nalgebra 的 SVD（求 `A⁺` 用的分解），剩余量是 268。改成对高的 `Aᵀ` 求伪逆再转置，剩余量就小于 10⁻⁶。用 Python 做精确分数消元，也得到同样的 13630,11827。

**开销。** 在 release 下，对 795 × 893 的稠密矩阵做 SVD 大约 2 秒。稀疏或精确的消元会更快，但现在已经够快了。

### 怎样信任它

- **第 2 部分的测试：** 只能靠方程确定的名字（`M at 2,2`、`M between X and Y`、`Y +2,+0 from X` 得出 X = 1,2）、在例子上和第 1 部分一致、一行里同一个名字用了两次，以及矛盾、不确定的名字、不存在的名字和半格位置。
- **第 2 部分的手动变异。** 把"系数相加"改成"系数直接赋值"后测试仍然通过，直到加了"用了两次"的测试。
- 测试：题目的例子和它的每一步、题目里每种行的例子、一致或矛盾的重复行、奇数间距的中点、没有固定点的环、空行和 CRLF，以及错误输入。
- 另写的 Python 检查得到同样的答案。
- **手动变异。** 7 个里有 2 个在加测试之前没被抓到：中点只检查 `x` 是否为奇数，以及删掉空行过滤。

### 收获

- **先看输入，再选工具。** 如果是方程，公式库是对的工具。这份输入只有查找。
- **重复直到不再变化。** 当值依赖于其他值、而顺序未知时，这是一种简单的做法。
- **数据给了两次，就核对是否一致。** 这是免费的校验。
- **不需要的就忽略。** 输入提到了 893 个名字，只有 245 个能定出位置。其余的和 SHOVEL 无关。
- **局部规则可能找不到整个方程组能确定的东西。** 当值挂在环上时，要把所有方程一起解。
- **"确定"是行空间的问题。** 未知数比方程多时，先检查 `(A⁺A)[i][i] = 1`，再相信这个值。
- **浮点数要检查，不能直接相信。** 测一下剩余量，再用精确方法确认一次。
