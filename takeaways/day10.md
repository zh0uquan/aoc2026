# Day 10: Icy Expanse · 第 10 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/10)

## English

Each region is a grid of paths (`.`), walls (`#`), robots (`@`) and shelters (`S`). One instruction moves one robot one step. Two robots can't share a tile. Find the fewest instructions that put every robot in its own shelter, then multiply the answers over all regions. In part 2, every instruction goes to all robots in the region at once.

### Part 1: one shortest path per robot

**Your idea: a simple shortest-path search.** On a grid where every step costs 1, that is breadth-first search (BFS). BFS visits tiles in rings: first all tiles 1 step away, then 2, and so on. So the first time it reaches a shelter, that distance is the shortest.

**The check that makes it this simple.** The hard version of this puzzle has robots that block each other, or that must choose between shelters. Look at the map first:

| Region | Robots | Walled areas | Each area holds |
|---|---|---|---|
| Example 1 | 3 | 3 | 1 robot, 1 shelter |
| Example 2 | 4 | 4 | 1 robot, 1 shelter |
| Example 3 | 3 | 3 | 1 robot, 1 shelter |
| Real input | 26 in 5 regions | 26 | 1 robot, 1 shelter |

The walls cut each region into areas that don't touch. If an area holds 1 robot and 1 shelter, that robot never meets another robot and has no choice to make. So the answer for a region is the sum of each robot's own shortest path.

**Trust the check, don't assume it.** The BFS walks the robot's whole area and counts robots and shelters on the way. If the count isn't exactly 1 and 1, the code panics and names the robot. So a map that breaks the idea fails loudly instead of giving a wrong number.

```rust
assert!(
    robots == 1 && shelters == 1,
    "the robot at row {r}, column {c} shares its area with {robots} robots and {shelters} shelters"
);
```

**Cost.** Each BFS visits each tile of its area once. The areas don't overlap, so all the searches together touch each tile once: O(tiles). The product of the 5 region answers can grow fast, so it uses `checked_mul`.

### Part 2: A* over all robots at once

**Whose idea.** You asked for one here, so A\* was the agent's idea. Your part 1 idea, shortest path, is still the core.

**The change.** "Right" now moves every robot right. A robot facing a wall stays put. A robot in a shelter still moves if it can. The goal is one moment when every robot is in a shelter. In example 1, a stuck robot waits against a wall while the others move, so 21 shared instructions beat the 28 single ones.

**The state.** The robots no longer move alone, so one state is where every robot is right now. One instruction (U, D, L, R) turns a state into the next one. The answer is the shortest path from the start state to the state where all robots are home. So it is still a shortest path, on a much bigger graph.

**Plain BFS is too slow.** The number of states is the area sizes multiplied together:

| Region | Robots × tiles | All states | Plain BFS | A* |
|---|---|---|---|---|
| 1 | 4 × 31 | 9.2 × 10⁵ | 140,538 | 7,939 |
| 2 | 12 × 17 | 5.8 × 10¹⁴ | over 30 million, stopped | 90,873 |
| 3 | 5 × 31 | 2.9 × 10⁷ | 4,572,439 | 53,878 |
| 4 | 3 × 127 | 2.1 × 10⁶ | 1,441,112 | 46,153 |
| 5 | 2 × 1151 | 1.3 × 10⁶ | 1,007,334 | 162,895 |

(States visited, from the Python test runs.)

**A\* in one line.** It is BFS that opens the most hopeful state first. For each state it keeps:

| Part | Meaning |
|---|---|
| `g` | instructions used so far |
| `h` | a floor on what's left: the largest distance from any robot to its shelter |
| `f = g + h` | the lowest possible total for a path through this state |

A priority queue always opens the state with the smallest `f`. Each robot's distance comes from one BFS that starts at all shelters at once. That works because each area has exactly 1 shelter.

**Why it is correct.**

1. One instruction moves each robot at most 1 step. So a robot 7 steps away needs at least 7 more instructions, and `h` is never too big.
2. So any path through a state costs at least its `f`.
3. At the goal `h = 0`, so the goal leaves the queue with `f = g = C`.
4. Everything still in the queue has `f ≥ C`, because the queue gives out the smallest `f` first.
5. Any other path passes through a waiting state, so it costs at least `C`. Nothing cheaper is left.
6. One instruction changes `h` by at most 1. So the first time any state leaves the queue, its `g` is already its best, and stale copies can be skipped.

**Why it is fast.** A move that takes a robot away from its shelter can raise `h`. Then `f` rises, and that state waits at the back, often forever.

