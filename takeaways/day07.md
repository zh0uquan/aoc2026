# Day 7: Lava Flows · 第 7 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/7)

## English

Each line places a named spot in one of 3 ways: at fixed numbers, a step away from another name, or halfway between two names. Lines can use names that are defined later. Part 1 asks where `SHOVEL` is.

### Part 1: place names in rounds

**Your first idea: a formula library to compute, and nom to parse.** Both were left out after a look at the input:

| Finding on the real input | Number |
|---|---|
| Lines | 795 (122 `at`, 332 `from`, 341 `between`) |
| Names that appear more than once | 183, all consistent |
| Halfway spots that aren't whole | 0 |
| Rounds until nothing new | 12 |

Each name comes from names already known, by copying, adding or halving. That's a chain of lookups, not equations to solve. And 3 line shapes are covered by `split_once`.

**The rounds.** Sweep every line. Place each name whose inputs are known. Repeat until a round places nothing new.

```rust
loop {
    let mut placed = false;
    for &(name, ref rule) in lines {
        let Some(spot) = place(name, rule, &spots) else { continue };
        match spots.get(name) {
            Some(&known) => assert!(known == spot, "lines disagree about {name}"),
            None => { spots.insert(name, spot); placed = true; }
        }
    }
    if !placed { return spots; }
}
```

**Why it ends, and why it's right.**

1. Each round either places at least one new name or stops. There are only so many names.
2. A name is placed only from names already placed, so every spot comes from real data.
3. A name given twice is checked against itself, which catches a contradiction.
4. Names that depend on a loop with no fixed spot are never placed. If SHOVEL is one of them, the code says so.

**Cost.** At most `rounds × lines` = 12 × 795 checks here. In the worst case, a chain written backwards, it takes one round per link: O(lines²). A search that starts from SHOVEL and caches each name would be O(lines), but it needs to handle names defined more than once.

### How to trust it

- Tests: the example and each of its steps, each line kind from the puzzle text, repeat lines that agree or disagree, an odd halfway gap, a loop with no fixed spot, blank lines and CRLF, and bad input.
- A separate Python check gives the same answer.
- **Hand mutants.** 2 of 7 survived until tests were added: checking only `x` for an odd halfway gap, and removing the blank-line filter.

### Lessons

- **Look at the input before picking tools.** A formula library would have been the right tool for equations. This input only has lookups.
- **Repeat until nothing changes.** It's a simple way to solve "values that depend on other values" when the order is unknown.
- **When data is given twice, check that it agrees.** It's free validation.
- **Ignore what you don't need.** 893 names are mentioned, and only 245 can be placed. The rest don't matter for SHOVEL.

## 中文

每一行用 3 种方式之一给一个名字定位置：固定的坐标、离另一个名字一步、或者在两个名字的正中间。一行里可以用到后面才定义的名字。第 1 部分问 `SHOVEL` 在哪里。

### 第 1 部分：一轮一轮地给名字定位置

**你最初的思路：用公式库来计算，用 nom 来解析。** 看过输入之后，这两个都没用上：

| 实际输入的情况 | 数值 |
|---|---|
| 行数 | 795（122 行 `at`、332 行 `from`、341 行 `between`） |
| 出现不止一次的名字 | 183 个，全部一致 |
| 不是整数的中点 | 0 |
| 直到没有新名字的轮数 | 12 |

每个名字都是从已知的名字算出来的：照抄、相加或取一半。这是一串查找，不是要解的方程。而且 3 种行的格式用 `split_once` 就能解析。

**一轮一轮地做。** 扫一遍所有行。只要某个名字需要的名字都已知，就给它定位置。重复，直到某一轮没有定出任何新名字。

```rust
loop {
    let mut placed = false;
    for &(name, ref rule) in lines {
        let Some(spot) = place(name, rule, &spots) else { continue };
        match spots.get(name) {
            Some(&known) => assert!(known == spot, "lines disagree about {name}"),
            None => { spots.insert(name, spot); placed = true; }
        }
    }
    if !placed { return spots; }
}
```

**为什么会结束，为什么是对的。**

1. 每一轮要么至少定出一个新名字，要么就停。名字的数量是有限的。
2. 只用已经定好的名字去定新名字，所以每个位置都来自真实数据。
3. 一个名字被给了两次时，会互相核对，矛盾就会被发现。
4. 依赖于一个没有固定点的环的名字，永远不会被定出来。如果 SHOVEL 是其中之一，代码会直接报错。

**开销。** 最多是 `轮数 × 行数`，这里是 12 × 795 次检查。最坏情况是链条倒着写，每一环要一轮：O(行数²)。如果从 SHOVEL 出发往回搜索并缓存每个名字，就是 O(行数)，但要处理同一个名字被定义多次的情况。

### 怎样信任它

- 测试：题目的例子和它的每一步、题目里每种行的例子、一致或矛盾的重复行、奇数间距的中点、没有固定点的环、空行和 CRLF，以及错误输入。
- 另写的 Python 检查得到同样的答案。
- **手动变异。** 7 个里有 2 个在加测试之前没被抓到：中点只检查 `x` 是否为奇数，以及删掉空行过滤。

### 收获

- **先看输入，再选工具。** 如果是方程，公式库是对的工具。这份输入只有查找。
- **重复直到不再变化。** 当值依赖于其他值、而顺序未知时，这是一种简单的做法。
- **数据给了两次，就核对是否一致。** 这是免费的校验。
- **不需要的就忽略。** 输入提到了 893 个名字，只有 245 个能定出位置。其余的和 SHOVEL 无关。
