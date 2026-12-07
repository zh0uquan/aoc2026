use std::collections::HashSet;

/// How many presses part 1 allows.
const PRESSES: usize = 3;

/// One microwave button. Digit strings stay as written, since append and replace work on digits.
enum Button<'a> {
    Append(&'a str),
    Mul(u64),
    Div(u64),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}

/// Part 1 sums every number reachable from 0 in at most `PRESSES` presses. Part 2 is not out yet.
fn solve(input: &str) -> (u64, u64) {
    let total = reachable(&parse(input), PRESSES)
        .into_iter()
        .try_fold(0, u64::checked_add)
        .expect("answer overflows u64");
    (total, 0)
}

/// The buttons, separated by whitespace.
fn parse(input: &str) -> Vec<Button<'_>> {
    let buttons: Vec<Button> = input.split_ascii_whitespace().map(parse_button).collect();
    assert!(!buttons.is_empty(), "no buttons in the input");
    buttons
}

/// One button such as `[7]`, `[*9]`, `[/3]`, `[0->1]`, `[oct]` or `[bksp]`.
fn parse_button(tok: &str) -> Button<'_> {
    let inner = tok
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| bad(tok));
    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Bksp
    } else if let Some(a) = inner.strip_prefix('*') {
        Button::Mul(number(a, tok))
    } else if let Some(a) = inner.strip_prefix('/') {
        let d = number(a, tok);
        assert!(d != 0, "division by zero in {tok:?}");
        Button::Div(d)
    } else if let Some((a, b)) = inner.split_once("->") {
        Button::Replace(digits(a, tok), digits(b, tok))
    } else {
        Button::Append(digits(inner, tok))
    }
}

/// `s` if it is a non-empty run of decimal digits.
fn digits<'a>(s: &'a str, tok: &str) -> &'a str {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        bad(tok);
    }
    s
}

fn number(s: &str, tok: &str) -> u64 {
    digits(s, tok).parse().unwrap_or_else(|_| bad(tok))
}

fn bad(tok: &str) -> ! {
    panic!("bad button {tok:?}")
}

/// The display after pressing `button` while it shows `value`.
fn press(button: &Button, value: u64) -> u64 {
    match *button {
        // "0" + "7" reads back as 7, which is the puzzle's "replace a 0 display" rule.
        Button::Append(a) => read(&format!("{value}{a}")),
        Button::Mul(a) => value.checked_mul(a).expect("display overflows u64"),
        Button::Div(a) => value / a,
        Button::Replace(a, b) => read(&value.to_string().replace(a, b)),
        Button::Oct => read(&format!("{value:o}")),
        Button::Bksp => value / 10,
    }
}

/// A display of decimal digits as a number; leading zeros drop away.
fn read(digits: &str) -> u64 {
    digits.parse().expect("display overflows u64")
}

/// Every number reachable from 0 in at most `presses` presses, 0 included.
fn reachable(buttons: &[Button], presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        // A number seen before was expanded with more presses left, so skipping it loses nothing.
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| press(b, v)))
            .filter(|&v| seen.insert(v))
            .collect();
    }
    seen
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{parse, parse_button, press, reachable, solve};
    use std::collections::HashSet;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    fn after(value: u64, buttons: &str) -> u64 {
        buttons
            .split_whitespace()
            .fold(value, |v, tok| press(&parse_button(tok), v))
    }

    #[test]
    fn example_sums_to_4268() {
        assert_eq!(solve(EXAMPLE).0, 4268);
    }

    #[test]
    fn example_reaches_exactly_the_22_listed_numbers() {
        let listed = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ];
        assert_eq!(reachable(&parse(EXAMPLE), 3), HashSet::from(listed));
    }

    #[test]
    fn buttons_behave_as_the_puzzle_says() {
        assert_eq!(after(0, "[3]"), 3);
        assert_eq!(after(0, "[3] [3]"), 33);
        assert_eq!(after(0, "[*11]"), 0);
        assert_eq!(after(123, "[*11]"), 1353);
        assert_eq!(after(118, "[/7]"), 16);
        assert_eq!(after(118, "[/7] [/7]"), 2);
        assert_eq!(after(101, "[1->8]"), 808);
        assert_eq!(after(0, "[0->8]"), 8);
        assert_eq!(after(123, "[oct]"), 173);
        assert_eq!(after(123, "[oct] [oct]"), 255);
        assert_eq!(after(26, "[bksp]"), 2);
        assert_eq!(after(26, "[bksp] [bksp] [bksp]"), 0);
    }

    #[test]
    fn multi_digit_buttons_work_on_digit_strings() {
        assert_eq!(after(0, "[12]"), 12);
        assert_eq!(after(5, "[07]"), 507);
        assert_eq!(after(1212, "[12->9]"), 99);
        assert_eq!(after(101, "[1->0]"), 0);
    }

    #[test]
    fn zero_presses_reach_only_zero() {
        assert_eq!(reachable(&parse("[5]"), 0), HashSet::from([0]));
    }

    #[test]
    #[should_panic(expected = "display overflows u64")]
    fn overflow_is_rejected() {
        after(u64::MAX, "[*2]");
    }

    #[test]
    #[should_panic(expected = "bad button \"[x]\"")]
    fn unknown_button_is_rejected() {
        parse("[3] [x]");
    }

    #[test]
    #[should_panic(expected = "bad button \"[]\"")]
    fn empty_button_is_rejected() {
        parse("[]");
    }

    #[test]
    #[should_panic(expected = "bad button \"[1->]\"")]
    fn replace_with_nothing_is_rejected() {
        parse("[1->]");
    }

    #[test]
    #[should_panic(expected = "bad button \"7\"")]
    fn button_without_brackets_is_rejected() {
        parse("7");
    }

    #[test]
    #[should_panic(expected = "division by zero in \"[/0]\"")]
    fn divide_by_zero_is_rejected() {
        parse("[/0]");
    }

    #[test]
    #[should_panic(expected = "no buttons in the input")]
    fn empty_input_is_rejected() {
        parse("  \n");
    }
}
