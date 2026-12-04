/// Part 1 counts grid-aligned squares with a tree on all 4 corners. Part 2 is not out yet.
fn solve(input: &str) -> (u64, u64) {
    (count_squares(&parse(input)), 0)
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

/// Counts each square once, from its top-left tree, trying every side that fits the map.
fn count_squares(grid: &[&[u8]]) -> u64 {
    let h = grid.len();
    let w = grid.first().map_or(0, |r| r.len());
    let tree = |y: usize, x: usize| grid[y][x] == b'#';
    let mut count = 0;
    for y in 0..h {
        for x in (0..w).filter(|&x| tree(y, x)) {
            // Keep y + l < h and x + l < w, so every corner is on the map.
            for l in 1..(h - y).min(w - x) {
                if tree(y, x + l) && tree(y + l, x) && tree(y + l, x + l) {
                    count += 1;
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
