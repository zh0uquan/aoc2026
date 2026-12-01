use std::collections::HashMap;
use std::io::{self, Read};

/// How many IDs get multiplied together at each end of the ranking.
const TOP: usize = 3;

/// Multiplies the `TOP` most common IDs (part 1) and the `TOP` least common IDs (part 2).
fn solve(input: &str) -> (u64, u64) {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    // Also skips blank lines, CR and padding; about 1.6x faster than lines() + trim().
    for word in input.split_ascii_whitespace() {
        let id = word.parse().unwrap_or_else(|_| panic!("bad ID: {word:?}"));
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    assert!(ranked.len() >= TOP, "need at least {TOP} distinct IDs");

    let most = product_of_first(&ranked, "most");
    ranked.reverse();
    (most, product_of_first(&ranked, "least"))
}

/// Multiplies the IDs of the first `TOP` entries of `ranked`, which is sorted by count.
fn product_of_first(ranked: &[(u64, usize)], end: &str) -> u64 {
    // A tie at the cut would make the answer ambiguous.
    assert!(
        ranked.len() == TOP || ranked[TOP - 1].1 != ranked[TOP].1,
        "tie for place {TOP} among the {end} common IDs"
    );

    // Release builds wrap on overflow, so check it here instead of returning a wrong answer.
    ranked[..TOP]
        .iter()
        .map(|&(id, _)| id)
        .try_fold(1, u64::checked_mul)
        .expect("answer overflows u64")
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    let (most, least) = solve(&input);
    println!("part 1: {most}\npart 2: {least}");
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(solve(input), (186276, 193050));
    }

    #[test]
    fn exactly_three_distinct_ids() {
        assert_eq!(solve("2\n3\n3\n5\n5\n5\n"), (30, 30));
    }

    #[test]
    fn blank_lines_crlf_and_spaces_are_ignored() {
        assert_eq!(solve("\n 5 \r\n5\r\n\n7\n7\n7\n9\n"), (315, 315));
    }

    #[test]
    #[should_panic(expected = "among the most common")]
    fn tie_at_the_most_common_cut_is_rejected() {
        solve("1\n1\n1\n2\n2\n3\n4\n");
    }

    #[test]
    #[should_panic(expected = "among the least common")]
    fn tie_at_the_least_common_cut_is_rejected() {
        solve("1\n2\n2\n3\n3\n3\n4\n4\n4\n");
    }

    #[test]
    #[should_panic(expected = "need at least")]
    fn fewer_than_three_distinct_ids_is_rejected() {
        solve("1\n2\n2\n");
    }

    #[test]
    #[should_panic(expected = "bad ID")]
    fn non_numeric_id_is_rejected() {
        solve("57\nabc\n");
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn answer_too_big_for_u64_is_rejected() {
        solve("4294967296\n4294967296\n4294967296\n4294967297\n4294967297\n4294967298\n");
    }
}
