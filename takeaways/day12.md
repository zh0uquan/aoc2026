# Day 12: Unfathomable Workshop · 第 12 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/12)

## English

Each room is named by one letter and has two 19 × 19 drawings: a recursive map of room names, and a mundane map of walls and floors. Every mundane room has one door in the middle of each side. Start with `T`, replace every letter with its recursive map 8 times, then replace every letter with its wall map. Find the shortest path from the left edge to the right edge.

**Whose idea.** You asked me to do this one, so the 4-door block method is the agent's.

### Part 1: shrink every block to 4 doors

**The map is too big to build.** One expansion multiplies the side by 19. After 8 expansions and the final wall map, the side is 19⁹ ≈ 6.1 × 10¹² tiles. That is about 3.8 × 10²⁵ tiles, so neither building the map nor running BFS on it is possible.

**What a block looks like.** A level-1 block is a 19 × 19 grid of level-0 blocks (rooms). Its edge has many doors, not one. Only the door in the middle of each side is a port of the block:

```text
top edge:    a   b   c  ...  M  ...   q   r   s
             ✗   ✗   ✗       ✓        ✗   ✗   ✗
M = middle (the block's port), ✗ = dead end
```

**Why the other doors don't matter.** In this input, every side door away from the middle is a dead end: you can step in, but there is no way to another door. This is a property of the input, not something the puzzle promises. I checked it for every room type at every level from 0 to 8: 23,328 side doors, 0 that lead anywhere.

The example does **not** have this property: 90 of its 192 side doors lead somewhere. The 4-door method still gives the right answer there, checked against a full map for levels 0 to 3 and against the puzzle's answer at level 8. So the property proves the method safe for the real input; the example tests show the code computes what it claims, but they are not the proof.

**A block is a 4 × 4 table.** For each room's wall map, BFS from each door to the other doors. Room `T` in the example gives:

| From \ To | Up | Down | Left | Right |
|---|---|---|---|---|
| Up | 0 | 6 | 8 | 4 |
| Down | 6 | 0 | 4 | 4 |
| Left | 8 | 4 | 0 | 6 |
| Right | 4 | 4 | 6 | 0 |

`None` means two doors are in different walled-off parts of the room.

**Build the next level from the table.** A level-(k+1) block is a 19 × 19 grid of level-k blocks. Its 4 × 4 table comes from a Dijkstra search on that grid:

| State | Meaning |
|---|---|
| `(row, column, door)` | you are at one door of one block |
| inside move | door p to door q in the same block, cost `table[p][q]` |
| crossing move | through door p into the next block, cost 1 |

Four searches, one from each side's middle door, fill the new table. Repeat 8 times. This is why the method is small: it never expands the grid of letters, it only replaces tables with tables.

**The answer.** On `T`'s recursive grid at level 8, start at the left door of every row and find the smallest distance to a right door. The left-edge doors between rows are dead ends by the same property, so starting at those 19 doors is enough.

**Cost.** 36 rooms × 8 levels × 4 searches, each over 19² × 4 states. The real input runs in about 0.04 seconds.

### How to trust it

- Tests check the example at 0 expansions (40), at 8 (19,472,200), and expansion sizes. They compare the 4-door answer with a plain BFS on the fully built wall map for levels 0 to 2; a separate Python check did level 3 too.
- A separate Python version gives the same real answer.
- Parser tests cover ragged rows, wrong row counts, unknown room names, extra/missing/off-centre doors, bad wall tiles, duplicate rooms and missing `T`.
- Two tiny maps check that 3 × 3 rooms are allowed and that the closest of several right doors wins.
- Mutation testing killed all 83 mutants. Every hand mutant failed a test, including one that replaced shortest with longest and one that only timed out.

### Lessons

- **Check the input's shape before choosing the algorithm.** The map is impossible to build, but its dead side doors make it small.
- **A block can be replaced by its interface.** If only 4 doors matter, keep the distances between them and forget the inside.
- **A small search can build a big search.** Dijkstra over 19 × 19 blocks, using the level below, builds the next level without touching the huge map.
- **A condition can be sufficient without being necessary.** The example breaks the dead-end condition and still works. Real proof came from checking the input; the full-map tests check the code.
- **Test with a map you can fully search.** Tiny cases catch mistakes that a huge, answer-only test hides.

## 中文

每个房间用一个字母命名，有两张 19 × 19 的图：一张是房间字母组成的递归图，一张是墙和地板组成的普通图。每个普通房间的四条边中间各有一扇门。从 `T` 开始，把每个字母换成它的递归图，做 8 次，再把每个字母换成它的墙图。求从地图最左列到最右列的最少步数。

