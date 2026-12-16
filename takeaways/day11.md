# Day 11: Sprawling Warehouse · 第 11 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/11)

## English

A tiny machine has one number, `acc`. The program is a list of lines, and each line either adds X (`acc = acc + X`) or replaces acc with X minus acc (`acc = X - acc`). A line may carry a condition, `if acc < Y` or `if acc > Y`, and then runs only when that holds. Start with acc = 2026, run every line once from top to bottom, and read acc.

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

**Parsing.** Split on `" if acc "` to get the action and the optional condition. The action is `acc = acc + X` or `acc = X - acc`. The condition is `< Y` or `> Y`. Anything else panics and shows the line.

**Cost.** One pass: O(lines). 177 lines run instantly.

### How to trust it

- Tests check the 12-line example (3545), the puzzle's small steps (85, then 100 and a skipped second run), both sides of `<` and `>`, every line form, both overflow paths and 5 kinds of bad lines.
- A separate Python run gives the same answer.
- Mutation testing killed all 5 mutants. 10 hand mutants also all failed a test, among them `<` → `<=`, swapping `X - acc` for `acc - X`, and skipping the condition.

### Lessons

- **Check for jumps first.** A program with no jumps runs in one pass, and it needs no loop detection.
- **Test both sides of every bound.** Strict versus non-strict is the most common slip.
- **Big inputs need checked math.** Use `checked_add` and `checked_sub` so an overflow panics instead of giving a wrong answer.

## 中文

一台很小的机器只有一个数，叫 `acc`。程序是一行一行的指令，每行要么加上 X（`acc = acc + X`），要么把 acc 换成 X 减 acc（`acc = X - acc`）。一行后面可以带一个条件：`if acc < Y` 或 `if acc > Y`，只有条件成立时才执行。acc 从 2026 开始，从上到下每行执行一次，最后读出 acc。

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

**解析。** 先按 `" if acc "` 切开，得到操作和可有可无的条件。操作是 `acc = acc + X` 或 `acc = X - acc`，条件是 `< Y` 或 `> Y`。其他写法都会 panic，并显示那一行。

**开销。** 走一遍：O(行数)。177 行一下就跑完了。

### 怎样信任它

- 测试检查了 12 行的例子（3545）、题目里的小步骤（85，然后是 100，以及第二次被跳过）、`<` 和 `>` 边界的两侧、每种指令写法、两种溢出情况，以及 5 种错误的行。
- 另写的 Python 版本得到同样的答案。
- 变异测试杀死了全部 5 个变异体。10 个手动变异也都被测试抓到，其中包括 `<` → `<=`、把 `X - acc` 换成 `acc - X`，以及忽略条件。

### 收获

- **先看有没有跳转。** 没有跳转的程序走一遍就行，不用检查循环。
- **每个边界都测两侧。** 严格和不严格的比较是最常见的错误。
- **大数字要用检查过的运算。** 用 `checked_add` 和 `checked_sub`，溢出时会 panic，而不是给出错的答案。
