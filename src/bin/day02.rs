use std::io::{self, Read};

/// The waypoint colors in loop order. The robot starts on the first one.
const COLORS: &str = "roygbv";

/// Distance the robot travels from red: part 1 runs the program as written,
/// part 2 reorders it so every move goes as far as it can.
fn solve(input: &str) -> (u64, u64) {
    let program: Vec<usize> = input
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .map(|ch| {
            COLORS
                .find(ch)
                .unwrap_or_else(|| panic!("bad color: {ch:?}"))
        })
        .collect();
    (as_written(&program), reordered(&program))
}

/// Distance when each move picks the remaining color that goes farthest.
///
/// The robot uses up its current color (n each), then jumps back to the nearest color left,
/// so it only ever moves backward around the loop. A jump of k colors back moves n - k, so
/// the total is n per letter minus the steps back from red to the farthest color it reaches.
fn reordered(program: &[usize]) -> u64 {
    let n = COLORS.len();
    let back = program.iter().map(|&c| (n - c) % n).max().unwrap_or(0);
    (program.len() as u64)
        .checked_mul(n as u64)
        .expect("answer overflows u64")
        - back as u64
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
    let (written, reordered) = solve(&input);
    println!("part 1: {written}\npart 2: {reordered}");
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn part1_examples() {
        assert_eq!(solve("obbvb").0, 16);
        assert_eq!(solve("roygbv").0, 11);
        assert_eq!(solve("vbgyor").0, 30);
        assert_eq!(solve("vvvvvv").0, 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(solve("rybryb").1, 32);
        assert_eq!(solve("vrvbvg").1, 33);
        assert_eq!(solve("groovyyoyo").1, 55);
        assert_eq!(solve("roygbvroygbvroygbv").1, 103);
    }

    #[test]
    fn part2_only_red_never_jumps() {
        assert_eq!(solve("rrr").1, 18);
    }

    #[test]
    fn part2_only_orange_jumps_the_whole_way_back() {
        assert_eq!(solve("o").1, 1);
    }

    #[test]
    fn empty_program_travels_nowhere() {
        assert_eq!(solve(""), (0, 0));
    }

    #[test]
    fn whitespace_and_newlines_are_ignored() {
        assert_eq!(solve("ob\nb vb\r\n"), (16, 25));
    }

    #[test]
    #[should_panic(expected = "bad color: 'x'")]
    fn unknown_color_is_rejected() {
        solve("orx");
    }
}
