//! Code shared by the daily binaries in `src/bin`.
use std::io::{self, Read};

/// Reads the puzzle input from stdin, solves it, and prints one line per part.
pub fn run(solve: fn(&str) -> (u64, u64)) {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("read stdin");
    let (part1, part2) = solve(&input);
    println!("part 1: {part1}\npart 2: {part2}");
}
