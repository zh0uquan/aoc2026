use std::collections::HashMap;
use std::io::{self, Read};

/// Multiplies together the three IDs that appear most often.
fn solve(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id = line.parse().unwrap_or_else(|_| panic!("bad ID: {line:?}"));
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    assert!(ranked.len() >= 3, "need at least three distinct IDs");
    // A tie between 3rd and 4th place would make the answer ambiguous.
    assert!(ranked.len() == 3 || ranked[2].1 > ranked[3].1, "tie for third place");

    ranked[..3].iter().map(|&(id, _)| id).product()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    println!("{}", solve(&input));
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(solve(input), 186276);
    }
}
