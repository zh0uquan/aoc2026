use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::i64;
use nom::combinator::{all_consuming, map, opt};
use nom::sequence::{preceded, terminated};
use nom::{IResult, Parser};

/// The item whose location part 1 asks for.
const ITEM: i64 = 2026;

/// Part 1 runs the program once on `ITEM`. Part 2 counts the location IDs that the program
/// turns into `ITEM`.
fn solve(input: &str) -> (i64, u64) {
    let program: Vec<Line> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse)
        .collect();
    (run(&program, ITEM), count_ids(&program, ITEM))
}

/// A range of values `lo..=hi`, each reached by `count` starting IDs.
type Range = (i128, i128, i128);

/// How many starting IDs the program turns into `target`.
///
/// Instead of following IDs one by one, it keeps ranges of values, each with how many IDs
/// land on every value in it. Each line moves whole ranges, and where moved ranges land on
/// top of each other, their counts add. At the end, the count at `target` is the answer.
fn count_ids(program: &[Line], target: i64) -> u64 {
    // Each line moves |acc| by at most |X|, so an ID farther out than this misses the target.
    let reach = program
        .iter()
        .map(|&(Op::Add(x) | Op::SubFrom(x), _)| i128::from(x).abs())
        .sum::<i128>()
        + i128::from(target).abs()
        + 1;
    let mut ranges: Vec<Range> = vec![(-reach, reach, 1)];
    for &(op, cond) in program {
        let mut moved = Vec::new();
        for (lo, hi, count) in ranges {
            let [runs, stays] = split(lo, hi, cond);
            if let Some((a, b)) = runs {
                let (a, b) = (apply(op, a), apply(op, b));
                moved.push((a.min(b), a.max(b), count));
            }
            if let Some((a, b)) = stays {
                moved.push((a, b, count));
            }
        }
        ranges = merge(moved);
    }
    let t = i128::from(target);
    let hits: i128 = ranges
        .iter()
        .filter(|&&(lo, hi, _)| lo <= t && t <= hi)
        .map(|r| r.2)
        .sum();
    u64::try_from(hits).expect("count fits u64")
}

/// The values of `lo..=hi` the line runs on, then the ones it skips. Either may be empty.
fn split(lo: i128, hi: i128, cond: Cond) -> [Option<(i128, i128)>; 2] {
    let (runs, stays) = match cond {
        Cond::Always => ((lo, hi), (1, 0)),
        Cond::Below(y) => ((lo, hi.min(i128::from(y) - 1)), (lo.max(y.into()), hi)),
        Cond::Above(y) => ((lo.max(i128::from(y) + 1), hi), (lo, hi.min(y.into()))),
    };
    [runs, stays].map(|(a, b)| (a <= b).then_some((a, b)))
}

/// What the line's op does to `v`. Values stay within `reach` plus the sum of all |X|, so
/// `i128` cannot overflow.
fn apply(op: Op, v: i128) -> i128 {
    match op {
        Op::Add(x) => v + i128::from(x),
        Op::SubFrom(x) => i128::from(x) - v,
    }
}

/// Sorted, non-overlapping ranges, with counts added where the input ranges overlap. Gaps
/// are dropped, and touching ranges with equal counts are joined.
fn merge(ranges: Vec<Range>) -> Vec<Range> {
    let mut events: Vec<(i128, i128)> = ranges
        .iter()
        .flat_map(|&(lo, hi, count)| [(lo, count), (hi + 1, -count)])
        .collect();
    events.sort_unstable();
    let mut out: Vec<Range> = Vec::new();
    let mut count = 0;
    for (i, &(at, delta)) in events.iter().enumerate() {
        count += delta;
        let Some(&(next, _)) = events.get(i + 1) else {
            break;
        };
        if next > at && count > 0 {
            match out.last_mut() {
                Some(last) if last.1 + 1 == at && last.2 == count => last.1 = next - 1,
                _ => out.push((at, next - 1, count)),
            }
        }
    }
    out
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
    all_consuming((parse_op, parse_cond))
        .parse(line.trim())
        .map(|(_, parsed)| parsed)
        .unwrap_or_else(|_: nom::Err<nom::error::Error<&str>>| panic!("bad line {line:?}"))
}

