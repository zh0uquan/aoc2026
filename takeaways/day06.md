# Day 6: Obscured Airfield · 第 6 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/6)

## English

Lights form a square grid, and each one is wired to its neighbors up, down, left and right. The input lists the wires in a jumbled order, with no positions. Part 1 asks for the light exactly in the middle. Part 2 puts the grid on a map and asks where light 2026 lands.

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

### Part 2: put the grid on the map

The input has no coordinates. The puzzle gives map spots for only 3 lights, 1, 2 and 3. Find where light 2026 lands.

**Your idea: normalize, then shift.** Lay out the grid yourself, then use lights 1, 2 and 3 to find the shift.

**What was missing: the turn.** Your own layout picks a corner and a direction at random, so it may be turned or flipped against the map. A shift alone can't fix that. On the real input the layout came out turned 90°.

**Step 1: lay out the grid from distances alone.** Put corner a at (0, 0) and the nearest other corner b at (0, side). On a grid:

```
dist to a = r + c
dist to b = r + (side − c)
→ r = (da + db − side) / 2,   c = (da − db + side) / 2
```

Two searches by levels give every light's (row, column). Then every wire is checked to join cells 1 apart, which catches input that isn't a grid.

**Step 2: the vector method (your choice over trying all 8).**

```
map = M × grid + t        M = turn or flip, t = shift
```

1. Subtract light 1 from lights 2 and 3. The shift `t` cancels: `U = M·u`, `V = M·v`.
2. Solve with the 2×2 inverse: `M = [U V] × [u v]⁻¹`.
3. Then `map = map₁ + M × (grid − grid₁)`.

| Layout from corner 4 | Light 1 → 2 | Light 1 → 3 |
|---|---|---|
| Grid `u`, `v` | (−29, −18) | (−5, 9) |
| Map `U`, `V` | (−18, 29) | (9, 5) |

The result is `M = [[0, 1], [−1, 0]]`, a 90° turn, and 2026 lands at **41,52**.

**Checking M.** The inverse divides by `det = u.0·v.1 − v.0·u.1`. Then 3 checks guard it:

| Check | Catches |
|---|---|
| `det ≠ 0` | Lights 1, 2, 3 in a line |
| Every entry divides exactly | Map spots that would need half steps |
| Columns are unit vectors at a right angle | Map spots twice as far apart |

### How to trust it

- Tests: the example, generated 3×3, 5×5 and 9×9 grids, a wire listed from both ends, a 4×4 grid (4 tied), and bad input.
- **Part 2 tests:** the example (light 7 at 12,22), each anchor landing on its own spot, a 3×3 grid placed all 8 ways, and 5 kinds of bad input. A separate Python version gives the same 41,52.
- **Part 2 hand mutants.** Each half of the M check could be removed with no test failing, until tests with doubled spots and half-step spots were added. Sorting the corners also survived. The vector method undoes any turn or flip, so the starting corner doesn't matter, and the sort was deleted.
- **A different check.** BFS from each corner alone: 538 is the only light exactly 40 steps from every corner, and 40 = `n − 1` for `n = 41`.
- **Hand mutants.** Changing `== 4` to `>= 4` corners survived, until a test with 2 separate squares (8 corners) was added. Changing the step from `+ 1` to `+ 2` survived for a good reason: doubling every depth keeps the same deepest light, so it's an **equivalent mutant**.

### Lessons

- **Structure can replace coordinates.** The number of wires tells corners, edges and inside lights apart, with no positions needed.
- **"Middle" means "farthest from the boundary".** Start a multi-source BFS from the boundary, and the last light reached is the center.
- **Check one start versus many.** Distance from one point and distance from the nearest of many points give different answers.
- **Store wires in a set.** It makes duplicate listings harmless.
- **Distances to two reference points give coordinates.** `r + c` and `r + side − c` solve for `r` and `c`.
- **Differences cancel a shift.** Subtract one point first, and only the turn is left to solve.
- **A transform from known points is a linear solve.** Check that the answer is the kind of transform you expect.
- **When the result undoes a choice, the choice doesn't matter.** Deleting the corner sort proved that the layout's start is free.

## 中文

灯排成一个正方形网格，每盏灯和上下左右的邻居用电线相连。输入以打乱的顺序列出这些电线，没有位置信息。第 1 部分要求找出正中间的那盏灯。第 2 部分要把网格放到地图上，求灯 2026 的坐标。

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

