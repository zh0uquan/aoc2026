# Day 6: Obscured Airfield · 第 6 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/6)

## English

Lights form a square grid, and each one is wired to its neighbors up, down, left and right. The input lists the wires in a jumbled order, with no positions. Part 1 asks for the light exactly in the middle.

### Part 1: the deepest light from the corners

**Your idea: depth.** Give the corners depth 0, add 1 for each step, and the middle has the most depth.

**The refinement: nearest corner.** Depth must be the distance to the *nearest* corner, so the search starts from all 4 corners at once. From one corner only, depth is just `i + j`, and the deepest light is the opposite corner.

| Start from | Deepest light |
|---|---|
| 1 corner | The opposite corner |
| All 4 corners at once | The middle |

**Finding the corners without positions.** A corner is the only kind of light with 2 wires. Edges have 3, and inside lights have 4.

**Multi-source BFS** (search by levels from many starts at once):

```rust
let mut depth: HashMap<u64, usize> = corners.iter().map(|&c| (c, 0)).collect();
let mut queue = VecDeque::from(corners);
while let Some(light) = queue.pop_front() {
    let d = depth[&light] + 1;
    for &next in &wires[&light] {
        depth.entry(next).or_insert_with(|| { queue.push_back(next); d });
    }
}
```

**Why the middle is the only deepest light.**

1. On an `n × n` grid, light `(i, j)` is `min(i, n−1−i) + min(j, n−1−j)` steps from its nearest corner.
2. Each half of that sum peaks only at the middle row or the middle column.
3. With `n` odd, one light hits both, at depth `n − 1`. With `n` even, 4 lights tie, so the code rejects it.

**Cost.** BFS sees each light and wire once: O(lights + wires) = 1,681 + 3,280 on the real input.

### How to trust it

- Tests: the example, generated 3×3, 5×5 and 9×9 grids, a wire listed from both ends, a 4×4 grid (4 tied), and bad input.
- **A different check.** BFS from each corner alone: 538 is the only light exactly 40 steps from every corner, and 40 = `n − 1` for `n = 41`.
- **Hand mutants.** Changing `== 4` to `>= 4` corners survived, until a test with 2 separate squares (8 corners) was added. Changing the step from `+ 1` to `+ 2` survived for a good reason: doubling every depth keeps the same deepest light, so it's an **equivalent mutant**.

### Lessons

- **Structure can replace coordinates.** The number of wires tells corners, edges and inside lights apart, with no positions needed.
- **"Middle" means "farthest from the boundary".** Start a multi-source BFS from the boundary, and the last light reached is the center.
- **Check one start versus many.** Distance from one point and distance from the nearest of many points give different answers.
- **Store wires in a set.** It makes duplicate listings harmless.

## 中文

灯排成一个正方形网格，每盏灯和上下左右的邻居用电线相连。输入以打乱的顺序列出这些电线，没有位置信息。第 1 部分要求找出正中间的那盏灯。

### 第 1 部分：离角最远的灯

**你的思路：深度。** 角的深度是 0，每走一步加 1，中间的深度最大。

**改进：最近的角。** 深度必须是到**最近的**角的距离，所以搜索要同时从 4 个角出发。如果只从一个角出发，深度就是 `i + j`，最深的灯会是对面的角。

| 从哪里出发 | 最深的灯 |
|---|---|
| 1 个角 | 对面的角 |
| 4 个角同时出发 | 正中间 |

**不用位置也能找到角。** 只有角有 2 根电线。边上的灯有 3 根，里面的灯有 4 根。

**多源 BFS**（同时从多个起点按层搜索）：

```rust
let mut depth: HashMap<u64, usize> = corners.iter().map(|&c| (c, 0)).collect();
let mut queue = VecDeque::from(corners);
while let Some(light) = queue.pop_front() {
    let d = depth[&light] + 1;
    for &next in &wires[&light] {
        depth.entry(next).or_insert_with(|| { queue.push_back(next); d });
    }
}
```

**为什么最深的灯只有正中间一盏。**

1. 在 `n × n` 网格里，灯 `(i, j)` 到最近的角的距离是 `min(i, n−1−i) + min(j, n−1−j)`。
2. 这个和的每一半，只有在中间那一行或中间那一列才最大。
3. `n` 是奇数时，只有一盏灯同时满足，深度是 `n − 1`。`n` 是偶数时会有 4 盏并列，所以代码会拒绝。

**开销。** BFS 每盏灯、每根电线只看一次：O(灯 + 电线)，实际输入是 1,681 + 3,280。

### 怎样信任它

- 测试：题目的例子、生成的 3×3、5×5、9×9 网格、从两端各列一次的电线、4×4 网格（4 盏并列），以及错误输入。
- **换一种方法检查。** 从每个角单独做 BFS：538 是唯一一盏到每个角都正好 40 步的灯，而 `n = 41` 时 `n − 1 = 40`。
- **手动变异。** 把角的数量 `== 4` 改成 `>= 4` 后测试仍然通过，直到加了一个两个分开的正方形（8 个角）的测试。把每步的 `+ 1` 改成 `+ 2` 也能通过，这是有原因的：所有深度都翻倍，最深的灯还是同一盏，所以这是**等价变异体**。

### 收获

- **结构可以代替坐标。** 电线的数量就能区分角、边和里面的灯，不需要位置。
- **"正中间"就是"离边界最远"。** 从边界出发做多源 BFS，最后到达的灯就是中心。
- **分清一个起点和多个起点。** 到一个点的距离，和到多个点中最近一个的距离，答案不同。
- **电线存进集合。** 重复列出的电线就不会出问题。
