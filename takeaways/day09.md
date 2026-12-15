# Day 9: Peaceful Parlor · 第 9 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/9)

## English

A board is a grid of walls (`#`), traces (`| - F 7 L J`) and damaged traces (`.`). Every trace joins exactly 2 of its 4 neighbors. Part 1 deduces as many damaged traces as possible, then sums each trace's print time: base × (1 + row + 1000 × column). Part 2 repairs every damaged trace so all tiles form one loop, then sums the same way.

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

### Part 2: one loop through every tile

Every non-wall tile must be on **one** closed loop. Part 1's rules leave 1,881 real tiles open, because many shapes still fit locally.

**Doors.** Think of each side of a tile as a door: open (the loop crosses it), shut, or unknown. Every tile has exactly 2 open doors. Setting a door sets the matching door of the neighbor too.

| Rule | When | Then |
|---|---|---|
| 1 | 2 doors open | shut the rest |
| 2 | open + unknown = 2 | open the unknowns |
| 3 | an unknown door joins the 2 ends of one path | shut it, unless that path already holds every tile |

Rules 1 and 2 are part 1's rules, moved from tiles to doors. Rule 3 is new.

**Why rule 3 is true.** Open doors chain tiles into paths. If a door joins the 2 ends of one path, opening it closes a loop. That loop must then be the whole answer. So if the path misses any tile, the door must be shut.

**A small example.** On a 2 × 4 board of `.`, the corners force `F`, `7`, `L` and `J`. The left path is then F─E─A─B, and its ends B and F are neighbors. Opening B–F would close a 4-tile loop on an 8-tile board, so it shuts. Now B has only one door left, and rule 2 opens it. The board becomes `F--7` / `L--J`.

**How the code knows "same path".** A union-find groups tiles into paths, and each group's root keeps the path's size and its 2 ends. Opening a door merges 2 groups. The new path's ends are the 2 old far ends, which may be far from the door, so both go back in the queue to be checked.

**No guessing.** Rule 3 shuts a door, a tile drops to 2 possible doors, rule 2 opens them, and that wakes the neighbors. On both examples and the real input, this chain settles every door: rule 3 fires 5, 8 and 473 times. If a board ever needs a guess, the code panics and names the first unknown tile, instead of guessing.

**Ideas we dropped.** Ray casting answers "is this point inside the loop?", but here every tile is on the loop. Plain try-and-error over 1,881 tiles is about 6^1881 tries, and a cache doesn't help because the states never repeat.

**Cost.** Each door is set once, and each union-find step is nearly constant: about O(tiles). The real input runs in about 10 ms, both parts together.

### How to trust it

- Tests compare the **whole deduced board**, not just the total, for both examples, plus all 3 example totals and the 26,338 corner from the puzzle text.
- A separate Python version gives the same total.
- **Hand mutants.** 2 of 8 survived until tests were added: a tile joined from all 4 sides, and a row longer than the first.
- Part 2 tests compare both **whole repaired boards** with the puzzle text, plus the 2 × 4 example, a 4 × 4 board with several loops (panics), two small loops (panics), a tile with 3 joins, and sides that disagree.
- A second Python solver for part 2 rebuilds the paths from scratch on each pass, and it gives the same total.
- Mutation testing killed all 81 mutants. The hand flips on the part 2 asserts were all caught too. One assert could never fire, because doors are always set in pairs, so it was removed.

### Lessons

- **"Known" has two values.** Knowing a side does *not* join is as useful as knowing it does.
- **Use a fixed rule count.** "Exactly 2 of 4" turns each tile into a tiny puzzle: 2 yes or 2 no settles it.
- **Re-queue only what can change.** A settled tile only affects its neighbors, so the work stays linear.
- **Test the whole board, not just the total.** A wrong tile can still give a total that looks right.
- **A global rule can become a local one.** "One loop" sounds global, but it turns into a check on one door: does it join the ends of one path?
- **Union-find answers "same group?" fast.** Keep extra facts on each root, like size and ends, and update them when you merge.
- **Panic instead of guessing.** If the rules can't settle a tile, say which tile. Add a search only when an input needs one.

## 中文

板子是一个网格，有墙（`#`）、线路（`| - F 7 L J`）和损坏的线路（`.`）。每条线路正好连接 4 个邻居中的 2 个。第 1 部分要推出尽可能多的损坏线路，再把每条线路的打印时间加起来：基础时间 × (1 + 行 + 1000 × 列)。第 2 部分要修好所有损坏的线路，让所有格子连成一个环，再用同样的方法求和。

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