### 第 2 部分：把网格放到地图上

输入里没有坐标。题目只给了 3 盏灯（1、2、3）在地图上的坐标。要找出灯 2026 落在哪里。

**你的思路：先 normalization，再加偏移量。** 先自己把网格摆出来，再用灯 1、2、3 算出偏移量。

**缺少的一步：旋转。** 自己摆网格时，选哪个角、朝哪个方向都是随便定的，所以摆出来的网格可能相对地图转过或翻过。只平移纠正不了这一点。实际输入里，摆出来的网格就转了 90°。

**第 1 步：只用距离摆出网格。** 把角 a 放在 (0, 0)，离它最近的另一个角 b 放在 (0, side)。在网格里：

```
到 a 的距离 = r + c
到 b 的距离 = r + (side − c)
→ r = (da + db − side) / 2,   c = (da − db + side) / 2
```

做两次按层搜索，就能得到每盏灯的 (行, 列)。然后检查每根电线连的两格是否正好相距 1，这样不是网格的输入就会被发现。

**第 2 步：向量法（你选了它，而不是试 8 种）。**

```
地图 = M × 网格 + t        M = 旋转或翻转，t = 平移
```

1. 用灯 2、3 减去灯 1，平移 `t` 就消掉了：`U = M·u`，`V = M·v`。
2. 用 2×2 逆矩阵求解：`M = [U V] × [u v]⁻¹`。
3. 然后 `地图 = 地图₁ + M × (网格 − 网格₁)`。

| 从角 4 开始摆 | 灯 1 → 2 | 灯 1 → 3 |
|---|---|---|
| 网格 `u`、`v` | (−29, −18) | (−5, 9) |
| 地图 `U`、`V` | (−18, 29) | (9, 5) |

结果是 `M = [[0, 1], [−1, 0]]`，也就是转 90°，灯 2026 落在 **41,52**。

**检查 M。** 求逆要除以 `det = u.0·v.1 − v.0·u.1`。然后用 3 个检查保护它：

| 检查 | 能发现 |
|---|---|
| `det ≠ 0` | 灯 1、2、3 在一条线上 |
| 每个元素都能整除 | 需要走半步的地图坐标 |
| 两列都是长度 1 且互相垂直 | 相距翻倍的地图坐标 |

### 怎样信任它

- 测试：题目的例子、生成的 3×3、5×5、9×9 网格、从两端各列一次的电线、4×4 网格（4 盏并列），以及错误输入。
- **第 2 部分的测试：** 题目的例子（灯 7 在 12,22）、每盏参考灯都落回自己的坐标、一个 3×3 网格的 8 种摆法，以及 5 种错误输入。另写的 Python 版本也得到 41,52。
- **第 2 部分的手动变异。** M 检查的两半，各自删掉都没有测试失败，直到加了"坐标翻倍"和"需要半步"的测试。给角排序这一步删掉也能通过：向量法会抵消任何旋转或翻转，所以从哪个角开始都一样，于是删掉了排序。
- **换一种方法检查。** 从每个角单独做 BFS：538 是唯一一盏到每个角都正好 40 步的灯，而 `n = 41` 时 `n − 1 = 40`。
- **手动变异。** 把角的数量 `== 4` 改成 `>= 4` 后测试仍然通过，直到加了一个两个分开的正方形（8 个角）的测试。把每步的 `+ 1` 改成 `+ 2` 也能通过，这是有原因的：所有深度都翻倍，最深的灯还是同一盏，所以这是**等价变异体**。

### 收获

- **结构可以代替坐标。** 电线的数量就能区分角、边和里面的灯，不需要位置。
- **"正中间"就是"离边界最远"。** 从边界出发做多源 BFS，最后到达的灯就是中心。
- **分清一个起点和多个起点。** 到一个点的距离，和到多个点中最近一个的距离，答案不同。
- **电线存进集合。** 重复列出的电线就不会出问题。
- **到两个参考点的距离就能定出坐标。** 用 `r + c` 和 `r + side − c` 就能解出 `r` 和 `c`。
- **相减能消掉平移。** 先减去一个点，剩下只需要求旋转。
- **用已知点求变换就是解线性方程。** 解出来后要检查它是不是你期望的那种变换。
- **如果结果会抵消某个选择，那这个选择就无所谓。** 删掉角的排序，证明了摆网格从哪里开始都可以。
