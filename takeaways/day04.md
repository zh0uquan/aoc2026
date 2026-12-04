# Day 4: Perilous Pier · 第 4 天

[English](#english) · [中文](#中文) · [Puzzle / 题目](https://adventofcode.com/2026/day/4)

## English

Each barcode is a row of colors, with `?` where a color can't be read. A printer repeats a pattern of length `p` until the barcode is full. Find the smallest `p` that prints every known color, then sum it over all barcodes.

### Part 1: find the smallest period

**Spot → slot.** With a pattern of length `p`, spot `i` is printed by slot `i % p`. Every spot in one slot gets the same color.

**The check.** A `p` works if each slot needs at most one known color. `?` matches anything, so it never clashes.

```rust
fn fits(code: &[u8], p: usize) -> bool {
    let mut slots = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate().filter(|&(_, &c)| c != b'?') {
        let slot = &mut slots[i % p];
        if *slot != b'?' && *slot != c {
            return false;
        }
        *slot = c;
    }
    true
}
```

**The search.** Try `p = 1, 2, 3, …` and stop at the first one that fits. When `p` equals the length, every spot has its own slot, so the search always ends there.

`o??v???y` has o at spot 0, v at 3, and y at 7:

| `p` | Slots of o, v, y | Clash? |
|---|---|---|
| 1 | 0, 0, 0 | ✗ |
| 2 | 0, 1, 1 | ✗ |
| 3 | 0, 0, 1 | ✗ |
| 4 | 0, 3, 3 | ✗ |
| 5 | 0, 3, 2 | ✓, answer 5 |

**Cost.** At most `len` values of `p`, each one pass over the barcode: O(len²) per barcode. The input has 3,970 barcodes of length 2 to 8, so it runs in under 0.01 s.

### Your ideas along the way

**First guess: least common colors.** Counting colors can't work. `rgbrgbrgbr`, `o??v???y` and `??bg?v??` all use 3 colors, but their answers are 3, 5 and 4. Where a color sits matters, not how often it appears.

**Second idea: clean up the `?`, then take the length.**

| Rule | Safe? | Why |
|---|---|---|
| Cut `?` off both ends | ✓ | Shifting every spot by the same amount keeps the same slot groups |
| All `?` → 1 | ✓ | No known color, so a 1-color pattern works |
| Squeeze `??…` between colors to one `#` | ✗ | It changes the gaps, and the gaps decide `i % p` |

Taking the length gives an **upper limit**: a pattern that long always works. But repeats can make it shorter. `rgbrgbrgbr` has length 10, and its answer is 3. `r??g` cleans to `r#g` (length 3), but `rg` prints `rgrg`, so the answer is 2.

### Lessons

- **"Repeat with period p" means "group by `i % p`."** Most periodic puzzles turn into this check.
- **Unknowns are free.** A wildcard adds no constraint, so skip it instead of cleaning it up.
- **Test a shortcut against a tiny counterexample.** `r??g` and `rr` broke the cleanup idea with only 2 to 4 letters.
- **An answer that is always possible is only an upper limit.** The real question is how far below it you can go.
- **Search the small side first.** Trying `p` upward means the first fit is the answer, with no need to compare.

## 中文

每个条形码是一排颜色，看不清的位置用 `?` 表示。打印机会不断重复一个长度为 `p` 的图案，直到条形码打满。找出能打出所有已知颜色的最小 `p`，再把所有条形码的结果加起来。

### 第 1 部分：找最小周期

**位置 → 槽位。** 图案长度为 `p` 时，第 `i` 个位置由第 `i % p` 个槽位打印。同一个槽位里的所有位置颜色都一样。

**检查。** 如果每个槽位最多只需要一种已知颜色，这个 `p` 就可行。`?` 可以是任何颜色，所以永远不会冲突。

```rust
fn fits(code: &[u8], p: usize) -> bool {
    let mut slots = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate().filter(|&(_, &c)| c != b'?') {
        let slot = &mut slots[i % p];
        if *slot != b'?' && *slot != c {
            return false;
        }
        *slot = c;
    }
    true
}
```

**搜索。** 依次尝试 `p = 1, 2, 3, …`，第一个可行的就是答案。当 `p` 等于条形码长度时，每个位置都有自己的槽位，所以搜索一定会在这里结束。

`o??v???y` 中，o 在位置 0，v 在 3，y 在 7：

| `p` | o、v、y 的槽位 | 冲突？ |
|---|---|---|
| 1 | 0, 0, 0 | ✗ |
| 2 | 0, 1, 1 | ✗ |
| 3 | 0, 0, 1 | ✗ |
| 4 | 0, 3, 3 | ✗ |
| 5 | 0, 3, 2 | ✓，答案是 5 |

**开销。** 最多尝试 `len` 个 `p`，每个都扫一遍条形码：每个条形码 O(len²)。输入有 3,970 个条形码，长度 2 到 8，不到 0.01 秒就跑完了。

### 你一路上的思路

**第一个猜想：最少见的颜色。** 数颜色是行不通的。`rgbrgbrgbr`、`o??v???y` 和 `??bg?v??` 都用了 3 种颜色，答案却分别是 3、5 和 4。重要的是颜色在哪个位置，而不是出现了几次。

**第二个思路：先清理 `?`，再取长度。**

| 规则 | 安全吗？ | 原因 |
|---|---|---|
| 去掉两端的 `?` | ✓ | 所有位置平移同样的距离，槽位分组不变 |
| 全是 `?` → 1 | ✓ | 没有已知颜色，1 种颜色的图案就行 |
| 把颜色之间的 `??…` 压成一个 `#` | ✗ | 会改变间距，而间距决定 `i % p` |

取长度只能得到**上限**：这么长的图案一定可行，但有重复时可以更短。`rgbrgbrgbr` 长度是 10，答案却是 3。`r??g` 清理后是 `r#g`（长度 3），但 `rg` 能打出 `rgrg`，所以答案是 2。

### 收获

- **"以周期 p 重复"就是"按 `i % p` 分组"。** 大多数周期类的题都会变成这个检查。
- **未知位置不用管。** 通配符不带来任何约束，直接跳过，不用清理。
- **用很小的反例检验捷径。** `r??g` 和 `rr` 只有 2 到 4 个字母，就推翻了清理的思路。
- **一个总是可行的答案只是上限。** 真正的问题是能比它低多少。
- **从小的一边开始搜索。** 从小到大试 `p`，第一个可行的就是答案，不需要再比较。
