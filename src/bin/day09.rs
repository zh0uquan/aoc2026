use std::collections::VecDeque;

/// The board, one row of tile bytes per line.
type Grid = Vec<Vec<u8>>;

/// Part 1 sums the print time of every trace known after deducing what it can. Part 2 repairs
/// every damaged trace into one loop through all tiles, then sums the same way.
fn solve(input: &str) -> (u64, u64) {
    let mut grid = parse(input);
    let mut full = grid.clone();
    deduce(&mut grid);
    repair(&mut full);
    (print_time(&grid), print_time(&full))
}

/// Fills in every damaged trace so all tiles form one loop, or panics naming a tile it cannot
/// settle.
///
/// Each side of a tile is a door: open (the loop crosses it), shut, or unknown. Every tile has
/// exactly 2 open doors, so 2 open doors shut the rest, and 2 doors that could open both open.
/// The joins made so far form paths. Opening the door between the 2 ends of one path closes a
/// loop, so that door shuts unless the path already holds every tile.
fn repair(grid: &mut Grid) {
    let original = grid.clone();
    let mut doors = Doors::new(&original);
    while let Some(id) = doors.queue.pop_front() {
        doors.settle(id);
    }
    for (id, tile) in doors.doors.iter().enumerate() {
        let (r, c) = (id / doors.width, id % doors.width);
        if grid[r][c] == b'#' {
            continue;
        }
        let open = tile.map(|d| {
            d.unwrap_or_else(|| panic!("the loop is still unknown at row {r}, column {c}"))
        });
        grid[r][c] = SHAPES.iter().find(|s| s.1 == open).expect("2 open doors").0;
    }
}

/// Part 2's state: each tile's doors in `DIRS` order, and the paths the open doors make, kept
/// in a union-find whose roots know their path's size and 2 ends.
struct Doors<'a> {
    grid: &'a Grid,
    width: usize,
    tiles: usize,
    doors: Vec<[Option<bool>; 4]>,
    parent: Vec<usize>,
    size: Vec<usize>,
    ends: Vec<(usize, usize)>,
    queue: VecDeque<usize>,
}

impl<'a> Doors<'a> {
    /// Shuts every door to the edge or a wall, then copies the doors of every known trace.
    fn new(grid: &'a Grid) -> Self {
        let width = grid.first().map_or(0, Vec::len);
        let n = grid.len() * width;
        let mut doors = Doors {
            grid,
            width,
            tiles: grid.iter().flatten().filter(|&&t| t != b'#').count(),
            doors: vec![[None; 4]; n],
            parent: (0..n).collect(),
            size: vec![1; n],
            ends: (0..n).map(|id| (id, id)).collect(),
            queue: VecDeque::new(),
        };
        for id in 0..n {
            for d in 0..4 {
                if doors.neighbor(id, d).is_none() {
                    doors.doors[id][d] = Some(false);
                }
            }
        }
        for id in 0..n {
            if let Some(open) = sides(doors.tile(id)) {
                for (d, &o) in open.iter().enumerate() {
                    doors.set(id, d, o);
                }
            }
            if doors.tile(id) != b'#' {
                doors.queue.push_back(id);
            }
        }
        doors
    }

    fn tile(&self, id: usize) -> u8 {
        self.grid[id / self.width][id % self.width]
    }

    /// The tile behind door `d` of `id`, or `None` for the edge or a wall.
    fn neighbor(&self, id: usize, d: usize) -> Option<usize> {
        let (r, c) = step(self.grid, id / self.width, id % self.width, d)?;
        (self.grid[r][c] != b'#').then_some(r * self.width + c)
    }

    fn find(&mut self, mut id: usize) -> usize {
        while self.parent[id] != id {
            self.parent[id] = self.parent[self.parent[id]];
            id = self.parent[id];
        }
        id
    }

    fn open(&self, id: usize) -> usize {
        self.doors[id].iter().filter(|&&d| d == Some(true)).count()
    }

    /// Applies the 3 rules to the unknown doors of `id`.
    fn settle(&mut self, id: usize) {
        self.shut_small_loops(id);
        let open = self.open(id);
        let unknown = self.doors[id].iter().filter(|d| d.is_none()).count();
        let (r, c) = (id / self.width, id % self.width);
        assert!(open + unknown >= 2, "no shape fits at row {r}, column {c}");
        let fill = match (open, unknown) {
            (2, _) => false,
            (o, u) if o + u == 2 => true,
            _ => return,
        };
        for d in 0..4 {
            if self.doors[id][d].is_none() {
                self.set(id, d, fill);
            }
        }
    }

