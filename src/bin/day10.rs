use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// One region, one row of tile bytes per line.
type Grid = Vec<Vec<u8>>;

/// Part 1 multiplies, over every region, the fewest moves that put each robot in a shelter.
/// Part 2 does the same when every instruction goes to all robots in the region at once.
fn solve(input: &str) -> (u64, u64) {
    let grids: Vec<Grid> = input
        .split("\n\n")
        .filter(|r| !r.trim().is_empty())
        .map(parse)
        .collect();
    let product = |count: fn(&Grid) -> u64| {
        grids
            .iter()
            .map(count)
            .try_fold(1u64, u64::checked_mul)
            .expect("product overflows u64")
    };
    (product(fewest_moves), product(fewest_broadcasts))
}

/// Fewest instructions, each sent to every robot at once, that put all robots in shelters at
/// the same time. A* over the robots' joint positions.
///
/// One instruction moves each robot at most 1 step, so the farthest robot's distance to its
/// shelter is a floor on the instructions left. The floor never overshoots and changes by at
/// most 1 per instruction, so the first time the goal leaves the queue, its count is the fewest.
fn fewest_broadcasts(grid: &Grid) -> u64 {
    let next = moves_table(grid);
    let dist = shelter_distances(grid, &next);
    let floor = |state: &[usize]| {
        state
            .iter()
            .map(|&p| dist[p].expect("every robot's area has a shelter"))
            .max()
            .unwrap_or(0)
    };
    let width = grid[0].len();
    let start: Vec<usize> = (0..next.len())
        .filter(|&p| grid[p / width][p % width] == b'@')
        .collect();
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((floor(&start), 0, start))]);
    while let Some(Reverse((_, steps, state))) = queue.pop() {
        if floor(&state) == 0 {
            return steps;
        }
        if best[&state] < steps {
            continue;
        }
        for d in [0, 1, 2, 3] {
            let after: Vec<usize> = state.iter().map(|&p| next[p][d]).collect();
            if best.get(&after).is_none_or(|&b| steps + 1 < b) {
                best.insert(after.clone(), steps + 1);
                queue.push(Reverse((steps + 1 + floor(&after), steps + 1, after)));
            }
        }
    }
    panic!("the robots can never all be in shelters at once")
}

/// For each tile, numbered row by row, where one step up, down, left or right lands. A wall
/// or the edge leaves the robot where it is.
fn moves_table(grid: &Grid) -> Vec<[usize; 4]> {
    let width = grid[0].len();
    let open = |r: usize, c: usize| {
        grid.get(r)
            .and_then(|row| row.get(c))
            .is_some_and(|&t| t != b'#')
    };
    (0..grid.len() * width)
        .map(|p| {
            let (r, c) = (p / width, p % width);
            let to = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];
            to.map(|(tr, tc)| if open(tr, tc) { tr * width + tc } else { p })
        })
        .collect()
}

/// Steps from each tile to the nearest shelter, by one search from all shelters at once.
/// Each area holds 1 shelter, so this is the distance to that area's own shelter.
fn shelter_distances(grid: &Grid, next: &[[usize; 4]]) -> Vec<Option<u64>> {
    let width = grid[0].len();
    let mut dist = vec![None; next.len()];
    let mut queue: VecDeque<usize> = (0..next.len())
        .filter(|&p| grid[p / width][p % width] == b'S')
        .collect();
    for &p in &queue {
        dist[p] = Some(0);
    }
    while let Some(p) = queue.pop_front() {
        let d = dist[p].expect("queued tiles have a distance");
        for &q in &next[p] {
            if dist[q].is_none() {
                dist[q] = Some(d + 1);
                queue.push_back(q);
            }
        }
    }
    dist
}

/// The sum of each robot's shortest path to a shelter.
///
/// Every robot must sit in a walled area with no other robot and exactly 1 shelter. Then robots
/// never meet, so each one walks its own shortest path, and the paths simply add up.
fn fewest_moves(grid: &Grid) -> u64 {
    let mut total: u64 = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            if tile == b'@' {
                total = total
                    .checked_add(moves(grid, (r, c)))
                    .expect("moves overflow u64");
            }
        }
    }
    total
}

