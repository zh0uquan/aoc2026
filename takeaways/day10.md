# Day 10: Icy Expanse · 第 10 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/10)

## English

Each region is a grid of paths (`.`), walls (`#`), robots (`@`) and shelters (`S`). One instruction moves one robot one step. Two robots can't share a tile. Find the fewest instructions that put every robot in its own shelter, then multiply the answers over all regions.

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

### How to trust it

- Tests check all 3 example regions (28, 36, 48) and the product 48384.
- Panic tests cover an area with 2 robots, an area with no shelter, an area with 2 shelters, ragged rows, a bad tile and a product past `u64`.
- A separate Python BFS gives the same real answer.
- Mutation testing killed all 29 mutants. One hand mutant survived: it swapped the overflow panic for 0. A test with 65 regions (2^65) now catches it.

### Lessons

- **Unit-cost grid means BFS.** No need for Dijkstra when every step costs the same.
- **Read the input's shape before picking an algorithm.** The puzzle text allows robots that block each other. The real maps never do, and a few lines of checking prove it.
- **Turn the assumption into an assert.** The simple solution is only right if each area has 1 robot and 1 shelter, so the code checks that on every run.

## 中文

每块区域是一个网格，有路（`.`）、墙（`#`）、机器人（`@`）和避难所（`S`）。一条指令让一个机器人走一步。两个机器人不能站在同一格。要求出让所有机器人各自进一个避难所的最少指令数，再把所有区域的答案乘起来。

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

### 怎样信任它

- 测试检查了 3 个例子区域（28、36、48）和乘积 48384。
- panic 测试覆盖了：小区域里有 2 个机器人、没有避难所、有 2 个避难所、行长度不一样、未知的格子，以及乘积超过 `u64`。
- 另写的 Python BFS 得到同样的实际答案。
- 变异测试杀死了全部 29 个变异体。有一个手动变异没被抓到：它把溢出时的 panic 换成了 0。现在有一个 65 块区域（2^65）的测试能抓到它。

### 收获

- **每步代价相同的网格就用 BFS。** 每一步代价都一样时，不需要 Dijkstra。
- **选算法之前先看输入的样子。** 题目允许机器人互相挡路，但实际地图从来没有这种情况，几行检查就能证明。
- **把假设写成断言。** 简单的解法只有在每个小区域里正好 1 个机器人和 1 个避难所时才对，所以代码每次运行都检查这一点。