/// `acc = acc + X` or `acc = X - acc`.
fn parse_op(s: &str) -> IResult<&str, Op> {
    preceded(
        tag("acc = "),
        alt((
            map(preceded(tag("acc + "), i64), Op::Add),
            map(terminated(i64, tag(" - acc")), Op::SubFrom),
        )),
    )
    .parse(s)
}

/// Nothing, or ` if acc < Y` or ` if acc > Y`.
fn parse_cond(s: &str) -> IResult<&str, Cond> {
    let below = map(preceded(tag("< "), i64), Cond::Below);
    let above = map(preceded(tag("> "), i64), Cond::Above);
    map(opt(preceded(tag(" if acc "), alt((below, above)))), |c| {
        c.unwrap_or(Cond::Always)
    })
    .parse(s)
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{Cond, Op, count_ids, merge, parse, run, solve};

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
    fn example_has_40_ids_for_2026() {
        assert_eq!(solve(EXAMPLE).1, 40);
    }

    /// The 3-line walk-through: folds and a shift stack the counts.
    const STACK: &str = "\
acc = 10 - acc if acc > 5
acc = acc + 3 if acc < 2
acc = 8 - acc if acc > 4";

    #[test]
    fn counts_match_the_walk_through() {
        let p = program(STACK);
        assert_eq!(count_ids(&p, 3), 5);
        assert_eq!(count_ids(&p, 2), 4);
        assert_eq!(count_ids(&p, 5), 0);
    }

    #[test]
    fn counts_match_trying_every_id() {
        // Each line moves |acc| by at most |X|. The example's |X| add up to under 23,000, so an
        // ID farther than 30,000 from 0 ends farther than 3,545 from 0 and can't hit a target.
        for text in [STACK, EXAMPLE] {
            let p = program(text);
            for target in [-7, 0, 2, 3, 4, 5, 8, 412, 2026, 3545] {
                let tried = (-30000..30000).filter(|&id| run(&p, id) == target).count();
                assert_eq!(count_ids(&p, target), tried as u64, "target {target}");
            }
        }
    }

    #[test]
    fn merge_adds_overlaps_drops_gaps_and_joins_equal_neighbors() {
        // The last two start at the same value, which must not leave an empty range.
        let ranges = vec![
            (5, 9, 1),
            (0, 3, 2),
            (2, 6, 1),
            (10, 12, 1),
            (20, 20, 4),
            (20, 22, 1),
        ];
        let want = vec![
            (0, 1, 2),
            (2, 3, 3),
            (4, 4, 1),
            (5, 6, 2),
            (7, 12, 1),
            (20, 20, 5),
            (21, 22, 1),
        ];
        assert_eq!(merge(ranges), want);
    }

    #[test]
    fn a_plain_shift_or_flip_has_one_id() {
        assert_eq!(count_ids(&program("acc = acc + 7"), 2026), 1);
        assert_eq!(count_ids(&program("acc = 7 - acc"), 2026), 1);
        assert_eq!(count_ids(&[], 2026), 1);
    }

    #[test]
    fn ids_far_out_still_count() {
        // 5 stays put, and 10^15 + 5 moves down onto it. 10^15 + 5 itself is reached only
        // from 2 * 10^15 + 5, since it moves away.
        let p = program("acc = acc + -1000000000000000 if acc > 1000000000000000");
        assert_eq!(count_ids(&p, 5), 2);
        assert_eq!(count_ids(&p, 1000000000000005), 1);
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
    fn spaces_and_windows_line_ends_around_a_line_are_ignored() {
        assert_eq!(
            parse("  acc = acc + 2 if acc > 1\r"),
            (Op::Add(2), Cond::Above(1))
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