/// Breadth-first search over the robot's whole area: the steps to its only shelter.
fn moves(grid: &Grid, start: (usize, usize)) -> u64 {
    let mut dist = vec![vec![None; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    let (mut robots, mut shelters, mut found) = (0, 0, 0);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].expect("queued tiles have a distance");
        match grid[r][c] {
            b'@' => robots += 1,
            b'S' => (shelters, found) = (shelters + 1, d),
            _ => {}
        }
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            if grid
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|&t| t != b'#')
                && dist[nr][nc].is_none()
            {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    let (r, c) = start;
    assert!(
        robots == 1 && shelters == 1,
        "the robot at row {r}, column {c} shares its area with {robots} robots and {shelters} shelters"
    );
    found
}

/// Equal-length rows of `#`, `.`, `@` and `S`.
fn parse(region: &str) -> Grid {
    let grid: Grid = region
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
        if let Some(c) = row.iter().position(|t| !b"#.@S".contains(t)) {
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
    use super::{fewest_broadcasts, fewest_moves, parse, solve};

    const FIRST: [&str; 7] = [
        "###################",
        "#@#...#@....#@....#",
        "#.#.#.#.###.#.#####",
        "#...#.#.#.#.#.#...#",
        "#.#####.#.#.#.#.#.#",
        "#....S#...#S#...#S#",
        "###################",
    ];

    const SECOND: [&str; 7] = [
        "#########################",
        "#@..#.#@....#@..#.#@....#",
        "#.###.#.#####.#.#.#####.#",
        "#.....#.#...#.#.#.#.#...#",
        "#####.#.#.###.###.#.#.###",
        "#....S#....S#....S#....S#",
        "#########################",
    ];

    const THIRD: [&str; 9] = [
        "#########################",
        "#@..#...#@....#.#@......#",
        "#.#.#.#.#.#####.#.#.#####",
        "#.#...#.#.#.....#.#.....#",
        "#.#######.#.###.#.#####.#",
        "#...#...#.#...#.#.#...#.#",
        "#.#.#.###.###.#.#.###.#.#",
        "#.#....S#.....#S#...#..S#",
        "#########################",
    ];

    fn region(rows: &[&str]) -> String {
        rows.join("\n")
    }

    #[test]
    fn first_region_takes_28() {
        assert_eq!(fewest_moves(&parse(&region(&FIRST))), 28);
    }

    #[test]
    fn second_region_takes_36() {
        assert_eq!(fewest_moves(&parse(&region(&SECOND))), 36);
    }

    #[test]
    fn third_region_takes_48() {
        assert_eq!(fewest_moves(&parse(&region(&THIRD))), 48);
    }

    #[test]
    fn example_product_is_48384() {
        let input = [region(&FIRST), region(&SECOND), region(&THIRD)].join("\n\n");
        assert_eq!(solve(&input).0, 48384);
    }

    #[test]
    #[should_panic(
        expected = "the robot at row 1, column 1 shares its area with 2 robots and 1 shelters"
    )]
    fn two_robots_in_one_area_are_rejected() {
        solve("######\n#@.@S#\n######\n");
    }

    #[test]
    #[should_panic(
        expected = "the robot at row 1, column 1 shares its area with 1 robots and 0 shelters"
    )]
    fn a_robot_with_no_shelter_is_rejected() {
        solve("####\n#@.#\n####\n");
    }

    #[test]
    #[should_panic(
        expected = "the robot at row 1, column 1 shares its area with 1 robots and 2 shelters"
    )]
    fn a_robot_with_2_shelters_is_rejected() {
        solve("#####\n#@SS#\n#####\n");
    }

    #[test]
    #[should_panic(expected = "row 1 has 2 tiles, expected 3")]
    fn ragged_rows_are_rejected() {
        solve("###\n#@\n###\n");
    }

    #[test]
    #[should_panic(expected = "bad tile 'x' at row 1, column 2")]
    fn unknown_tile_is_rejected() {
        solve("####\n#@xS\n####\n");
    }

    #[test]
    #[should_panic(expected = "product overflows u64")]
    fn a_product_past_u64_is_rejected() {
        // 65 regions of 2 moves each multiply to 2^65.
        solve(&["@.S"; 65].join("\n\n"));
    }

    #[test]
    fn an_open_edge_is_not_a_way_out() {
        // No walls around: the search must stop at the edge.
        assert_eq!(fewest_moves(&parse("@.S")), 2);
    }

    #[test]
    fn first_region_takes_21_broadcasts() {
        assert_eq!(fewest_broadcasts(&parse(&region(&FIRST))), 21);
    }

    #[test]
    fn second_region_takes_16_broadcasts() {
        assert_eq!(fewest_broadcasts(&parse(&region(&SECOND))), 16);
    }

    #[test]
    fn third_region_takes_34_broadcasts() {
        assert_eq!(fewest_broadcasts(&parse(&region(&THIRD))), 34);
    }

    #[test]
    fn example_broadcast_product_is_11424() {
        let input = [region(&FIRST), region(&SECOND), region(&THIRD)].join("\n\n");
        assert_eq!(solve(&input).1, 11424);
    }

    #[test]
    fn a_robot_waits_in_a_shelter_against_a_wall() {
        // RRR: the top robot is home after 1 and the wall holds it there for 2 more.
        let rows = ["######", "#@S###", "######", "#@..S#", "######"];
        assert_eq!(fewest_broadcasts(&parse(&region(&rows))), 3);
    }

    #[test]
    #[should_panic(expected = "the robots can never all be in shelters at once")]
    fn robots_that_can_never_line_up_are_rejected() {
        // Moving right or left shifts both robots, and a wall only ever holds back the one
        // that is ahead, so the top robot can never be 2 right of the bottom one.
        solve("#####\n#@.S#\n#####\n#S.@#\n#####\n");
    }
}