**Small tricks.** A move table holds, for each tile and each direction, the tile you land on (the same tile when a wall is in the way). Each step of the search then just looks up 4 numbers per robot. If the queue runs empty, no instruction order works, and the code panics instead of returning a number. One test board shows this: when both robots move the same way, a wall only ever holds back the robot that is ahead, so the gap between them can never grow to what the shelters need.

**Cost.** In the worst case A\* is as slow as BFS over every state. Here the floor is tight enough that the whole input takes 0.3 s in Rust.

### How to trust it

- Tests check all 3 example regions (28, 36, 48) and the product 48384.
- Panic tests cover an area with 2 robots, an area with no shelter, an area with 2 shelters, ragged rows, a bad tile and a product past `u64`.
- A separate Python BFS gives the same real answer.
- Mutation testing killed all 29 mutants. One hand mutant survived: it swapped the overflow panic for 0. A test with 65 regions (2^65) now catches it.
- Part 2 tests check the 3 example regions (21, 16, 34), the product 11424, a robot waiting in its shelter against a wall, and robots that can never all be home (panics).
- A separate Python A\* gives the same real answer. Mutation testing after part 2 killed all 70 mutants, and every hand mutant failed a test.

### Lessons

- **Unit-cost grid means BFS.** No need for Dijkstra when every step costs the same.
- **Read the input's shape before picking an algorithm.** The puzzle text allows robots that block each other. The real maps never do, and a few lines of checking prove it.
- **Turn the assumption into an assert.** The simple solution is only right if each area has 1 robot and 1 shelter, so the code checks that on every run.
- **When things move together, the state is all of them.** Then the same shortest-path search runs on a bigger graph.
- **A\* needs a floor that never overshoots.** Here, "each robot moves at most 1 step per instruction" gives one for free.
- **Measure before you choose.** Plain BFS handled 4 of 5 regions. A\* was needed only for the one with 12 robots.

## 中文

每块区域是一个网格，有路（`.`）、墙（`#`）、机器人（`@`）和避难所（`S`）。一条指令让一个机器人走一步。两个机器人不能站在同一格。要求出让所有机器人各自进一个避难所的最少指令数，再把所有区域的答案乘起来。第 2 部分里，每条指令会同时发给区域里所有的机器人。

### 第 1 部分：每个机器人一条最短路

**你的思路：简单的最短路搜索。** 在每一步代价都是 1 的网格上，这就是广度优先搜索（BFS）。BFS 一圈一圈地往外走：先走完所有 1 步能到的格子，再走 2 步的，以此类推。所以它第一次碰到避难所时，那个距离就是最短的。

**让它这么简单的那个检查。** 这道题难的版本是：机器人互相挡路，或者要在几个避难所之间挑选。先看地图：

| 区域 | 机器人 | 被墙隔开的小区域 | 每个小区域里有 |
|---|---|---|---|
| 例子 1 | 3 | 3 | 1 个机器人，1 个避难所 |
| 例子 2 | 4 | 4 | 1 个机器人，1 个避难所 |
| 例子 3 | 3 | 3 | 1 个机器人，1 个避难所 |
| 实际输入 | 5 块区域共 26 个 | 26 | 1 个机器人，1 个避难所 |

墙把每块区域隔成互不相通的小区域。如果一个小区域里只有 1 个机器人和 1 个避难所，这个机器人就碰不到别的机器人，也不用做选择。所以一块区域的答案，就是每个机器人各自最短路的和。

**要检查，不要假设。** BFS 会走遍机器人所在的整个小区域，顺便数一数有几个机器人、几个避难所。只要不是正好 1 个和 1 个，代码就 panic 并报出是哪个机器人。这样，不符合这个思路的地图会直接报错，而不是悄悄给出错的答案。

```rust
assert!(
    robots == 1 && shelters == 1,
    "the robot at row {r}, column {c} shares its area with {robots} robots and {shelters} shelters"
);
```

**开销。** 每次 BFS 只把它那个小区域里的每个格子走一次。小区域之间不重叠，所以所有搜索加起来，每个格子只走一次：O(格子数)。5 块区域的答案乘起来可能很大，所以用 `checked_mul`。

### 第 2 部分：对所有机器人一起做 A*

**谁的思路。** 这一部分你请我出主意，所以 A\* 是 agent 的思路。你第 1 部分的思路，最短路，仍然是核心。

**变化。** 现在"向右"会让每个机器人都向右走。前面是墙的机器人就不动。已经在避难所里的机器人，能走的话也会走出去。目标是：在某一时刻，所有机器人都在避难所里。在例子 1 里，一个机器人顶着墙不动，其他机器人继续走，所以 21 条一起发的指令比 28 条单独发的还少。

