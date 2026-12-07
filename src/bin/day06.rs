use std::collections::{HashMap, HashSet, VecDeque};

/// Each light and the lights it is wired to, both ways.
type Wires = HashMap<u64, HashSet<u64>>;

/// A spot as two numbers: (row, column) on the laid-out grid, or (x, y) on the map.
type Point = (i64, i64);

/// The map spots the puzzle gives for lights 1, 2 and 3.
const ANCHORS: [(u64, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// The light part 2 asks about.
const TARGET: u64 = 2026;

/// Part 1 finds the middle light; part 2 finds where `TARGET` lands on the map.
fn solve(input: &str) -> (u64, String) {
    let wires = parse(input);
    let mid = middle(&wires);
    let (x, y) = place(&wires, &ANCHORS, TARGET);
    (mid, format!("{x},{y}"))
}

/// Where `target` lands on the map once the anchors fix the grid's turn, flip and shift.
///
/// map = M * grid + t. Subtracting anchor a cancels t: map_i - map_a = M * (grid_i - grid_a).
/// Two such pairs give M = [U V] * [u v]^-1, and then map = map_a + M * (grid - grid_a).
fn place(wires: &Wires, anchors: &[(u64, Point); 3], target: u64) -> Point {
    let cells = layout(wires);
    let cell = |light: u64| {
        *cells
            .get(&light)
            .unwrap_or_else(|| panic!("no light {light}"))
    };
    let [(a, map_a), (b, map_b), (c, map_c)] = *anchors;
    let grid_a = cell(a);
    let (u, v) = (sub(cell(b), grid_a), sub(cell(c), grid_a));
    let (big_u, big_v) = (sub(map_b, map_a), sub(map_c, map_a));

    let det = u.0 * v.1 - v.0 * u.1;
    assert!(det != 0, "lights {a}, {b} and {c} are in a line");
    // [u v]^-1 = [[v.1, -v.0], [-u.1, u.0]] / det, multiplied on the left by [U V].
    let scaled = [
        [big_u.0 * v.1 - big_v.0 * u.1, big_v.0 * u.0 - big_u.0 * v.0],
        [big_u.1 * v.1 - big_v.1 * u.1, big_v.1 * u.0 - big_u.1 * v.0],
    ];
    let m = scaled.map(|row| row.map(|x| x / det));
    assert!(
        scaled.iter().flatten().all(|x| x % det == 0) && is_turn_or_flip(m),
        "lights {a}, {b} and {c} do not fit a grid with wired lights 1 apart"
    );
    let (dr, dc) = sub(cell(target), grid_a);
    (
        map_a.0 + m[0][0] * dr + m[0][1] * dc,
        map_a.1 + m[1][0] * dr + m[1][1] * dc,
    )
}

/// Whether `m` keeps lengths: its columns are unit vectors at a right angle. With whole numbers,
/// that leaves exactly the 4 turns and 4 flips.
fn is_turn_or_flip(m: [[i64; 2]; 2]) -> bool {
    m[0][0].pow(2) + m[1][0].pow(2) == 1
        && m[0][1].pow(2) + m[1][1].pow(2) == 1
        && m[0][0] * m[0][1] + m[1][0] * m[1][1] == 0
}

fn sub(p: Point, q: Point) -> Point {
    (p.0 - q.0, p.1 - q.1)
}

/// Each light's (row, column), with some corner at (0, 0). Right up to a turn or flip, which
/// `place` undoes, so which corner it picks does not matter.
fn layout(wires: &Wires) -> HashMap<u64, Point> {
    let corners = corners(wires);
    let from_a = distances(wires, &corners[..1]);
    // The nearest other corner shares a side with corner a; put it at (0, side).
    let b = *corners[1..]
        .iter()
        .min_by_key(|c| from_a[c])
        .expect("4 corners");
    let side = from_a[&b] as i64;
    let from_b = distances(wires, &[b]);
    let cells: HashMap<u64, Point> = wires
        .keys()
        .map(|&light| {
            // On a grid, dist to a is r + c and dist to b is r + (side - c).
            let (da, db) = (from_a[&light] as i64, from_b[&light] as i64);
            (light, ((da + db - side) / 2, (da - db + side) / 2))
        })
        .collect();
    for (light, next) in wires {
        for other in next {
            let (p, q) = (cells[light], cells[other]);
            assert!(
                (p.0 - q.0).abs() + (p.1 - q.1).abs() == 1,
                "the wires do not form a grid: lights {light} and {other}"
            );
        }
    }
    cells
}

/// The lights with 2 wires. A grid has exactly 4.
fn corners(wires: &Wires) -> Vec<u64> {
    let corners: Vec<u64> = wires
        .iter()
        .filter(|(_, next)| next.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    assert!(
        corners.len() == 4,
        "expected 4 corners (lights with 2 wires), found {}",
        corners.len()
    );
    corners
}

/// Steps from each light to the nearest of `starts`, searching by levels.
fn distances(wires: &Wires, starts: &[u64]) -> HashMap<u64, usize> {
    let mut depth: HashMap<u64, usize> = starts.iter().map(|&s| (s, 0)).collect();
    let mut queue: VecDeque<u64> = starts.iter().copied().collect();
    while let Some(light) = queue.pop_front() {
        let d = depth[&light] + 1;
        for &next in &wires[&light] {
            depth.entry(next).or_insert_with(|| {
                queue.push_back(next);
                d
            });
        }
    }
    depth
}

/// Lines like `5-7,6,2`. A set per light, so a wire listed from both ends counts once.
fn parse(input: &str) -> Wires {
    let mut wires = Wires::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (light, others) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("bad line {line:?}"));
        let a = id(light, line);
        for b in others.split(',').map(|o| id(o, line)) {
            wires.entry(a).or_default().insert(b);
            wires.entry(b).or_default().insert(a);
        }
    }
    wires
}

fn id(s: &str, line: &str) -> u64 {
    s.parse()
        .unwrap_or_else(|_| panic!("bad light ID {s:?} in line {line:?}"))
}

/// The light deepest from its nearest corner. Corners are the only lights with 2 wires.
fn middle(wires: &Wires) -> u64 {
    // All 4 corners at once, so depth is the distance to the nearest one.
    let depth = distances(wires, &corners(wires));
    let deepest = *depth.values().max().expect("the 4 corners have a depth");
    let mut lights = depth.iter().filter(|&(_, &d)| d == deepest);
    let (&mid, _) = lights.next().expect("some light has the deepest depth");
    assert!(
        lights.next().is_none(),
        "no single middle light (an even-sided grid has 4)"
    );
    mid
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{Point, middle, parse, place};

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    /// The puzzle's part 2 example spots for lights 1, 2 and 3.
    const EXAMPLE_ANCHORS: [(u64, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    /// Part 1 alone. `solve` also runs part 2, which needs the real puzzle's lights 1, 2 and 3.
    fn solve(input: &str) -> (u64, ()) {
        (middle(&parse(input)), ())
    }

    #[test]
    fn part2_example_light_7_is_at_12_22() {
        assert_eq!(place(&parse(EXAMPLE), &EXAMPLE_ANCHORS, 7), (12, 22));
    }

    #[test]
    fn part2_anchors_land_on_their_own_spots() {
        for (light, spot) in EXAMPLE_ANCHORS {
            assert_eq!(place(&parse(EXAMPLE), &EXAMPLE_ANCHORS, light), spot);
        }
    }

    #[test]
    fn part2_every_turn_and_flip() {
        // grid(3) has light r * 3 + c + 1 at row r, column c. Place it all 8 ways, shifted.
        let turns: [[[i64; 2]; 2]; 8] = [
            [[1, 0], [0, 1]],
            [[0, -1], [1, 0]],
            [[-1, 0], [0, -1]],
            [[0, 1], [-1, 0]],
            [[0, 1], [1, 0]],
            [[1, 0], [0, -1]],
            [[0, -1], [-1, 0]],
            [[-1, 0], [0, 1]],
        ];
        let cell = |light: u64| (((light - 1) / 3) as i64, ((light - 1) % 3) as i64);
        for m in turns {
            let on_map = |light| {
                let (r, c) = cell(light);
                (
                    m[0][0] * r + m[0][1] * c + 40,
                    m[1][0] * r + m[1][1] * c + 70,
                )
            };
            let anchors = [(1, on_map(1)), (3, on_map(3)), (8, on_map(8))];
            for light in 1..=9 {
                assert_eq!(
                    place(&parse(&grid(3)), &anchors, light),
                    on_map(light),
                    "{m:?}"
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "lights 1, 2 and 3 are in a line")]
    fn part2_anchors_in_a_line_are_rejected() {
        place(
            &parse(&grid(3)),
            &[(1, (0, 0)), (2, (0, 1)), (3, (0, 2))],
            5,
        );
    }

    #[test]
    #[should_panic(expected = "do not fit a grid with wired lights 1 apart")]
    fn part2_anchors_too_far_apart_are_rejected() {
        let stretched = [(1, (11, 20)), (2, (10, 22)), (3, (13, 20))];
        place(&parse(EXAMPLE), &stretched, 7);
    }

    #[test]
    #[should_panic(expected = "do not fit a grid with wired lights 1 apart")]
    fn part2_anchors_twice_as_far_apart_are_rejected() {
        // Every gap doubled: M = 2 x a turn, whole numbers but not a turn or flip.
        let doubled = [(1, (11, 20)), (2, (9, 24)), (3, (13, 20))];
        place(&parse(EXAMPLE), &doubled, 7);
    }

    #[test]
    #[should_panic(expected = "do not fit a grid with wired lights 1 apart")]
    fn part2_anchors_needing_half_steps_are_rejected() {
        // Light 2 moved 1 right: M would need a 1/2, which whole-number division hides as 0.
        let sheared = [(1, (11, 20)), (2, (11, 22)), (3, (12, 20))];
        place(&parse(EXAMPLE), &sheared, 7);
    }

    #[test]
    #[should_panic(expected = "no light 99")]
    fn part2_missing_light_is_rejected() {
        place(&parse(EXAMPLE), &EXAMPLE_ANCHORS, 99);
    }

    #[test]
    #[should_panic(expected = "the wires do not form a grid")]
    fn part2_extra_diagonal_wire_is_rejected() {
        let with_diagonal = format!("{}7-13\n", grid(5));
        place(
            &parse(&with_diagonal),
            &[(1, (0, 0)), (5, (0, 4)), (21, (4, 0))],
            13,
        );
    }

    /// The manual for an n x n grid with IDs 1..=n*n row by row, each light listing the lights
    /// to its right and below.
    fn grid(n: u64) -> String {
        let mut manual = String::new();
        for r in 0..n {
            for c in 0..n {
                let mut others = vec![];
                if c + 1 < n {
                    others.push((r * n + c + 2).to_string());
                }
                if r + 1 < n {
                    others.push(((r + 1) * n + c + 1).to_string());
                }
                if !others.is_empty() {
                    manual += &format!("{}-{}\n", r * n + c + 1, others.join(","));
                }
            }
        }
        manual
    }

    #[test]
    fn example_middle_is_6() {
        assert_eq!(solve(EXAMPLE).0, 6);
    }

    #[test]
    fn bigger_odd_grids() {
        assert_eq!(solve(&grid(3)).0, 5);
        assert_eq!(solve(&grid(5)).0, 13);
        assert_eq!(solve(&grid(9)).0, 41);
    }

    #[test]
    fn a_wire_listed_from_both_ends_counts_once() {
        let both = format!("{EXAMPLE}8-7\n9-6\n8-6\n");
        assert_eq!(solve(&both).0, 6);
    }

    #[test]
    #[should_panic(expected = "no single middle light")]
    fn even_grid_has_no_single_middle() {
        solve(&grid(4));
    }

    #[test]
    #[should_panic(expected = "expected 4 corners (lights with 2 wires), found 1")]
    fn a_line_of_lights_is_not_a_grid() {
        // Only light 2 has 2 wires; the ends have 1.
        solve("1-2\n2-3\n");
    }

    #[test]
    #[should_panic(expected = "expected 4 corners (lights with 2 wires), found 8")]
    fn two_separate_squares_are_not_one_grid() {
        solve("1-2,3\n4-2,3\n5-6,7\n8-6,7\n");
    }

    #[test]
    #[should_panic(expected = "bad line \"7:8\"")]
    fn line_without_a_dash_is_rejected() {
        solve("7:8\n");
    }

    #[test]
    #[should_panic(expected = "bad light ID \"x\" in line \"7-x\"")]
    fn non_numeric_id_is_rejected() {
        solve("7-x\n");
    }
}
