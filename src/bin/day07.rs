use nalgebra::DMatrix;
use std::collections::HashMap;

/// A spot on the map as (x, y).
type Point = (i64, i64);

/// The place part 1 asks for.
const TARGET: &str = "SHOVEL";

/// The place part 2 asks for: the giant X.
const BURIED: &str = "X";

/// How one line places a name.
enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

/// Part 1 finds `TARGET` line by line; part 2 finds `BURIED`, which needs all lines at once.
fn solve(input: &str) -> (String, String) {
    let lines = parse(input);
    let (x, y) = locate(&lines, BURIED);
    (shovel(&lines), format!("{x},{y}"))
}

/// Where `TARGET` is, placed line by line.
fn shovel(lines: &[(&str, Rule)]) -> String {
    let spots = resolve(lines);
    let (x, y) = spots
        .get(TARGET)
        .unwrap_or_else(|| panic!("{TARGET} cannot be placed"));
    format!("{x},{y}")
}

/// How close a float must be to count as equal. Spots are whole numbers near 10^4, and the
/// real input's float error is under 10^-6, so this still catches a half spot (0.5 off).
const TOLERANCE: f64 = 1e-4;

/// Where `name` is, solving every line together as equations A * spots = b.
///
/// Each line is one row: `N at p` is N = p, `N d from F` is N - F = d, and `N between P and
/// Q` is 2N - P - Q = 0. x and y share A, so b has two columns. There may be more names than
/// lines, so many names stay free; `name` is fixed exactly when it lies in A's row space.
fn locate(lines: &[(&str, Rule)], name: &str) -> Point {
    let (ids, a, b) = equations(lines);
    let col = *ids
        .get(name)
        .unwrap_or_else(|| panic!("no place named {name}"));
    // The pseudo-inverse A+ gives the shortest solution. It is taken through the tall A^T, since
    // nalgebra's SVD of the wide A left a residual of 268 on the real input.
    let pinv = a
        .transpose()
        .pseudo_inverse(TOLERANCE)
        .expect("tolerance is not negative")
        .transpose();
    let solution = &pinv * &b;
    assert!(
        (&a * &solution - &b).amax() < TOLERANCE,
        "the lines contradict each other"
    );
    // A+ A projects onto the row space; name is fixed iff its own entry there is 1, not less.
    let share = (pinv.row(col) * a.column(col))[(0, 0)];
    assert!(
        (share - 1.0).abs() < TOLERANCE,
        "{name} is not fixed by the lines"
    );
    let whole = |v: f64| {
        assert!(
            (v - v.round()).abs() < TOLERANCE,
            "{name} is not on a whole spot"
        );
        v.round() as i64
    };
    (whole(solution[(col, 0)]), whole(solution[(col, 1)]))
}

/// Each name's column, then A and b with one row per line.
fn equations<'a>(
    lines: &[(&'a str, Rule<'a>)],
) -> (HashMap<&'a str, usize>, DMatrix<f64>, DMatrix<f64>) {
    let rows: Vec<_> = lines.iter().map(|(n, rule)| equation(n, rule)).collect();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for &(m, _) in rows.iter().flat_map(|(terms, _)| terms) {
        let next = ids.len();
        ids.entry(m).or_insert(next);
    }
    let mut a = DMatrix::<f64>::zeros(rows.len(), ids.len());
    let mut b = DMatrix::<f64>::zeros(rows.len(), 2);
    for (row, (terms, (bx, by))) in rows.iter().enumerate() {
        for &(m, c) in terms {
            a[(row, ids[m])] += c;
        }
        b[(row, 0)] = *bx as f64;
        b[(row, 1)] = *by as f64;
    }
    (ids, a, b)
}

/// One line as `sum(coef * name) = rhs`, the same equation for x and for y.
fn equation<'a>(name: &'a str, rule: &Rule<'a>) -> (Vec<(&'a str, f64)>, Point) {
    match *rule {
        Rule::At(p) => (vec![(name, 1.0)], p),
        Rule::From(d, f) => (vec![(name, 1.0), (f, -1.0)], d),
        Rule::Between(p, q) => (vec![(name, 2.0), (p, -1.0), (q, -1.0)], (0, 0)),
    }
}

