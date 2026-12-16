/// The item whose location part 1 asks for.
const ITEM: i64 = 2026;

/// Part 1 runs the program once on `ITEM`.
fn solve(input: &str) -> (i64, i64) {
    let program: Vec<Line> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse)
        .collect();
    (run(&program, ITEM), 0)
}

/// What a line does to `acc`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubFrom(i64),
}

/// When a line runs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cond {
    Always,
    Below(i64),
    Above(i64),
}

type Line = (Op, Cond);

/// Runs every line once, top to bottom, starting from `acc`.
fn run(program: &[Line], mut acc: i64) -> i64 {
    for &(op, cond) in program {
        let runs = match cond {
            Cond::Always => true,
            Cond::Below(y) => acc < y,
            Cond::Above(y) => acc > y,
        };
        if runs {
            acc = match op {
                Op::Add(x) => acc.checked_add(x),
                Op::SubFrom(x) => x.checked_sub(acc),
            }
            .expect("acc overflows i64");
        }
    }
    acc
}

/// `acc = acc + X` or `acc = X - acc`, then optionally ` if acc < Y` or ` if acc > Y`.
fn parse(line: &str) -> Line {
    let text = line.trim();
    let (op, cond) = match text.split_once(" if acc ") {
        Some((op, cond)) => (op, Some(cond)),
        None => (text, None),
    };
    parse_op(op)
        .zip(parse_cond(cond))
        .unwrap_or_else(|| panic!("bad line {line:?}"))
}

/// `acc = acc + X` or `acc = X - acc`.
fn parse_op(op: &str) -> Option<Op> {
    let rest = op.strip_prefix("acc = ")?;
    if let Some(x) = rest.strip_prefix("acc + ") {
        return x.parse().ok().map(Op::Add);
    }
    rest.strip_suffix(" - acc")?.parse().ok().map(Op::SubFrom)
}

/// No condition, or `< Y` or `> Y` (the part after ` if acc `).
fn parse_cond(cond: Option<&str>) -> Option<Cond> {
    let Some(cond) = cond else {
        return Some(Cond::Always);
    };
    if let Some(y) = cond.strip_prefix("< ") {
        return y.parse().ok().map(Cond::Below);
    }
    cond.strip_prefix("> ")?.parse().ok().map(Cond::Above)
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{Cond, Op, parse, run, solve};

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    fn program(text: &str) -> Vec<(Op, Cond)> {
        text.lines().map(parse).collect()
    }

    #[test]
    fn example_finds_3545() {
        assert_eq!(solve(EXAMPLE).0, 3545);
    }

    #[test]
    fn small_steps_from_the_puzzle_text() {
        assert_eq!(run(&program("acc = acc + -3\nacc = 93 - acc"), 11), 85);
    }

    #[test]
    fn a_condition_skips_the_line_once_it_fails() {
        let twice = program("acc = acc + 10 if acc < 100\nacc = acc + 10 if acc < 100");
        assert_eq!(run(&twice, 90), 100);
    }

    #[test]
    fn conditions_are_strict() {
        assert_eq!(run(&program("acc = acc + 1 if acc > 5"), 5), 5);
        assert_eq!(run(&program("acc = acc + 1 if acc > 5"), 6), 7);
        assert_eq!(run(&program("acc = acc + 1 if acc < 5"), 5), 5);
        assert_eq!(run(&program("acc = acc + 1 if acc < 5"), 4), 5);
    }

    #[test]
    fn parse_reads_every_form() {
        assert_eq!(parse("acc = acc + -7"), (Op::Add(-7), Cond::Always));
        assert_eq!(
            parse("acc = -9 - acc if acc < -2"),
            (Op::SubFrom(-9), Cond::Below(-2))
        );
        assert_eq!(
            parse("acc = 4 - acc if acc > 3"),
            (Op::SubFrom(4), Cond::Above(3))
        );
    }

    #[test]
    #[should_panic(expected = "acc overflows i64")]
    fn overflow_is_rejected() {
        run(&program("acc = acc + 9223372036854775807"), 1);
    }

    #[test]
    #[should_panic(expected = "acc overflows i64")]
    fn subtract_overflow_is_rejected() {
        run(&program("acc = -2 - acc"), i64::MAX);
    }

    #[test]
    #[should_panic(expected = "bad line \"acc = acc * 2\"")]
    fn unknown_op_is_rejected() {
        parse("acc = acc * 2");
    }

    #[test]
    #[should_panic(expected = "bad line \"acc = acc + 1 if acc = 2\"")]
    fn unknown_condition_is_rejected() {
        parse("acc = acc + 1 if acc = 2");
    }

    #[test]
    #[should_panic(expected = "bad line \"acc = acc + x\"")]
    fn bad_number_is_rejected() {
        parse("acc = acc + x");
    }

    #[test]
    #[should_panic(expected = "bad line \"acc = acc + 1 if acc <\"")]
    fn short_condition_is_rejected() {
        parse("acc = acc + 1 if acc <");
    }

    #[test]
    #[should_panic(expected = "bad line \"x = acc + 1\"")]
    fn missing_acc_is_rejected() {
        parse("x = acc + 1");
    }
}