**状态。** 机器人不再单独行动，所以一个状态就是"所有机器人现在各在哪里"。一条指令（U、D、L、R）把一个状态变成下一个状态。答案就是从起始状态，到所有机器人都在避难所的那个状态的最短路。所以它还是最短路问题，只是图大了很多。

**普通 BFS 太慢。** 状态的总数是各小区域的格子数相乘：

| 区域 | 机器人 × 格子数 | 全部状态 | 普通 BFS | A* |
|---|---|---|---|---|
| 1 | 4 × 31 | 9.2 × 10⁵ | 140,538 | 7,939 |
| 2 | 12 × 17 | 5.8 × 10¹⁴ | 超过 3 千万，中途停止 | 90,873 |
| 3 | 5 × 31 | 2.9 × 10⁷ | 4,572,439 | 53,878 |
| 4 | 3 × 127 | 2.1 × 10⁶ | 1,441,112 | 46,153 |
| 5 | 2 × 1151 | 1.3 × 10⁶ | 1,007,334 | 162,895 |

（表里是访问过的状态数，来自 Python 的测试运行。）

**一句话说 A\*。** 它就是先打开"最有希望"的状态的 BFS。每个状态记三样东西：

| 部分 | 意思 |
|---|---|
| `g` | 到现在用了几条指令 |
| `h` | 剩下指令数的下限：离自己避难所最远的那个机器人的距离 |
| `f = g + h` | 经过这个状态的路，总数最少可能是多少 |

优先队列每次打开 `f` 最小的状态。每个机器人的距离，来自一次从所有避难所同时出发的 BFS。这样做没问题，因为每个小区域里正好有 1 个避难所。

**为什么它是对的。**

1. 一条指令最多让每个机器人走 1 步。所以离避难所 7 步的机器人，至少还要 7 条指令，`h` 永远不会估多。
2. 所以经过某个状态的任何路，至少要 `f` 条指令。
3. 到终点时 `h = 0`，所以终点出队时 `f = g = C`。
4. 队列里剩下的状态都有 `f ≥ C`，因为队列总是先给出 `f` 最小的。
5. 别的路都要经过某个还在排队的状态，所以至少要 `C`。不会有更短的了。
6. 一条指令最多让 `h` 变化 1。所以一个状态第一次出队时，它的 `g` 已经是最好的，之后的旧副本可以直接跳过。

**为什么它快。** 让机器人离开避难所的那一步，可能会让 `h` 变大。`f` 也跟着变大，这个状态就排到后面，常常永远轮不到。

**小技巧。** 用一张移动表，记下每个格子往每个方向走一步会到哪个格子（被墙挡住就是原地）。搜索时每走一步，每个机器人只要查 4 个数。如果队列空了，说明不管怎么发指令都不行，代码就 panic，而不是返回一个数。有一个测试板子就是这样：两个机器人朝同一个方向走时，墙只会挡住走在前面的那个，所以它们之间的距离永远到不了避难所要求的那么大。

**开销。** 最坏情况下，A\* 和遍历所有状态的 BFS 一样慢。这里的下限够紧，整个输入在 Rust 里只要 0.3 秒。

### 怎样信任它

- 测试检查了 3 个例子区域（28、36、48）和乘积 48384。
- panic 测试覆盖了：小区域里有 2 个机器人、没有避难所、有 2 个避难所、行长度不一样、未知的格子，以及乘积超过 `u64`。
- 另写的 Python BFS 得到同样的实际答案。
- 变异测试杀死了全部 29 个变异体。有一个手动变异没被抓到：它把溢出时的 panic 换成了 0。现在有一个 65 块区域（2^65）的测试能抓到它。
- 第 2 部分的测试检查了 3 个例子区域（21、16、34）、乘积 11424、在避难所里顶着墙等待的机器人，以及永远不能同时回家的机器人（会 panic）。
- 另写的 Python A\* 得到同样的实际答案。第 2 部分写完后，变异测试杀死了全部 70 个变异体，每个手动变异也都被测试抓到。

### 收获

- **每步代价相同的网格就用 BFS。** 每一步代价都一样时，不需要 Dijkstra。
- **选算法之前先看输入的样子。** 题目允许机器人互相挡路，但实际地图从来没有这种情况，几行检查就能证明。
- **把假设写成断言。** 简单的解法只有在每个小区域里正好 1 个机器人和 1 个避难所时才对，所以代码每次运行都检查这一点。
- **东西一起动时，状态就是所有东西的位置。** 这样，同样的最短路搜索就在一张更大的图上跑。
- **A\* 需要一个永远不会估多的下限。** 这里"每条指令每个机器人最多走 1 步"直接就给了一个。
- **先量一量再选。** 普通 BFS 能解决 5 块区域里的 4 块。只有那块有 12 个机器人的区域才需要 A\*。
