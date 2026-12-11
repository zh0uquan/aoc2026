# Day 8: Word Pass · 第 8 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/8)

## English

A seed grows step by step. Step N takes the N letters starting at letter N and writes them backwards at the end. Part 1 reads a 16-letter password starting at letter 1626. Part 2 reads it 10¹⁴ letters later.

### Part 1: trace each letter back to the seed

**Your idea: a pointer.** Never build the string. For each password letter, point back to the earlier letter it was copied from, and repeat until you land in the seed.

**Where a letter came from** (counting from 0, seed length `L`):

| Fact | Formula |
|---|---|
| Step N's block starts at | `L + (N−1)N/2` |
| Letter k of that block (k = 0 … N−1) copies | letter `2N − 2 − k` |
| Which step wrote letter i | the largest `t = N − 1` with `t(t+1)/2 ≤ i − L` |

```rust
while i >= base {
    let d = i - base;
    let t = ((8 * d + 1).isqrt() - 1) / 2;   // step N = t + 1 wrote letter i
    let k = d - t * (t + 1) / 2;             // position inside that step's block
    i = 2 * t - k;                           // the letter it was copied from
}
seed[i as usize]
```

**Why the integer square root works.** `t(t+1)/2 ≤ d` is the same as `(2t+1)² ≤ 8d+1`. So `t = (⌊√(8d+1)⌋ − 1) / 2`.

**Why it's fast.** Letter i was written around step `√(2i)`, and it copies a letter near `2N`. So each jump goes from i to about `2√(2i)`, which shrinks very fast:

| Index | Jumps to the seed |
|---|---|
| ~1,626 (real input) | 3 or 4 |
| ~10¹⁸ | at most 7 |

**A seed must have at least 2 letters.** Step 2 copies letters 2 and 3, but a 1-letter seed has only 2 letters after step 1.

### Part 2: 10¹⁴ letters later

Part 2 adds 100,000,000,000,000 to the start. You guessed that before seeing it.

**Your idea: maybe there's a repeating pattern.** There isn't one. No window of 2,000 or 4,000 letters repeats, and the letter counts are uneven (15,406 to 35,040 in the first 200,000). Each step copies a longer piece from a later spot, so nothing fixed can repeat.

**The pattern that does exist is the trace-back rule.** The part 1 code needed no change. Building the string would take 10¹⁴ bytes, about 100 TB. Tracing takes about 6 jumps per letter.

### How to trust it

- **A slow version in the tests** grows the string exactly as the puzzle says. Every one of the first 5,000 letters matches for 4 seeds, and so does every letter of the example's 71-letter string.
- **Hand mutants:** all 7 were caught, including an off-by-one in the jump and in the 1-based start.

### Lessons

- **Follow the copy back.** When each new piece copies an older piece, a letter's origin is a short chain of jumps. You don't need the whole string.
- **Triangular numbers invert with a square root.** `t(t+1)/2 ≤ d` gives `t` in O(1), with no search.
- **Shrinking jumps mean almost no work.** `i → 2√(2i)` reaches the seed in a handful of steps, even from 10¹⁸.
- **Keep the slow version as a test.** It's the easiest way to trust the fast one.
- **Check a hunch for a pattern before you count on it.** Look for a repeat in a window, and compare letter counts. Here neither showed a pattern.
- **Pick the method that ignores the size.** Trace-back made part 2 a one-line change.

## 中文

一个种子字符串一步一步变长。第 N 步取从第 N 个字母开始的 N 个字母，倒过来写到末尾。第 1 部分要读出从第 1626 个字母开始、长度为 16 的密码。第 2 部分要读往后 10¹⁴ 个字母的密码。

### 第 1 部分：把每个字母追溯回种子

**你的思路：指针。** 不构造整个字符串。对每个密码字母，指回它是从哪个更早的字母复制来的，重复直到落在种子里。

**一个字母从哪里来**（从 0 开始计数，种子长度为 `L`）：

| 事实 | 公式 |
|---|---|
| 第 N 步那一段的起点 | `L + (N−1)N/2` |
| 那一段的第 k 个字母（k = 0 … N−1）复制自 | 第 `2N − 2 − k` 个字母 |
| 第 i 个字母是哪一步写的 | 满足 `t(t+1)/2 ≤ i − L` 的最大 `t = N − 1` |

```rust
while i >= base {
    let d = i - base;
    let t = ((8 * d + 1).isqrt() - 1) / 2;   // 第 N = t + 1 步写了第 i 个字母
    let k = d - t * (t + 1) / 2;             // 在那一步那一段里的位置
    i = 2 * t - k;                           // 它复制自哪个字母
}
seed[i as usize]
```

**为什么用整数平方根。** `t(t+1)/2 ≤ d` 等价于 `(2t+1)² ≤ 8d+1`。所以 `t = (⌊√(8d+1)⌋ − 1) / 2`。

**为什么很快。** 第 i 个字母大约是在第 `√(2i)` 步写的，而它复制的是第 `2N` 个字母附近。所以每跳一次，i 就变成大约 `2√(2i)`，缩小得非常快：

| 位置 | 跳回种子的次数 |
|---|---|
| ~1,626（实际输入） | 3 或 4 |
| ~10¹⁸ | 最多 7 |

**种子至少要有 2 个字母。** 第 2 步要复制第 2、3 个字母，但 1 个字母的种子在第 1 步之后只有 2 个字母。

### 第 2 部分：往后 10¹⁴ 个字母

第 2 部分要把起点加上 100,000,000,000,000。你在看到题目之前就猜到了这一点。

**你的思路：也许有重复的规律。** 其实没有。2,000 或 4,000 个字母的窗口都不会重复，而且字母的数量也不均匀（前 200,000 个字母里，每种从 15,406 到 35,040 个不等）。每一步都从更靠后的位置复制更长的一段，所以不会有固定的内容一直重复。

**真正存在的规律就是"往回追溯"的规则。** 第 1 部分的代码不用改。构造整个字符串需要 10¹⁴ 字节，大约 100 TB。往回追溯每个字母只要大约 6 跳。

### 怎样信任它

- **测试里的慢版本**完全按题目的方法让字符串变长。4 个种子的前 5,000 个字母全部一致，例子里 71 个字母的字符串也每个都一致。
- **手动变异：** 7 个全部被抓到，包括跳转公式和"从 1 开始计数"里的差一错误。

### 收获

- **沿着复制关系往回走。** 如果每段新内容都是复制旧内容，一个字母的来源就是一条很短的跳转链，不需要整个字符串。
- **三角数可以用平方根反解。** 由 `t(t+1)/2 ≤ d` 能在 O(1) 内求出 `t`，不用搜索。
- **每跳一次都缩小，就几乎没有工作量。** `i → 2√(2i)` 只需要几步就能回到种子，哪怕是从 10¹⁸ 开始。
- **把慢版本留作测试。** 这是信任快版本最简单的方法。
- **觉得有规律时，先检查再依赖它。** 找一个窗口看有没有重复，再比较字母的数量。这里两种检查都没发现规律。
- **选择和规模无关的方法。** 往回追溯让第 2 部分只改了一行。