**谁的思路。** 这一天你让我直接做，所以“4 门大盒子”的方法是 agent 的。

### 第 1 部分：把每个大盒子缩成 4 扇门

**地图大到建不出来。** 每展开一次，边长就乘 19。展开 8 次再换成墙图以后，边长是 19⁹ ≈ 6.1 × 10¹² 格，也就是大约 3.8 × 10²⁵ 格。建图和 BFS 都不可能。

**大盒子是什么样。** 第 1 层的大盒子是 19 × 19 个第 0 层小盒子（房间）。它的边上有很多门，不是只有一扇。只有每条边正中间的门算大盒子的出入口：

```text
上边：    a   b   c  ...  M  ...   q   r   s
          ✗   ✗   ✗       ✓        ✗   ✗   ✗
M = 正中间的门，✗ = 死路
```

**为什么别的门不用管。** 你的输入里，每扇不在正中间的边门都是死路：可以走进去，但到不了另一扇门。这是输入的性质，不是题目保证的。我检查了每种房间、第 0 到第 8 层：一共 23,328 扇边门，能走到别处的有 0 扇。

题目的例子**没有**这个性质：它的 192 扇边门里有 90 扇能走到别处。但 4 门的方法在例子上仍然对：第 0 到 3 层和完整地图对照过，第 8 层也得到题目给的答案。所以，这个性质用来证明方法在真实输入上安全；例子测试证明代码算对了它声称要算的东西，但不是证明本身。

**一个盒子用 4 × 4 的表。** 对每个房间的墙图，从每扇门做一次 BFS，算出到其他门的步数。例子的房间 `T` 是：

| 从 \ 到 | 上 | 下 | 左 | 右 |
|---|---|---|---|---|
| 上 | 0 | 6 | 8 | 4 |
| 下 | 6 | 0 | 4 | 4 |
| 左 | 8 | 4 | 0 | 6 |
| 右 | 4 | 4 | 6 | 0 |

`None` 表示两扇门被墙隔开了。

**怎么从表算出上一层。** 第 k+1 层的大盒子是 19 × 19 个第 k 层的大盒子。它的 4 × 4 表，来自在这 19 × 19 网格上做一次 Dijkstra：

| 状态 | 意思 |
|---|---|
| `(行, 列, 门)` | 现在在某个大盒子的某扇门 |
| 盒子里移动 | 从门 p 到同一个盒子的门 q，花费 `table[p][q]` |
| 穿过门 | 从门 p 走到旁边的大盒子，花费 1 |

从每条边正中间的门出发，做 4 次搜索，就填好上一层的表。重复 8 次。这就是它快的原因：从来不展开字母地图，只是在用表算表。

**答案。** 在 `T` 的第 8 层网格上，从每一行最左边的门出发，找走到最右边的门的最少步数。根据同一个性质，最左列其他行的边门也是死路，所以只从这 19 扇门出发就够了。

**开销。** 36 种房间 × 8 层 × 4 次搜索，每次搜索有 19² × 4 个状态。实际输入大约 0.04 秒。

### 怎样信任它

- 测试检查了例子不展开（40）、展开 8 次（19,472,200）和展开后的边长。第 0 到 2 层还把 4 门答案和完整墙图上的普通 BFS 对比；另写的 Python 检查了第 3 层。
- 另写的 Python 版本得到同样的真实答案。
- 解析测试覆盖了行长度不一致、行数不对、未知房间名、多余/缺少/偏离正中的门、错误墙字符、重复房间和缺少 `T`。
- 两个很小的地图检查了 3 × 3 的房间能被接受，以及最右边的几扇门距离不同时要取最小。
- 变异测试杀死了全部 83 个变异体。每个手动变异都被测试抓到，包括一个把最短改成最长的，以及一个只会超时的。

### 收获

- **先看输入的形状，再选算法。** 地图大到建不出来，但死路的边门让问题变小。
- **大盒子可以换成它的接口。** 只要 4 扇门有用，就只留它们之间的距离，忘掉里面。
- **小搜索可以搭出大搜索。** 在 19 × 19 的大盒子上做 Dijkstra，用下一层的表，就能算出上一层的表，不用碰巨大的地图。
- **充分条件不一定必要。** 例子不满足死路条件，但仍然对。真正的证明来自检查输入；完整地图测试检查的是代码。
- **用能完整搜索的小地图测试。** 很小的例子能抓到大例子只对答案时藏住的错误。
