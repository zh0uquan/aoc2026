/// Counts squares with a tree on all 4 corners: grid-aligned only (part 1), any rotation (part 2).
fn solve(input: &str) -> (u64, u64) {
    let grid = parse(input);
    (count_squares(&grid, false), count_squares(&grid, true))
}

/// Rows of the map as bytes, checked to be equal-length rows of `#` and `.`.
fn parse(input: &str) -> Vec<&[u8]> {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let width = rows.first().map_or(0, |r| r.len());
    for (r, row) in rows.iter().enumerate() {
        assert!(
            row.len() == width,
            "row {r} has {} cells, expected {width}",
            row.len()
        );
        if let Some(&c) = row.iter().find(|&&c| c != b'#' && c != b'.') {
            panic!("bad cell {:?} in row {r}", c as char);
        }
    }
    rows
}

/// Counts each square once, from its top corner T (the top-left one when the top is flat).
///
/// The side from T to its right-hand corner steps `a >= 1` right and `b >= 0` down, so the
/// corners are T, T + (a, b) right, T + (-b, a) left and T + (a - b, a + b) bottom, as
/// (right, down). `b = 0` is grid-aligned; `tilted` allows `b >= 1` too.
fn count_squares(grid: &[&[u8]], tilted: bool) -> u64 {
    let h = grid.len();
    let w = grid.first().map_or(0, |r| r.len());
    let tree = |y: usize, x: usize| grid[y][x] == b'#';
    let mut count = 0;
    for y in 0..h {
        for x in (0..w).filter(|&x| tree(y, x)) {
            // b <= x keeps the left corner on the map.
            for b in 0..=if tilted { x } else { 0 } {
                // Keep x + a < w and y + a + b < h, so the right and bottom corners fit too.
                for a in 1..(w - x).min((h - y).saturating_sub(b)) {
                    let others = [(y + b, x + a), (y + a, x - b), (y + a + b, x + a - b)];
                    count += u64::from(others.iter().all(|&(cy, cx)| tree(cy, cx)));
                }
            }
        }
    }
    count
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn part1(map: &[&str]) -> u64 {
        solve(&map.join("\n")).0
    }

    fn part2(map: &[&str]) -> u64 {
        solve(&map.join("\n")).1
    }

    #[test]
    fn part2_maps_with_one_square() {
        assert_eq!(part2(&["#...#", ".....", ".....", ".....", "#...#"]), 1);
        assert_eq!(part2(&[".#...", "....#", ".....", "#....", "...#."]), 1);
        assert_eq!(part2(&["..#..", ".....", "#...#", ".....", "..#.."]), 1);
        let tilted = [
            "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
        ];
        assert_eq!(part2(&tilted), 1);
    }

    #[test]
    fn part2_maps_with_six_squares() {
        let grid = [
            "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
        ];
        assert_eq!((part1(&grid), part2(&grid)), (5, 6));
        let tilted = [
            "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
        ];
        assert_eq!((part1(&tilted), part2(&tilted)), (0, 6));
    }

    #[test]
    fn part2_dense_map_has_five() {
        let map = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        assert_eq!((part1(&map), part2(&map)), (1, 5));
    }

    #[test]
    fn part2_full_seven_by_seven_has_196() {
        assert_eq!((part1(&["#######"; 7]), part2(&["#######"; 7])), (91, 196));
    }

    #[test]
    fn part2_rectangle_is_still_not_a_square() {
        assert_eq!(part2(&["#..#", "....", "#..#"]), 0);
    }

    #[test]
    fn maps_with_one_square() {
        assert_eq!(part1(&["#...#", ".....", ".....", ".....", "#...#"]), 1);
        assert_eq!(part1(&[".#..#", ".....", ".....", ".#..#", "....."]), 1);
        assert_eq!(part1(&[".....", ".....", ".##..", ".##..", "....."]), 1);
        assert_eq!(part1(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]), 1);
    }

    #[test]
    fn maps_with_two_squares() {
        assert_eq!(part1(&["#..#", ".##.", ".##.", "#..#"]), 2);
        assert_eq!(part1(&["#...#", ".....", "..#.#", ".....", "#.#.#"]), 2);
        let wide = [
            "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
        ];
        assert_eq!(part1(&wide), 2);
        assert_eq!(part1(&[".##..", ".##.#", ".....", "#.##.", "..##."]), 2);
    }

    #[test]
    fn four_small_squares_and_one_large() {
        assert_eq!(part1(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"]), 5);
    }

    #[test]
    fn full_five_by_five_has_thirty() {
        assert_eq!(part1(&["#####"; 5]), 30);
    }

    #[test]
    fn rectangle_is_not_a_square() {
        assert_eq!(part1(&["#..#", "....", "#..#"]), 0);
    }

    #[test]
    fn crlf_and_trailing_newline_are_ignored() {
        assert_eq!(solve("##\r\n##\r\n").0, 1);
    }

    #[test]
    fn empty_map_has_no_squares() {
        assert_eq!(solve("").0, 0);
    }

    #[test]
    #[should_panic(expected = "row 1 has 2 cells, expected 3")]
    fn short_row_is_rejected() {
        solve("###\n##\n");
    }

    #[test]
    #[should_panic(expected = "row 1 has 3 cells, expected 2")]
    fn long_row_is_rejected() {
        solve("##\n###\n");
    }

    #[test]
    #[should_panic(expected = "bad cell 'x' in row 0")]
    fn unknown_cell_is_rejected() {
        solve(".x.\n");
    }
}