/// Every name that the lines can place. Sweeps the lines in rounds, placing each name whose
/// inputs are known, until a round places nothing new. A name given by more than one line
/// must get the same spot from each.
fn resolve<'a>(lines: &[(&'a str, Rule<'a>)]) -> HashMap<&'a str, Point> {
    let mut spots: HashMap<&str, Point> = HashMap::new();
    loop {
        let mut placed = false;
        for &(name, ref rule) in lines {
            let Some(spot) = place(name, rule, &spots) else {
                continue;
            };
            match spots.get(name) {
                Some(&known) => assert!(known == spot, "lines disagree about {name}"),
                None => {
                    spots.insert(name, spot);
                    placed = true;
                }
            }
        }
        if !placed {
            return spots;
        }
    }
}

/// The spot `rule` gives `name`, or `None` while a name it needs is still unknown.
fn place(name: &str, rule: &Rule, spots: &HashMap<&str, Point>) -> Option<Point> {
    let add = |a: i64, b: i64| a.checked_add(b).expect("spot overflows i64");
    Some(match *rule {
        Rule::At(p) => p,
        Rule::From((dx, dy), from) => {
            let (x, y) = *spots.get(from)?;
            (add(x, dx), add(y, dy))
        }
        Rule::Between(a, b) => {
            let ((ax, ay), (bx, by)) = (*spots.get(a)?, *spots.get(b)?);
            let (sx, sy) = (add(ax, bx), add(ay, by));
            assert!(sx % 2 == 0 && sy % 2 == 0, "{name} is not on a whole spot");
            (sx / 2, sy / 2)
        }
    })
}

/// Lines like `X is at 1,2`, `Y is -2,+8 from X` or `Z is between X and Y`.
fn parse(input: &str) -> Vec<(&str, Rule<'_>)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let bad = || -> ! { panic!("bad line {line:?}") };
            let (name, rest) = line.split_once(" is ").unwrap_or_else(|| bad());
            let rule = if let Some(at) = rest.strip_prefix("at ") {
                Rule::At(point(at, line))
            } else if let Some((step, from)) = rest.split_once(" from ") {
                Rule::From(point(step, line), from)
            } else if let Some((a, b)) = rest
                .strip_prefix("between ")
                .and_then(|r| r.split_once(" and "))
            {
                Rule::Between(a, b)
            } else {
                bad()
            };
            (name, rule)
        })
        .collect()
}

