# Day 5: Rhythmic Factory · 第 5 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/5)

## English

A microwave screen starts at 0. Each button changes the number: append digits, multiply, divide, replace digits, rewrite in octal, or delete the last digit. Part 1 sums every distinct number reachable in at most 3 presses. Part 2 allows any number of presses on a 4-digit screen.

### Part 1: search by levels

**Your call: there's no clever algorithm, just try everything.** With 9 buttons and 3 presses, that's 9 + 81 + 729 = 819 presses at most.

```rust
let mut seen = HashSet::from([0]);
let mut frontier = vec![0];
for _ in 0..presses {
    frontier = frontier
        .iter()
        .flat_map(|&v| buttons.iter().map(move |b| press(b, v)))
        .filter(|&v| seen.insert(v))   // keep only numbers new at this level
        .collect();
}
```

This is **breadth-first search** (BFS, search by levels): level `k` holds the numbers first reached with `k` presses.

**Why skipping repeats is safe.** If a number was already reached with fewer presses, it was expanded then, with more presses left. Everything it could reach now, it already reached then. On the real input, skipping cuts the work from 819 presses to 162, and the answer stays the same: 85 numbers, summing to 23,444.

### Part 2: any number of presses, on a 4-digit screen

A press that would show more than 4 digits does nothing. There's no press limit, so the search must stop on its own.

**Your idea: cache, so nothing is computed twice.** The `seen` set from part 1 is exactly that cache. What a number can reach next depends only on the number itself, not on how you got there. So each number needs to be expanded only once.

**Why it ends.** The screen can show only 0 to 9,999, so there are at most 10,000 numbers. Every level adds new numbers or nothing. When a level adds nothing, the search stops.

```rust
for _ in 0..presses {          // part 2 passes usize::MAX
    if frontier.is_empty() {
        break;                 // no new numbers: everything reachable is found
    }
    // ... same level step as part 1
}
```

**One search, two screens.** `press()` returns `None` when a number won't fit a `u64`. Each part wraps it:

