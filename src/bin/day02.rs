use std::io::{self, Read};

/// The waypoint colors in loop order. The robot starts on the first one.
const COLORS: &str = "roygbv";

/// Total distance the robot travels following `input`, starting at red.
fn solve(input: &str) -> u64 {
    let program: Vec<usize> = input
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .map(|ch| {
            COLORS
                .find(ch)
                .unwrap_or_else(|| panic!("bad color: {ch:?}"))
        })
        .collect();
    as_written(&program)
}

/// Distance for the program in its given order. Each color is an index into `COLORS`.
fn as_written(program: &[usize]) -> u64 {
    let n = COLORS.len();
    let mut now = 0;
    let mut total: u64 = 0;
    for &next in program {
        // Gap 0 means a full loop, so map gaps 0..n-1 to steps 1..n; ordered to never go below 0.
        let step = (next + n - now - 1) % n + 1;
        total = total
            .checked_add(step as u64)
            .expect("answer overflows u64");
        now = next;
    }
    total
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    println!("part 1: {}", solve(&input));
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        assert_eq!(solve("obbvb"), 16);
        assert_eq!(solve("roygbv"), 11);
        assert_eq!(solve("vbgyor"), 30);
        assert_eq!(solve("vvvvvv"), 35);
    }

    #[test]
    fn empty_program_travels_nowhere() {
        assert_eq!(solve(""), 0);
    }

    #[test]
    fn whitespace_and_newlines_are_ignored() {
        assert_eq!(solve("ob\nb vb\r\n"), 16);
    }

    #[test]
    #[should_panic(expected = "bad color: 'x'")]
    fn unknown_color_is_rejected() {
        solve("orx");
    }
}
