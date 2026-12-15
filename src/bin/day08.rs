/// The seed and which letters of the grown string form the password.
struct Puzzle<'a> {
    seed: &'a [u8],
    /// 0-based index of the first password letter.
    start: u64,
    len: u64,
}

/// What part 2 adds to the password start.
const SHIFT: u64 = 100_000_000_000_000;

/// Reads the password by tracing each letter back to the seed: at the given start (part 1),
/// and `SHIFT` letters later (part 2).
fn solve(input: &str) -> (String, String) {
    let p = parse(input);
    let start = p.start.checked_add(SHIFT).expect("index overflows u64");
    (password(&p), password(&Puzzle { start, ..p }))
}

/// The password letters, each traced back to the seed.
fn password(p: &Puzzle) -> String {
    (0..p.len)
        .map(|k| {
            let i = p.start.checked_add(k).expect("index overflows u64");
            letter_at(p.seed, i) as char
        })
        .collect()
}

/// The letter at 0-based `i` of the grown string, found without growing it.
///
/// Step N appends N letters at `seed + (N-1)N/2`. Letter k of that block (k = 0..N) copies
/// letter `2N - 2 - k`, which is earlier, so jump there and repeat until `i` is in the seed.
fn letter_at(seed: &[u8], mut i: u64) -> u8 {
    let base = seed.len() as u64;
    while i >= base {
        let d = i - base;
        // The largest t with t(t+1)/2 <= d is N - 1, the step that wrote letter i.
        let eight_d = d.checked_mul(8).expect("index overflows u64");
        let t = ((eight_d + 1).isqrt() - 1) / 2;
        let k = d - t * (t + 1) / 2;
        i = 2 * t - k;
    }
    seed[i as usize]
}

/// `Seed: abcde`, `Password start: 60` (counted from 1) and `Password length: 8`.
fn parse(input: &str) -> Puzzle<'_> {
    let field = |key: &str| {
        input
            .lines()
            .find_map(|l| l.trim().strip_prefix(key))
            .unwrap_or_else(|| panic!("missing {key:?}"))
    };
    let number = |key: &str| -> u64 {
        let v = field(key);
        v.parse()
            .unwrap_or_else(|_| panic!("bad number {v:?} in \"{key}{v}\""))
    };
    let seed = field("Seed: ").as_bytes();
    assert!(
        seed.iter().all(u8::is_ascii_lowercase),
        "seed must be lowercase letters"
    );
    // Step 2 copies letters 2 and 3, so a 1-letter seed (2 letters after step 1) is too short.
    assert!(seed.len() >= 2, "seed needs at least 2 letters");
    let start = number("Password start: ");
    assert!(start >= 1, "password start counts from 1");
    Puzzle {
        seed,
        start: start - 1,
        len: number("Password length: "),
    }
}

fn main() {
    aoc2026::run(solve);
}

#[cfg(test)]
mod tests {
    use super::{letter_at, parse, solve};

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    /// The slow way, as the puzzle says: grow the string step by step until it has `len` letters.
    fn grown(seed: &str, len: usize) -> Vec<u8> {
        let mut s = seed.as_bytes().to_vec();
        let mut n = 1;
        while s.len() < len {
            let block: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
            s.extend(block);
            n += 1;
        }
        s
    }

    #[test]
    fn example_password() {
        assert_eq!(solve(EXAMPLE).0, "dceacbed");
    }

    #[test]
    fn part2_example_password() {
        assert_eq!(solve(EXAMPLE).1, "edebcaac");
    }

    #[test]
    fn example_string_after_11_steps() {
        let want = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(grown("abcde", want.len()), want.as_bytes());
        for (i, &c) in want.as_bytes().iter().enumerate() {
            assert_eq!(letter_at(b"abcde", i as u64), c, "letter {i}");
        }
    }

    #[test]
    fn tracing_matches_growing_for_many_seeds() {
        for seed in ["ab", "xyz", "rbpvndfg", "qwertyuiopasdfghjkl"] {
            let s = grown(seed, 5000);
            for (i, &c) in s.iter().enumerate() {
                assert_eq!(letter_at(seed.as_bytes(), i as u64), c, "{seed} letter {i}");
            }
        }
    }

    #[test]
    #[should_panic(expected = "seed needs at least 2 letters")]
    fn one_letter_seed_is_rejected() {
        // Step 2 would copy letters 2 and 3 of a 2-letter string.
        parse("Seed: a\nPassword start: 1\nPassword length: 1\n");
    }

    #[test]
    #[should_panic(expected = "password start counts from 1")]
    fn start_zero_is_rejected() {
        parse("Seed: ab\nPassword start: 0\nPassword length: 1\n");
    }

    #[test]
    #[should_panic(expected = "missing \"Password length: \"")]
    fn missing_line_is_rejected() {
        parse("Seed: ab\nPassword start: 1\n");
    }

    #[test]
    #[should_panic(expected = "bad number \"x\" in \"Password start: x\"")]
    fn bad_number_is_rejected() {
        parse("Seed: ab\nPassword start: x\nPassword length: 1\n");
    }

    #[test]
    #[should_panic(expected = "seed must be lowercase letters")]
    fn bad_seed_is_rejected() {
        parse("Seed: aB\nPassword start: 1\nPassword length: 1\n");
    }
}
