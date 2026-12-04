/// Part 1 sums the shortest printer pattern for every barcode.
/// Part 2 joins all lines into one barcode and finds its shortest pattern.
fn solve(input: &str) -> (u64, u64) {
    let codes = parse(input);
    let total = codes
        .iter()
        .map(|code| shortest_pattern(code) as u64)
        .try_fold(0, u64::checked_add)
        .expect("answer overflows u64");
    (total, shortest_pattern(&codes.concat()) as u64)
}

/// One barcode per line, checked to be non-empty and made of `roygbv` or `?`.
fn parse(input: &str) -> Vec<&[u8]> {
    let codes: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    assert!(!codes.is_empty(), "no barcodes in the input");
    for (n, code) in codes.iter().enumerate() {
        assert!(!code.is_empty(), "barcode {n} is empty");
        if let Some(&c) = code.iter().find(|c| !b"roygbv?".contains(c)) {
            panic!("bad color {:?} in barcode {n}", c as char);
        }
    }
    codes
}

/// The smallest `p` whose pattern prints every known color. Spot `i` comes from slot `i % p`.
fn shortest_pattern(code: &[u8]) -> usize {
    // p = code.len() gives every spot its own slot, so the search always ends there.
    (1..=code.len())
        .find(|&p| fits(code, p))
        .expect("the full length always fits")
}

/// Whether every slot `i % p` needs at most one known color.
fn fits(code: &[u8], p: usize) -> bool {
    let mut slots = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate().filter(|&(_, &c)| c != b'?') {
        let slot = &mut slots[i % p];
        if *slot != b'?' && *slot != c {
            return false;
        }
        *slot = c;
    }
    true
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn part1(input: &str) -> u64 {
        solve(input).0
    }

    #[test]
    fn each_example_barcode() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }

    #[test]
    fn example_list_totals_16() {
        assert_eq!(
            part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"),
            16
        );
    }

    #[test]
    fn gaps_between_colors_matter() {
        assert_eq!(part1("r??g"), 2);
        assert_eq!(part1("r?r"), 1);
        assert_eq!(part1("rr"), 1);
    }

    #[test]
    fn answer_can_be_the_whole_length() {
        assert_eq!(part1("roy"), 3);
    }

    #[test]
    fn part2_joins_every_line_into_one_barcode() {
        let doc = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(solve(doc).1, 16);
    }

    #[test]
    fn part2_line_breaks_do_not_reset_the_pattern() {
        // As one barcode "rgr" needs 2; read line by line, "r" and "gr" would need 1 + 2.
        assert_eq!(solve("r\ngr\n"), (3, 2));
    }

    #[test]
    fn crlf_lines_are_read() {
        assert_eq!(part1("rgrg\r\n?rv\r\n"), 4);
    }

    #[test]
    #[should_panic(expected = "bad color 'x' in barcode 1")]
    fn unknown_color_is_rejected() {
        solve("rg\nrxg\n");
    }

    #[test]
    #[should_panic(expected = "no barcodes in the input")]
    fn empty_input_is_rejected() {
        solve("");
    }

    #[test]
    #[should_panic(expected = "barcode 1 is empty")]
    fn empty_barcode_is_rejected() {
        solve("rg\n\nrg\n");
    }
}