    /// Shuts each unknown door of `id` that leads back into its own path, unless that path
    /// already holds every tile and the door closes the one big loop.
    fn shut_small_loops(&mut self, id: usize) {
        for d in 0..4 {
            if self.doors[id][d].is_none() {
                let n = self.neighbor(id, d).expect("unknown doors lead to tiles");
                let root = self.find(id);
                if root == self.find(n) && self.size[root] < self.tiles {
                    self.set(id, d, false);
                }
            }
        }
    }

    /// Sets door `d` of `id` and the matching door of its neighbor, then queues both tiles.
    fn set(&mut self, id: usize, d: usize, open: bool) {
        let (r, c) = (id / self.width, id % self.width);
        if let Some(o) = self.doors[id][d] {
            return assert!(o == open, "sides disagree at row {r}, column {c}");
        }
        let n = self.neighbor(id, d).expect("unknown doors lead to tiles");
        assert!(
            self.doors[n][opposite(d)].is_none_or(|o| o == open),
            "sides disagree at row {r}, column {c}"
        );
        self.doors[id][d] = Some(open);
        self.doors[n][opposite(d)] = Some(open);
        self.queue.extend([id, n]);
        if open {
            self.join(id, n);
        }
    }

    /// Merges the paths through `a` and `b`, which just opened the door between them.
    fn join(&mut self, a: usize, b: usize) {
        for t in [a, b] {
            let (r, c) = (t / self.width, t % self.width);
            assert!(self.open(t) <= 2, "no shape fits at row {r}, column {c}");
        }
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            let (r, c) = (a / self.width, a % self.width);
            assert!(
                self.size[ra] == self.tiles,
                "a loop misses some tiles at row {r}, column {c}"
            );
            return;
        }
        let far = |(x, y): (usize, usize), t: usize| if x == t { y } else { x };
        let ends = (far(self.ends[ra], a), far(self.ends[rb], b));
        self.parent[ra] = rb;
        self.size[rb] += self.size[ra];
        self.ends[rb] = ends;
        self.queue.extend([ends.0, ends.1]);
    }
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
    use super::{deduce, parse, print_time, repair, solve};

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

    fn repaired(rows: &[&str]) -> Vec<String> {
        let mut grid = parse(&board(rows));
        repair(&mut grid);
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
        assert_eq!(print_time(&parse(&board(&rows))), 26338);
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

    #[test]
    fn small_example_repairs_into_one_loop() {
        let want = ["F-7#F7", "L7|FJ|", "FJLJFJ", "L7F7L7", "FJ|L7|", "L-J#LJ"];
        assert_eq!(repaired(&SMALL), want);
    }

    #[test]
    fn small_example_repaired_takes_662985() {
        assert_eq!(solve(&board(&SMALL)).1, 662985);
    }

    #[test]
    fn large_example_repairs_into_one_loop() {
        let want = [
            "F7F-7F7F-7",
            "|||FJ||L7|",
            "||||FJL-J|",
            "|LJLJF---J",
            "L--7#L---7",
            "F--JF-7F7|",
            "|F7#L7||||",
            "|||F7|LJLJ",
            "|||||L---7",
            "LJLJL----J",
        ];
        assert_eq!(repaired(&LARGE), want);
    }

    #[test]
    fn large_example_repaired_takes_2663193() {
        assert_eq!(solve(&board(&LARGE)).1, 2663193);
    }

    #[test]
    fn the_rules_close_a_door_that_would_make_a_small_loop() {
        // Corners force F-E-A-B on the left; B-F would close a 4-tile loop on 8 tiles.
        assert_eq!(repaired(&["....", "...."]), ["F--7", "L--J"]);
    }

    #[test]
    #[should_panic(expected = "the loop is still unknown at row 0, column 1")]
    fn a_board_with_more_than_one_loop_is_rejected() {
        repaired(&["....", "....", "....", "...."]);
    }

    #[test]
    #[should_panic(expected = "a loop misses some tiles at row 1, column 0")]
    fn two_small_loops_are_rejected() {
        repaired(&["F7F7", "LJLJ"]);
    }

    #[test]
    #[should_panic(expected = "sides disagree at row 0, column 0")]
    fn a_trace_joining_the_edge_is_rejected() {
        repaired(&["-|"]);
    }

    #[test]
    #[should_panic(expected = "no shape fits at row 1, column 1")]
    fn a_tile_with_3_joins_is_rejected() {
        repaired(&["#F7", "F.J", "LJ#"]);
    }

    #[test]
    #[should_panic(expected = "no shape fits at row 0, column 1")]
    fn a_walled_in_tile_is_rejected() {
        repaired(&["#.#"]);
    }
}
