use std::collections::{HashMap, HashSet, VecDeque};

/// Each light and the lights it is wired to, both ways.
type Wires = HashMap<u64, HashSet<u64>>;

/// Part 1 finds the light in the middle of the grid. Part 2 is not out yet.
fn solve(input: &str) -> (u64, u64) {
    (middle(&parse(input)), 0)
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

    // Search by levels from all 4 corners at once, so depth is the distance to the nearest one.
    let mut depth: HashMap<u64, usize> = corners.iter().map(|&c| (c, 0)).collect();
    let mut queue = VecDeque::from(corners);
    while let Some(light) = queue.pop_front() {
        let d = depth[&light] + 1;
        for &next in &wires[&light] {
            depth.entry(next).or_insert_with(|| {
                queue.push_back(next);
                d
            });
        }
    }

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
    use super::solve;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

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
