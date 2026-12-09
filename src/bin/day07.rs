use std::collections::HashMap;

/// A spot on the map as (x, y).
type Point = (i64, i64);

/// The place part 1 asks for.
const TARGET: &str = "SHOVEL";

/// How one line places a name.
enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

/// Part 1 finds where `TARGET` is. Part 2 is not out yet.
fn solve(input: &str) -> (String, u64) {
    let spots = resolve(&parse(input));
    let (x, y) = spots
        .get(TARGET)
        .unwrap_or_else(|| panic!("{TARGET} cannot be placed"));
    (format!("{x},{y}"), 0)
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
    use super::{parse, resolve, solve};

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