### 第 2 部分：一个经过所有格子的环

每个不是墙的格子都必须在**同一个**闭合的环上。第 1 部分的规则推完以后，实际输入还剩 1,881 个格子没确定，因为局部看，好几种形状都放得下。

**门。** 把格子的每条边想成一扇门：开（环从这里穿过）、关、或者还不知道。每个格子正好有 2 扇开着的门。设定一扇门时，邻居那一侧的门也一起设定。

| 规则 | 条件 | 做法 |
|---|---|---|
| 1 | 已经开了 2 扇门 | 其余的全关 |
| 2 | 开着的 + 不知道的 = 2 | 不知道的全开 |
| 3 | 一扇不知道的门连着同一条线的两头 | 关上它，除非这条线已经包含所有格子 |

规则 1 和 2 就是第 1 部分的规则，只是从"格子"换成了"门"。规则 3 是新的。

**为什么规则 3 是对的。** 开着的门把格子串成一段段的线。如果一扇门连着同一条线的两头，打开它就会合成一个环。这个环就必须是最终答案。所以只要这条线还缺任何一个格子，这扇门就必须关上。

**小例子。** 一个 2 × 4 全是 `.` 的板子，四个角只能是 `F`、`7`、`L`、`J`。左边的线就是 F─E─A─B，它的两头 B 和 F 正好上下相邻。打开 B–F 会在 8 个格子的板子上合成一个 4 格的小圈，所以要关上。这时 B 只剩一扇门能开，规则 2 就把它打开。最后板子变成 `F--7` / `L--J`。

**代码怎么知道"同一条线"。** 用并查集把格子分组，每组就是一条线。每组的根记着这条线的长度和两头。开门时合并两组。新线的两头是两条旧线各自较远的那一头，可能离这扇门很远，所以要把它们放回队列再检查。

**不用猜。** 规则 3 关上一扇门，某个格子就只剩 2 扇可能的门，规则 2 把它们打开，又带动邻居继续推。两个例子和实际输入都能这样推完所有的门：规则 3 分别用了 5、8、473 次。如果哪个板子需要猜，代码会 panic 并报出第一个没确定的格子，而不是去猜。

**放弃的思路。** 射线法回答的是"这个点在不在环里面"，但这里每个格子都在环上。对 1,881 个格子直接试错，大约要 6^1881 次，缓存也帮不上忙，因为状态从来不会重复。

**开销。** 每扇门只设定一次，并查集每一步几乎是常数时间：大约 O(格子数)。实际输入两部分加起来大约 10 毫秒。

### 怎样信任它

- 测试比较的是两个例子**推断后的整块板子**，而不只是总和，另外还有 3 个例子的总和，以及题目里 26,338 那个角落的例子。
- 另写的 Python 版本得到同样的总和。
- **手动变异。** 8 个里有 2 个在加测试之前没被抓到：4 条边都被连接的格子，以及比第一行更长的行。
- 第 2 部分的测试拿两个例子**修好后的整块板子**和题目对比，另外还有 2 × 4 的例子、有多个环的 4 × 4 板子（会 panic）、两个小环（会 panic）、有 3 扇开门的格子，以及两侧不一致的门。
- 第 2 部分另写了一个 Python 版本，每一轮都重新计算所有的线，得到同样的总和。
- 变异测试杀死了全部 81 个变异体。第 2 部分断言的手动翻转也都被抓到了。有一个断言永远不会触发，因为门总是成对设定的，所以把它删掉了。

### 收获

- **"已知"有两种值。** 知道某条边"不连接"，和知道它"连接"一样有用。
- **利用固定的数量。** "4 条里正好 2 条"让每个格子都变成一个小谜题：2 个"是"或 2 个"否"就能确定。
- **只把可能变化的放回队列。** 一个格子确定后只影响它的邻居，所以工作量是线性的。
- **测试整块板子，而不只是总和。** 有一个格子错了，总和也可能看起来是对的。
- **全局规则可以变成局部规则。** "只有一个环"听起来是全局的，但它可以变成对一扇门的检查：它是不是连着同一条线的两头？
- **并查集能很快回答"是不是同一组"。** 在每组的根上多记一些信息，比如长度和两头，合并时一起更新。
- **用 panic 代替猜。** 规则推不下去时，就报出是哪个格子。等真有输入需要时，再加搜索。
