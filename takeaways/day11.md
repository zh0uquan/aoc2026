# Day 11: Sprawling Warehouse · 第 11 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/11)

## English

A tiny machine has one number, `acc`. The program is a list of lines, and each line either adds X (`acc = acc + X`) or replaces acc with X minus acc (`acc = X - acc`). A line may carry a condition, `if acc < Y` or `if acc > Y`, and then runs only when that holds. Start with acc = 2026, run every line once from top to bottom, and read acc. Part 2 runs it the other way: count every starting ID, including negative ones, that the program turns into 2026.

### Part 1: just run it

**Your idea: it's simple, just run it.** The program has no jumps or loops. Each line runs at most once, in order. So one pass over the lines is the whole answer.

| Line | acc before | Runs? | acc after |
|---|---|---|---|
| `acc = acc + -3` | 11 | yes | 8 |
| `acc = 93 - acc` | 8 | yes | 85 |
| `acc = acc + 10 if acc < 100` | 90 | 90 < 100, yes | 100 |
| same line again | 100 | 100 < 100, no | 100 |

**The details that matter.**

- **Conditions are strict.** `acc < 100` is false at exactly 100. The tests check both sides of each bound.
- **`X - acc` is not `acc - X`.** It flips the sign of acc and then shifts it. That is easy to get backwards.
- **Numbers are big.** The input has values near 7.8 × 10¹³, so acc is an `i64`, and every add and subtract is checked. A release build would wrap silently on overflow.

**Parsing, with nom (your choice).** Each line is an action, then an optional condition. nom lets the code read like that format:

```rust
// acc = acc + X   or   acc = X - acc
preceded(tag("acc = "), alt((
    map(preceded(tag("acc + "), i64), Op::Add),
    map(terminated(i64, tag(" - acc")), Op::SubFrom),
)))
// nothing, or  if acc < Y  or  if acc > Y
opt(preceded(tag(" if acc "), alt((below, above))))
```

| nom piece | Meaning |
|---|---|
| `tag("acc = ")` | this exact text |
| `i64` | a whole number, maybe negative |
| `preceded(a, b)` | a then b, keep b |
| `terminated(a, b)` | a then b, keep a |
| `alt((a, b))` | a, or else b |
| `opt(a)` | a, or nothing |
| `all_consuming(a)` | a, and nothing left over |

`all_consuming` matters: without it, `acc = acc + 1 if acc <` would read the action and quietly ignore the broken rest. Anything that doesn't fit panics and shows the line. With only 2 actions and 3 conditions, nom isn't shorter than splitting strings. It pays off once a format has more kinds of lines or nesting.

**Cost.** One pass: O(lines). 177 lines run instantly.

### Part 2: count with ranges, not IDs

**Whose idea.** You asked for one, so this method is the agent's.

**Why it is hard.** Lines like `acc = 10 - acc if acc > 5` fold the number line: 6 lands on 4, and so does 4 itself. Each fold can double the IDs that reach a value. Two plain ways failed on the real input:

| Way | What it tracks | Size it reached |
|---|---|---|
| Backward from 2026 | every ID that works | 8.8 million after 90 of 177 lines |
| Forward from all IDs | a piece of the map per run of IDs | 1.7 million after 70 lines |
| **Forward, values with counts** | ranges of values, each with a count | **126 at most** |

**The idea.** Think of every value as a box with a number in it: how many starting IDs land in that box. At the start, every box holds 1. Each line moves whole ranges of boxes. Where moved ranges land on top of each other, add the numbers. At the end, read the box at 2026.

**Walk-through.** Target 3:

```text
acc = 10 - acc if acc > 5
acc = acc + 3 if acc < 2
acc = 8 - acc if acc > 4
```

| After | Ranges (value: count) |
|---|---|
| start | everything: 1 |
| line 1 | ..4: 2 · 5: 1 (6.. folded onto ..4) |
| line 2 | ..1: 2 · 2..4: 4 · 5: 1 (−1..1 moved onto 2..4) |
| line 3 | ..1: 2 · 2: 4 · **3: 5** · 4: 4 (5 folded onto 3) |

So 5 IDs give 3. Trying every ID finds the same 5: 0, 3, 5, 7, 10.

**Each line, step by step.**

1. **Split** each range at the line's condition into the part that runs and the part that stays.
2. **Move** the part that runs: shift it by X, or flip it to X − v. A flip turns the ends around, so take the min and max.
3. **Merge** all the ranges: sort their start and end points, sweep once, and add counts where they overlap. Drop gaps with count 0, and join touching ranges with the same count.

**Why the start range can be finite.** IDs are unbounded, but each line changes |acc| by at most |X|. So an ID farther from 0 than (sum of all |X|) + |target| ends too far away to hit the target. The search starts with just that range. Values stay below about 10¹⁷, so `i128` holds them safely.

**Why it is correct.** Each line sends every ID to exactly one place, and a range moves as a block because every line adds or flips. So the count in each box is exactly how many IDs are there now. Merging only adds counts that land on the same values.