/// Two numbers like `123,456` or `-2,+8`.
fn point(s: &str, line: &str) -> Point {
    let bad = || -> ! { panic!("bad numbers {s:?} in line {line:?}") };
    let (x, y) = s.split_once(',').unwrap_or_else(|| bad());
    let num = |n: &str| n.parse().unwrap_or_else(|_| bad());
    (num(x), num(y))
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{locate, parse, resolve, shovel};

    fn solve(input: &str) -> (String, ()) {
        (shovel(&parse(input)), ())
    }

    fn solved(input: &str, name: &str) -> (i64, i64) {
        locate(&parse(input), name)
    }

    #[test]
    fn part2_equations_fix_a_name_no_single_line_can() {
        // M = (X + Y) / 2 and Y = X + (2, 0): neither line alone gives X or Y.
        let lines = "M is at 2,2\nM is between X and Y\nY is +2,+0 from X\n";
        assert!(!resolve(&parse(lines)).contains_key("X"));
        assert_eq!(solved(lines, "X"), (1, 2));
        assert_eq!(solved(lines, "Y"), (3, 2));
    }

    #[test]
    fn part2_agrees_with_part1_on_the_example() {
        assert_eq!(solved(EXAMPLE, "SHOVEL"), (10185, 13797));
        assert_eq!(solved(EXAMPLE, "D"), (10501, 13717));
    }

    #[test]
    fn part2_solves_each_kind_of_line() {
        let lines = "X is at 123,456\nY is -2,+8 from X\nZ is between X and Y\n";
        assert_eq!(solved(lines, "Z"), (122, 460));
    }

    #[test]
    fn part2_a_name_used_twice_in_one_line_adds_up() {
        // 2M - A - A = 0, so M = A.
        assert_eq!(solved("A is at 4,6\nM is between A and A\n", "M"), (4, 6));
    }

    #[test]
    #[should_panic(expected = "X is not fixed by the lines")]
    fn part2_name_left_free_is_rejected() {
        solved("A is at 0,0\nX is between A and B\n", "X");
    }

    #[test]
    #[should_panic(expected = "the lines contradict each other")]
    fn part2_contradiction_is_rejected() {
        solved("X is at 1,1\nX is at 2,2\n", "X");
    }

    #[test]
    #[should_panic(expected = "no place named X")]
    fn part2_missing_name_is_rejected() {
        solved("A is at 1,1\n", "X");
    }

    #[test]
    #[should_panic(expected = "X is not on a whole spot")]
    fn part2_half_spot_is_rejected() {
        solved("A is at 0,0\nB is at 3,2\nX is between A and B\n", "X");
    }

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    fn spot(input: &str, name: &str) -> (i64, i64) {
        resolve(&parse(input))[name]
    }

    #[test]
    fn example_shovel() {
        assert_eq!(solve(EXAMPLE).0, "10185,13797");
    }

    #[test]
    fn example_steps() {
        assert_eq!(spot(EXAMPLE, "B"), (10623, 13546));
        assert_eq!(spot(EXAMPLE, "D"), (10501, 13717));
        assert_eq!(spot(EXAMPLE, "C"), (10410, 13777));
    }

    #[test]
    fn each_kind_of_line_from_the_puzzle_text() {
        let lines = "X is at 123,456\nY is -2,+8 from X\nZ is between X and Y\n";
        assert_eq!(spot(lines, "X"), (123, 456));
        assert_eq!(spot(lines, "Y"), (121, 464));
        assert_eq!(spot(lines, "Z"), (122, 460));
    }

    #[test]
    fn unrelated_unplaceable_lines_are_left_out() {
        // G depends on H, which no line places.
        assert!(!resolve(&parse(EXAMPLE)).contains_key("G"));
    }

    #[test]
    fn repeat_lines_that_agree_are_fine() {
        let lines = "A is at 0,0\nB is at 4,2\nM is between A and B\nM is +2,+1 from A\n";
        assert_eq!(spot(lines, "M"), (2, 1));
    }

    #[test]
    #[should_panic(expected = "lines disagree about M")]
    fn repeat_lines_that_disagree_are_rejected() {
        spot("A is at 0,0\nM is at 1,1\nM is +2,+1 from A\n", "M");
    }

    #[test]
    #[should_panic(expected = "M is not on a whole spot")]
    fn halfway_between_odd_gap_is_rejected() {
        spot("A is at 0,0\nB is at 3,2\nM is between A and B\n", "M");
    }

    #[test]
    #[should_panic(expected = "M is not on a whole spot")]
    fn halfway_with_only_an_odd_y_gap_is_rejected() {
        spot("A is at 0,0\nB is at 2,3\nM is between A and B\n", "M");
    }

    #[test]
    fn blank_lines_and_crlf_are_ignored() {
        assert_eq!(
            spot("A is at 1,2\r\n\r\nB is +1,+1 from A\r\n", "B"),
            (2, 3)
        );
    }

    #[test]
    #[should_panic(expected = "SHOVEL cannot be placed")]
    fn a_loop_with_no_fixed_spot_is_rejected() {
        solve("A is +1,+0 from B\nB is +1,+0 from A\nSHOVEL is between A and B\n");
    }

    #[test]
    #[should_panic(expected = "bad line \"A is near B\"")]
    fn unknown_line_is_rejected() {
        parse("A is near B\n");
    }

    #[test]
    #[should_panic(expected = "bad numbers \"1;2\" in line \"A is at 1;2\"")]
    fn bad_numbers_are_rejected() {
        parse("A is at 1;2\n");
    }
}
