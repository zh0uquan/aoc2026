use std::collections::VecDeque;

/// The board, one row of tile bytes per line.
type Grid = Vec<Vec<u8>>;

/// Part 1 sums the print time of every trace known after deducing what it can. Part 2 is not
/// out yet.
fn solve(input: &str) -> (u64, u64) {
    let mut grid = parse(input);
    deduce(&mut grid);
    (print_time(&grid), 0)
}

/// Up, down, left, right as (row step, column step).
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Each trace and the sides it joins, in `DIRS` order, with its base print time.
const SHAPES: [(u8, [bool; 4], u64); 6] = [
    (b'|', [true, true, false, false], 2),
    (b'-', [false, false, true, true], 3),
    (b'F', [false, true, false, true], 5),
    (b'7', [false, true, true, false], 7),
    (b'L', [true, false, false, true], 11),
    (b'J', [true, false, true, false], 13),
];

/// The sides `tile` joins, or `None` for `#` and `.`.
fn sides(tile: u8) -> Option<[bool; 4]> {
    SHAPES.iter().find(|s| s.0 == tile).map(|s| s.1)
}

/// The side opposite side `d` in `DIRS` order: up and down swap, left and right swap.
fn opposite(d: usize) -> usize {
    d ^ 1
}

/// Fills in every damaged trace whose shape can only be one thing.
///
/// Each side of a `.` is known to join (the neighbor is a trace pointing back), known not to
/// join (a wall, the edge, or a trace pointing away), or unknown (another `.`). Every trace
/// joins exactly 2 sides, so 2 known joins or 2 known non-joins settle the shape. A tile that
/// gets a shape puts its `.` neighbors back in the queue, since their sides just changed.
fn deduce(grid: &mut Grid) {
    let mut queue: VecDeque<(usize, usize)> = (0..grid.len())
        .flat_map(|r| (0..grid[r].len()).map(move |c| (r, c)))
        .filter(|&(r, c)| grid[r][c] == b'.')
        .collect();
    while let Some((r, c)) = queue.pop_front() {
        if grid[r][c] != b'.' {
            continue;
        }
        let known: Vec<Option<bool>> = (0..4).map(|d| side(grid, r, c, d)).collect();
        let joins = known.iter().filter(|&&s| s == Some(true)).count();
        let walls = known.iter().filter(|&&s| s == Some(false)).count();
        assert!(
            joins <= 2 && walls <= 2,
            "no shape fits at row {r}, column {c}"
        );
        let want: [bool; 4] = match (joins, walls) {
            (2, _) => std::array::from_fn(|d| known[d] == Some(true)),
            (_, 2) => std::array::from_fn(|d| known[d] != Some(false)),
            _ => continue,
        };
        grid[r][c] = SHAPES.iter().find(|s| s.1 == want).expect("2 sides").0;
        for d in 0..4 {
            if let Some((nr, nc)) = step(grid, r, c, d)
                && grid[nr][nc] == b'.'
            {
                queue.push_back((nr, nc));
            }
        }
    }
}

/// Whether the `.` at (r, c) joins side `d`: `Some(true)`, `Some(false)`, or `None` if unknown.
fn side(grid: &Grid, r: usize, c: usize, d: usize) -> Option<bool> {
    let Some((nr, nc)) = step(grid, r, c, d) else {
        return Some(false);
    };
    match grid[nr][nc] {
        b'.' => None,
        b'#' => Some(false),
        tile => sides(tile).map(|s| s[opposite(d)]),
    }
}

/// The neighbor of (r, c) on side `d`, or `None` past the edge.
fn step(grid: &Grid, r: usize, c: usize, d: usize) -> Option<(usize, usize)> {
    let (dr, dc) = DIRS[d];
    let nr = r.checked_add_signed(dr).filter(|&nr| nr < grid.len())?;
    let nc = c.checked_add_signed(dc).filter(|&nc| nc < grid[nr].len())?;
    Some((nr, nc))
}