**Why it is fast.** New range edges appear only at condition values and where moved ranges land. Most lines cut few ranges, so the list stays small: 126 ranges at most, and 3 ms for the whole input.

### How to trust it

- Tests check the 12-line example (3545), the puzzle's small steps (85, then 100 and a skipped second run), both sides of `<` and `>`, every line form, both overflow paths and 5 kinds of bad lines.
- A separate Python run gives the same answer.
- Mutation testing killed all 5 mutants. 10 hand mutants also all failed a test, among them `<` → `<=`, swapping `X - acc` for `acc - X`, and skipping the condition.
- Part 2 tests check the example (40), the walk-through (5, 4 and 0), single shifts and flips (1), a far-out ID moving onto the target, and `merge` by itself. They also compare the counts with trying every ID within 30,000, on 10 targets.
- A separate Python version gives the same real answer. It also matches listing every ID exactly on the last 10 to 65 lines.
- After part 2, mutation testing killed all 41 mutants. 2 of 15 hand mutants survived at first: keeping zero-count gaps, and making empty ranges when two ranges start at the same value. Neither changed an answer. A direct `merge` test now catches both.

### Lessons

- **Check for jumps first.** A program with no jumps runs in one pass, and it needs no loop detection.
- **Test both sides of every bound.** Strict versus non-strict is the most common slip.
- **Big inputs need checked math.** Use `checked_add` and `checked_sub` so an overflow panics instead of giving a wrong answer.
- **Count, don't list.** When you only need how many, keep ranges with a count. Folds then add counts instead of doubling a list.
- **Bound the unbounded.** Find how far a value can move in total. That turns "every integer" into one finite range.
- **When both directions blow up, change what you track.** Backward and forward both grew to millions. Tracking values with counts, instead of IDs or pieces, stayed at 126.

## 中文

一台很小的机器只有一个数，叫 `acc`。程序是一行一行的指令，每行要么加上 X（`acc = acc + X`），要么把 acc 换成 X 减 acc（`acc = X - acc`）。一行后面可以带一个条件：`if acc < Y` 或 `if acc > Y`，只有条件成立时才执行。acc 从 2026 开始，从上到下每行执行一次，最后读出 acc。第 2 部分反过来问：有多少个起始 ID（负数也算）经过程序后会变成 2026？

### 第 1 部分：直接运行

**你的思路：很简单，直接运行。** 程序里没有跳转，也没有循环。每行按顺序最多执行一次。所以从头到尾走一遍就是答案。

| 指令 | 之前的 acc | 执行吗？ | 之后的 acc |
|---|---|---|---|
| `acc = acc + -3` | 11 | 执行 | 8 |
| `acc = 93 - acc` | 8 | 执行 | 85 |
| `acc = acc + 10 if acc < 100` | 90 | 90 < 100，执行 | 100 |
| 同一行再来一次 | 100 | 100 < 100 不成立，跳过 | 100 |

**要注意的细节。**

- **条件是严格的。** acc 正好等于 100 时，`acc < 100` 不成立。测试检查了每个边界的两侧。
- **`X - acc` 不是 `acc - X`。** 它先把 acc 变号，再加上 X。这里很容易写反。
- **数字很大。** 输入里有接近 7.8 × 10¹³ 的数，所以 acc 用 `i64`，每次加减都检查溢出。release 版本溢出时会悄悄绕回去，给出错的答案。

**解析：用 nom（你的选择）。** 每一行是一个操作，后面可能跟一个条件。用 nom 写，代码读起来就像这个格式本身：

```rust
// acc = acc + X   或   acc = X - acc
preceded(tag("acc = "), alt((
    map(preceded(tag("acc + "), i64), Op::Add),
    map(terminated(i64, tag(" - acc")), Op::SubFrom),
)))
// 没有条件，或  if acc < Y，或  if acc > Y
opt(preceded(tag(" if acc "), alt((below, above))))
```

| nom 部件 | 意思 |
|---|---|
| `tag("acc = ")` | 正好是这段文字 |
| `i64` | 一个整数，可以是负数 |
| `preceded(a, b)` | 先 a 后 b，只留 b |
| `terminated(a, b)` | 先 a 后 b，只留 a |
| `alt((a, b))` | a，不行就 b |
| `opt(a)` | a，或者什么都没有 |
| `all_consuming(a)` | a，而且后面不能剩东西 |

`all_consuming` 很重要：没有它，`acc = acc + 1 if acc <` 会读出操作，然后悄悄忽略后面坏掉的部分。不符合格式的行都会 panic，并显示那一行。这里只有 2 种操作和 3 种条件，nom 并不比切字符串短。格式里行的种类更多、或者有嵌套时，nom 才更划算。

**开销。** 走一遍：O(行数)。177 行一下就跑完了。

### 第 2 部分：按范围计数，而不是一个一个数 ID