| Part | Wrapper | Too-big press |
|---|---|---|
| 1 | `press_unlimited` | Panics (no real screen limit) |
| 2 | `press_limited` | Keeps the old value (over 9,999, or doesn't fit) |

**Real input:**

| Fact | Value |
|---|---|
| Numbers reached | 8,698 of 10,000 |
| Presses made | 78,282 (9 buttons × 8,698 numbers) |
| Deepest new number | 13 presses |
| Time | under 0.01 s |

### Modeling the buttons

- **Keep digit buttons as strings.** Append and replace work on digits, not values: `[07]` appends two digits, and `[12->9]` replaces a 2-digit run. Parse only `*A` and `/A` into numbers.
- **One rule covers two cases.** "Append A, but replace a 0 display" is just `format!("{value}{a}")` read back as a number: `"0" + "7"` reads as 7.
- **Leading zeros vanish when read back.** `[1->0]` on 101 gives `"000"`, which is 0.
- **Backspace is `value / 10`.** A single digit goes to 0, and 0 stays 0, with no special case.
- **Octal** is `format!("{value:o}")` read back as decimal.

### How to trust it

- Tests come straight from the puzzle text: every button example, plus the exact set of the 22 listed numbers, not just their sum of 4,268.
- **Hand mutants.** One found a missing test: removing the empty-string check in `digits()` survived until tests for `[]` and `[1->]` were added. Another survived for a good reason: not skipping repeats changes the work, never the result. That's an **equivalent mutant**, a change no test can catch because the behavior is the same.
- **Part 2 mutants.** Sending a too-big press to 0 instead of keeping the old value survived. The reachable set can't tell them apart, since 0 is always already seen. A direct test of the puzzle's 4096 → 8192 → 8192 example killed it. Removing the `break` made the search run forever, which the test timeout caught.
- **Part 2 cross-check:** a separate Python search gave the same 40,914,088.

### Lessons

- **Small search spaces don't need cleverness.** Count the cases first: 819 presses means just try them.
- **BFS with a seen set** gives "reachable in at most k steps" and removes repeat work.
- **Model data the way the operations see it.** Digits as strings for digit operations, numbers for arithmetic.
- **A surviving mutant is either a missing test or an equivalent change.** Decide which before adding a test.
- **Cache on the state, if the future depends only on the state.** Here the state is the number on the screen, so a seen set is a complete cache.
- **A bounded state space ends an unbounded search.** At most 10,000 screens means "any number of presses" still stops.
- **Some results hide in the set.** If a wrong value is one you've already seen, only a direct test can catch it.

## 中文

微波炉的屏幕从 0 开始。每个按钮都会改变这个数：追加数字、乘、除、替换数字、改写成八进制，或者删掉最后一位。第 1 部分要求把最多按 3 次能得到的所有不同的数加起来。第 2 部分按多少次都可以，但屏幕只有 4 位。

### 第 1 部分：按层搜索

**你的判断：没有巧妙的算法，全部试一遍就行。** 9 个按钮按 3 次，最多是 9 + 81 + 729 = 819 次按键。

```rust
let mut seen = HashSet::from([0]);
let mut frontier = vec![0];
for _ in 0..presses {
    frontier = frontier
        .iter()
        .flat_map(|&v| buttons.iter().map(move |b| press(b, v)))
        .filter(|&v| seen.insert(v))   // 只保留这一层新出现的数
        .collect();
}
```

这就是**广度优先搜索**（BFS，按层搜索）：第 `k` 层是第一次用 `k` 次按键得到的数。

**为什么跳过重复的数是安全的。** 如果一个数之前用更少的按键就得到过，那时它已经被展开过，而且剩下的按键次数更多。它现在能得到的数，那时都已经得到了。在实际输入上，跳过重复让工作量从 819 次按键降到 162 次，答案不变：85 个数，总和 23,444。

### 第 2 部分：按多少次都可以，但屏幕只有 4 位

如果按下按钮后会超过 4 位，这次按键就什么也不做。按键次数没有上限，所以搜索必须自己停下来。

**你的思路：用缓存，避免重复计算。** 第 1 部分的 `seen` 集合就是这个缓存。一个数接下来能到哪些数，只取决于这个数本身，和怎么到达它无关。所以每个数只需要展开一次。

**为什么会结束。** 屏幕只能显示 0 到 9,999，最多 10,000 个数。每一层要么加入新的数，要么什么都不加。某一层没有新的数时，搜索就停止。

```rust
for _ in 0..presses {          // 第 2 部分传入 usize::MAX
    if frontier.is_empty() {
        break;                 // 没有新的数：能到达的都找到了
    }
    // ... 和第 1 部分一样的一层搜索
}
```

**一个搜索，两种屏幕。** `press()` 在结果放不进 `u64` 时返回 `None`。两部分各自包一层：

| 部分 | 包装函数 | 按键结果太大时 |
|---|---|---|
| 1 | `press_unlimited` | panic（没有真正的屏幕限制） |
| 2 | `press_limited` | 保持原来的值（超过 9,999，或放不进 u64） |

**实际输入：**

| 项目 | 数值 |
|---|---|
| 到达的数 | 8,698 个（共 10,000 个） |
| 按键次数 | 78,282（9 个按钮 × 8,698 个数） |
| 最深的新数 | 13 次按键 |
| 用时 | 不到 0.01 秒 |

### 怎样表示按钮

- **数字按钮保持字符串。** 追加和替换是对数字位操作，而不是对数值：`[07]` 追加两位，`[12->9]` 替换两位连续的数字。只有 `*A` 和 `/A` 需要转成数。
- **一条规则覆盖两种情况。** "追加 A，但屏幕是 0 时直接换成 A"其实就是 `format!("{value}{a}")` 再读回成数：`"0" + "7"` 读出来就是 7。
- **读回时前导零会消失。** 101 按 `[1->0]` 得到 `"000"`，也就是 0。
- **退格就是 `value / 10`。** 一位数变成 0，0 还是 0，不需要特殊处理。
- **八进制**就是 `format!("{value:o}")`，再当成十进制读回。

### 怎样信任它

- 测试直接来自题目原文：每个按钮的例子，以及题目列出的那 22 个数的完整集合，而不只是它们的和 4,268。
- **手动变异。** 有一个找出了缺失的测试：删掉 `digits()` 里的空字符串检查后，测试仍然通过，直到加上 `[]` 和 `[1->]` 的测试。另一个存活是有原因的：不跳过重复的数只会改变工作量，不会改变结果。这叫**等价变异体**：行为完全一样，所以没有测试能抓到它。
- **第 2 部分的变异。** 把"按键太大时保持原值"改成"变成 0"，测试仍然通过。因为 0 总是已经见过的数，到达集合分辨不出两者。用题目里 4096 → 8192 → 8192 的例子直接测试，就抓到了它。删掉 `break` 会让搜索永远不停，测试超时抓到了它。
- **第 2 部分的交叉验证：** 另写的 Python 搜索也得到 40,914,088。

### 收获

- **搜索空间小就不需要巧妙的方法。** 先数一下情况有多少：819 次按键，直接全试。
- **带"已见集合"的 BFS** 能求出"最多 k 步能到达的所有状态"，还能去掉重复的工作。
- **按操作的需要来表示数据。** 对数字位的操作用字符串，算术用数。
- **存活的变异体要么是缺了测试，要么是等价的改动。** 先判断是哪一种，再决定要不要加测试。
- **如果未来只取决于状态，就按状态缓存。** 这里的状态就是屏幕上的数，所以一个"已见集合"就是完整的缓存。
- **有限的状态空间能让无限的搜索停下来。** 屏幕最多 10,000 种，所以"按多少次都可以"也会结束。
- **有些错误藏在集合里。** 如果错误的值恰好是已经见过的，只有直接测试才能发现。
