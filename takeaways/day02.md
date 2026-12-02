# Day 2: Fulminating Farmland · 第 2 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/2)

## English

A robot walks a loop of 6 colors (`roygbv`), starting on red. Each letter of the program sends it forward to the next stop of that color. Part 1 runs the program as written. In part 2 you reorder it greedily, so each move goes as far as it can.

### Part 1: distance on a loop

Number the colors 0 to 5. The distance forward from color `a` to color `b` is `(b − a) mod 6`, except that a gap of 0 means a full loop, which is 6.

```rust
let step = (next + n - now - 1) % n + 1; // same as (next - now + 5) % 6 + 1
```

- The `+5 … +1` shift turns gaps 0..5 into steps 1..6 in one expression, with no `if`.
- The terms are ordered `next + n - now - 1` so a `usize` never goes below 0. In Rust that would panic, or wrap in a release build.

One pass, O(n) time, O(1) memory. The robot only needs to know its current color, never its real position.

### Part 2: from simulation to a formula

**Your idea: take each color's letters as a group.** If any letters of the current color are left, picking one moves 6, the most any move can give. The robot ends up on the same color, so the same pick wins again. Taking all of them at once is safe.

**The insight that kills the loop.** Once a color runs out, the best pick is always the color just behind you on the loop. If that one is empty, it's the one behind that. So the robot only ever moves backward, and it never comes back to a color:

r → v → b → g → y → o (skip colors with no letters)

That order is fixed before you start, so your "stack" is just this list.

**Counting what's lost.** Every letter would move 6 if it never had to jump. A jump k colors back moves 6 − k, so it loses k. Moving only backward, the losses add up to the steps back from red to the last color you reach:

```
total = 6 × letters − (steps back from red to the farthest color present)
```

For the real input: 6 × 912 − 5 = 5467, since orange is present and sits 5 steps back.

### How to trust a formula

A closed form is easy to get subtly wrong. So check it against an **oracle**: a slow, obviously correct version.

1. Write the literal simulation: at each step, try every remaining letter and take the farthest.
2. Run both on hundreds of random programs. They agreed on 401 of 401, including the real input.
3. Keep edge cases as unit tests: only red (no jumps, loss 0), only orange (the whole way back, loss 5), and empty.

### Lessons

- **When a greedy choice leaves the state unchanged, batch it.** Repeating the same best move is one step with a count.
- **Look for monotone movement.** If something only ever moves one way and never revisits, a simulation often collapses into counting.
- **Count the loss, not the gain.** "Maximum possible minus what was given up" is often simpler than adding up what you got.
- **Pair every clever formula with a dumb oracle**, and test the two against each other on random inputs.

## 中文

机器人沿着 6 种颜色（`roygbv`）组成的环走，从红色出发。程序里的每个字母让它向前走到下一个该颜色的点。第 1 部分按原顺序执行程序。第 2 部分用贪心重排程序，让每一步都走得尽量远。

### 第 1 部分：环上的距离

把颜色编号为 0 到 5。从颜色 `a` 向前走到颜色 `b` 的距离是 `(b − a) mod 6`，但差为 0 时表示走完整一圈，也就是 6。

```rust
let step = (next + n - now - 1) % n + 1; // 等同于 (next - now + 5) % 6 + 1
```

- `+5 … +1` 这个平移，用一个表达式把差值 0..5 变成步数 1..6，不需要 `if`。
- 写成 `next + n - now - 1` 的顺序，是为了让 `usize` 永远不会小于 0。在 Rust 里那样会 panic，release 构建里则会回绕。

遍历一遍，时间 O(n)，内存 O(1)。机器人只需要记住当前的颜色，不需要知道真实位置。

### 第 2 部分：从模拟到公式

**你的思路：把同一种颜色的字母一次取完。** 只要当前颜色还有剩余字母，选它就走 6，这是一步能走的最远距离。走完还停在同一种颜色上，所以下一步还是选它。一次全部取完是安全的。

**去掉循环的关键。** 当前颜色用完后，最好的选择永远是环上紧挨在你身后的颜色。如果它也没有了，就选再往后的一个。所以机器人只会往回走，而且不会回到用过的颜色：

r → v → b → g → y → o（跳过没有字母的颜色）

这个顺序在开始前就固定了，所以你说的"栈"就是这个列表。

**数损失，而不是数收获。** 如果从不需要跳，每个字母都能走 6。往回跳 k 种颜色只走 6 − k，也就是损失 k。因为只往回走，所有损失加起来，就是从红色往回数到最后到达的颜色的步数：

```
总距离 = 6 × 字母数 − （从红色往回数到最远那个出现过的颜色的步数）
```

实际输入：6 × 912 − 5 = 5467，因为橙色出现了，它在红色身后第 5 步。

### 怎样信任一个公式

公式很容易错得不明显。所以要拿它和一个**对照解**（oracle）比较：一个很慢但明显正确的版本。

1. 写一个照字面执行的模拟：每一步试遍所有剩余字母，取走得最远的那个。
2. 在几百个随机程序上同时跑两个版本。401 个全部一致，包括实际输入。
3. 把边界情况留作单元测试：只有红色（不跳，损失 0）、只有橙色（一路退到底，损失 5），以及空程序。

### 收获

- **如果贪心的选择不改变状态，就批量处理。** 重复同一个最优动作，可以变成"一步加一个次数"。
- **找单向的移动。** 如果某样东西只朝一个方向走、从不回头，模拟往往可以简化成计数。
- **数损失，而不是数收获。** "最大可能值减去损失"往往比把收获一项项加起来更简单。
- **每个巧妙的公式都配一个笨办法的对照解**，并在随机输入上互相验证。