**谁的思路。** 这一部分你请我出主意，所以方法是 agent 的。

**为什么难。** 像 `acc = 10 - acc if acc > 5` 这样的行会把数轴"折"过来：6 落到 4 上，而 4 自己也留在 4。每折一次，落到同一个值上的 ID 就可能翻倍。两种直接的做法在实际输入上都失败了：

| 做法 | 记录什么 | 最多到多大 |
|---|---|---|
| 从 2026 往回推 | 每个符合的 ID | 177 行里推到第 90 行时已有 880 万 |
| 从所有 ID 往前推 | 每段 ID 对应的一段映射 | 推到第 70 行时已有 170 万 |
| **往前推，值加人数** | 一段段值，每段带一个人数 | **最多 126 段** |

**思路。** 把每个值想成一个格子，格子里写着一个人数：有多少个起始 ID 落在这个格子上。开始时每个格子都是 1。每一行整段整段地搬格子。搬过去的范围叠在一起时，就把人数相加。最后读出 2026 那个格子里的人数。

**例子。** 目标是 3：

```text
acc = 10 - acc if acc > 5
acc = acc + 3 if acc < 2
acc = 8 - acc if acc > 4
```

| 之后 | 范围（值：人数） |
|---|---|
| 开始 | 所有值：1 |
| 第 1 行 | ……4：2 · 5：1（6 及以上折到 4 及以下） |
| 第 2 行 | ……1：2 · 2……4：4 · 5：1（−1……1 搬到 2……4） |
| 第 3 行 | ……1：2 · 2：4 · **3：5** · 4：4（5 折到 3） |

所以有 5 个 ID 会得到 3。一个一个试，找到的也正是这 5 个：0、3、5、7、10。

**每一行怎么做。**

1. **切开**：按这一行的条件，把每段范围切成"执行"和"不执行"两部分。
2. **搬动**：执行的那部分要么加 X 平移，要么变成 X − v 翻转。翻转会把两端调换，所以要取最小值和最大值。
3. **合并**：把所有范围的起点和终点排序，扫一遍，重叠的地方人数相加。人数为 0 的空隙丢掉，相邻且人数相同的范围连成一段。

**为什么起始范围可以是有限的。** ID 没有上下限，但每一行最多让 |acc| 变化 |X|。所以离 0 比（所有 |X| 的和）+ |目标| 还远的 ID，最后也离目标太远，不可能等于目标。搜索只需要从这一段开始。值都在大约 10¹⁷ 以内，所以用 `i128` 很安全。

**为什么它是对的。** 每一行都把每个 ID 送到唯一的位置。因为每一行只是平移或翻转，一段范围会整体移动。所以每个格子里的人数，正好是现在在那里的 ID 个数。合并时只把落在同一个值上的人数相加。

**为什么它快。** 新的范围边界只会出现在条件值上，以及搬动后范围落下的地方。大多数行只切开很少的范围，所以列表一直很小：最多 126 段，整个输入只要 3 毫秒。

### 怎样信任它

- 测试检查了 12 行的例子（3545）、题目里的小步骤（85，然后是 100，以及第二次被跳过）、`<` 和 `>` 边界的两侧、每种指令写法、两种溢出情况，以及 5 种错误的行。
- 另写的 Python 版本得到同样的答案。
- 变异测试杀死了全部 5 个变异体。10 个手动变异也都被测试抓到，其中包括 `<` → `<=`、把 `X - acc` 换成 `acc - X`，以及忽略条件。
- 第 2 部分的测试检查了例子（40）、上面的小例子（5、4 和 0）、单独的平移和翻转（1 个）、很远的 ID 搬到目标上，以及单独测试 `merge`。测试还在 10 个目标上，和"把 30,000 以内的 ID 一个一个试"的结果对比。
- 另写的 Python 版本得到同样的实际答案。在最后 10 到 65 行上，它也和精确列出每个 ID 的结果一致。
- 第 2 部分写完后，变异测试杀死了全部 41 个变异体。15 个手动变异里一开始有 2 个没被抓到：保留人数为 0 的空隙，以及两段范围起点相同时产生空范围。这两个都不会改变答案。现在一个直接测试 `merge` 的测试能抓到它们。

### 收获

- **先看有没有跳转。** 没有跳转的程序走一遍就行，不用检查循环。
- **每个边界都测两侧。** 严格和不严格的比较是最常见的错误。
- **大数字要用检查过的运算。** 用 `checked_add` 和 `checked_sub`，溢出时会 panic，而不是给出错的答案。
- **只要个数，就计数而不是列举。** 用"范围 + 人数"来记，折叠时只是人数相加，而不是列表翻倍。
- **给无限的范围找一个边界。** 先算出一个值总共最多能移动多远，"所有整数"就变成了一段有限的范围。
- **两个方向都爆炸时，换一个记录的东西。** 往回推和往前推都涨到了几百万。改成记录"值加人数"，而不是 ID 或映射片段，最多只有 126 段。
