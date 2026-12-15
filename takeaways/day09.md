# Day 9: Peaceful Parlor · 第 9 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/9)

## English

A board is a grid of walls (`#`), traces (`| - F 7 L J`) and damaged traces (`.`). Every trace joins exactly 2 of its 4 neighbors. Part 1 deduces as many damaged traces as possible, then sums each trace's print time: base × (1 + row + 1000 × column).

### Part 1: deduce with a queue

**Your idea: a queue.** Each damaged tile has 4 sides. When 2 sides are decided, the shape is known. Put its neighbors back in the queue, and repeat. The sum is then simple math.

**The detail that makes it work: a side is decided in 2 ways.**

| Side of a `.` | Known? | Why |
|---|---|---|
| Trace pointing back | joins | that trace needs this tile |
| `#`, board edge, or a trace pointing away | doesn't join | nothing to connect to |
| Another `.` | unknown | could go either way |

Since every trace joins exactly 2 sides, either rule settles the shape:

| Known | Shape |
|---|---|
| 2 sides join | those 2 |
| 2 sides don't join | the other 2 |
| 3 or more of either | impossible, so the board is wrong |

The top-left corner of the example shows the second rule. Up and left are the edge, so it must join down and right: `F`.

```rust
let want: [bool; 4] = match (joins, walls) {
    (2, _) => std::array::from_fn(|d| known[d] == Some(true)),
    (_, 2) => std::array::from_fn(|d| known[d] != Some(false)),
    _ => continue,                       // not enough known yet
};
```

**Why the queue finds everything.** A tile's sides only change when a neighbor gets a shape. So when a tile is settled, only its `.` neighbors need a fresh look. When the queue is empty, no tile can learn anything more.

**Cost.** Each tile is settled once and re-queues at most 4 neighbors: O(tiles). The real input has 140 × 140 tiles; 13,157 start damaged, and 1,881 can't be deduced.

### How to trust it

- Tests compare the **whole deduced board**, not just the total, for both examples, plus all 3 example totals and the 26,338 corner from the puzzle text.
- A separate Python version gives the same total.
- **Hand mutants.** 2 of 8 survived until tests were added: a tile joined from all 4 sides, and a row longer than the first.

### Lessons

- **"Known" has two values.** Knowing a side does *not* join is as useful as knowing it does.
- **Use a fixed rule count.** "Exactly 2 of 4" turns each tile into a tiny puzzle: 2 yes or 2 no settles it.
- **Re-queue only what can change.** A settled tile only affects its neighbors, so the work stays linear.
- **Test the whole board, not just the total.** A wrong tile can still give a total that looks right.

## 中文

板子是一个网格，有墙（`#`）、线路（`| - F 7 L J`）和损坏的线路（`.`）。每条线路正好连接 4 个邻居中的 2 个。第 1 部分要推出尽可能多的损坏线路，再把每条线路的打印时间加起来：基础时间 × (1 + 行 + 1000 × 列)。

### 第 1 部分：用队列推断

**你的思路：队列。** 每个损坏的格子有 4 条边。只要有 2 条边确定了，形状就知道了。再把它的邻居放回队列，重复下去。最后求和只是简单的计算。

**让它成立的关键：一条边有 2 种"确定"。**

| `.` 的某条边 | 是否已知 | 原因 |
|---|---|---|
| 邻居是指向这里的线路 | 连接 | 那条线路需要这个格子 |
| `#`、板子边缘，或指向别处的线路 | 不连接 | 没有东西可以连 |
| 另一个 `.` | 未知 | 两种都有可能 |

因为每条线路正好连接 2 条边，所以下面任意一条规则都能确定形状：

| 已知 | 形状 |
|---|---|
| 2 条边连接 | 就是这 2 条 |
| 2 条边不连接 | 就是另外 2 条 |
| 任意一种有 3 条或更多 | 不可能，说明板子有错 |

例子左上角用的就是第二条规则。上面和左边都是边缘，所以它只能连接下面和右边：`F`。

```rust
let want: [bool; 4] = match (joins, walls) {
    (2, _) => std::array::from_fn(|d| known[d] == Some(true)),
    (_, 2) => std::array::from_fn(|d| known[d] != Some(false)),
    _ => continue,                       // 已知的还不够
};
```

**为什么队列能找到所有能推的。** 一个格子的边只有在邻居确定形状时才会变化。所以一个格子确定后，只需要重新看它的 `.` 邻居。队列空了，就说明没有格子还能推出新东西。

**开销。** 每个格子只确定一次，最多把 4 个邻居放回队列：O(格子数)。实际输入有 140 × 140 个格子，一开始有 13,157 个是损坏的，最后有 1,881 个推不出来。

### 怎样信任它

- 测试比较的是两个例子**推断后的整块板子**，而不只是总和，另外还有 3 个例子的总和，以及题目里 26,338 那个角落的例子。
- 另写的 Python 版本得到同样的总和。
- **手动变异。** 8 个里有 2 个在加测试之前没被抓到：4 条边都被连接的格子，以及比第一行更长的行。

### 收获

- **"已知"有两种值。** 知道某条边"不连接"，和知道它"连接"一样有用。
- **利用固定的数量。** "4 条里正好 2 条"让每个格子都变成一个小谜题：2 个"是"或 2 个"否"就能确定。
- **只把可能变化的放回队列。** 一个格子确定后只影响它的邻居，所以工作量是线性的。
- **测试整块板子，而不只是总和。** 有一个格子错了，总和也可能看起来是对的。