/// Base time times (1 + row + 1000 * column), summed over every known trace.
fn print_time(grid: &Grid) -> u64 {
    let mut total: u64 = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            if let Some(&(_, _, base)) = SHAPES.iter().find(|s| s.0 == tile) {
                let factor = 1 + r as u64 + 1000 * c as u64;
                let time = base.checked_mul(factor).expect("time overflows u64");
                total = total.checked_add(time).expect("time overflows u64");
            }
        }
    }
    total
}

/// Equal-length rows of `#`, `.`, `|`, `-`, `F`, `7`, `L` and `J`.
fn parse(input: &str) -> Grid {
    let grid: Grid = input
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(|l| l.as_bytes().to_vec())
        .collect();
    let width = grid.first().map_or(0, Vec::len);
    for (r, row) in grid.iter().enumerate() {
        assert!(
            row.len() == width,
            "row {r} has {} tiles, expected {width}",
            row.len()
        );
        if let Some(c) = row
            .iter()
            .position(|&t| t != b'#' && t != b'.' && sides(t).is_none())
        {
            panic!("bad tile {:?} at row {r}, column {c}", row[c] as char);
        }
    }
    grid
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{deduce, parse, solve};

    fn board(rows: &[&str]) -> String {
        rows.join("\n")
    }

    fn deduced(rows: &[&str]) -> Vec<String> {
        let mut grid = parse(&board(rows));
        deduce(&mut grid);
        grid.into_iter()
            .map(|r| String::from_utf8(r).unwrap())
            .collect()
    }

    const SMALL: [&str; 6] = ["...#..", "......", "F...F.", "L..7..", "......", "...#.."];

    const LARGE: [&str; 10] = [
        "..........",
        ".|.F..|...",
        "..|....-..",
        "...L.F-..J",
        "L...#...-.",
        ".....-...|",
        "..7#L..|..",
        "|.........",
        "..||..-.-.",
        "..........",
    ];

    #[test]
    fn small_example_deduces_the_puzzle_board() {
        let want = ["F-7#F7", "L.....", "F..JF.", "L..7..", "F.....", "L-J#LJ"];
        assert_eq!(deduced(&SMALL), want);
    }

    #[test]
    fn small_example_takes_290521() {
        assert_eq!(solve(&board(&SMALL)).0, 290521);
    }

    #[test]
    fn ring_takes_50104() {
        assert_eq!(solve(&board(&["F-7", "|#|", "L-J"])).0, 50104);
    }

    #[test]
    fn large_example_deduces_the_puzzle_board() {
        let want = [
            "F7F-.....7",
            "|||F..|L..",
            "..||FJL-..",
            "...LJF-..J",
            "L..7#L..-7",
            "F..JF-.F7|",
            "|F7#L..|||",
            "|||F...JLJ",
            "||||..---7",
            "LJLJL----J",
        ];
        assert_eq!(deduced(&LARGE), want);
    }

    #[test]
    fn large_example_takes_1853455() {
        assert_eq!(solve(&board(&LARGE)).0, 1853455);
    }

    #[test]
    fn position_factor_from_the_puzzle_text() {
        // A J at the bottom-right of a board 26 tall and 3 wide: 13 * (1 + 25 + 2000).
        let mut rows = vec!["###"; 25];
        rows.push("##J");
        assert_eq!(solve(&board(&rows)).0, 26338);
    }

    #[test]
    #[should_panic(expected = "no shape fits at row 0, column 0")]
    fn a_tile_walled_in_on_3_sides_is_rejected() {
        solve(".#\n#.\n");
    }

    #[test]
    #[should_panic(expected = "no shape fits at row 1, column 1")]
    fn a_tile_joined_from_all_4_sides_is_rejected() {
        solve("#|#\n-.-\n#|#\n");
    }

    #[test]
    #[should_panic(expected = "row 1 has 2 tiles, expected 3")]
    fn ragged_rows_are_rejected() {
        solve("...\n..\n");
    }

    #[test]
    #[should_panic(expected = "row 1 has 3 tiles, expected 2")]
    fn a_longer_row_is_rejected() {
        solve("..\n...\n");
    }

    #[test]
    #[should_panic(expected = "bad tile 'x' at row 0, column 1")]
    fn unknown_tile_is_rejected() {
        solve(".x.\n");
    }
}
