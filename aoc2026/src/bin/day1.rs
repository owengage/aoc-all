use std::collections::HashMap;

use aoc::{fetch_input, lines};
use itertools::Itertools as _;

fn main() {
    let input = lines(fetch_input(2026, 1));
    let mut counts = HashMap::<usize, usize>::new();

    for line in &input {
        let kv = counts.entry(line.trim().parse().unwrap()).or_default();
        *kv += 1;
    }

    let mut pairs = counts.iter().collect_vec();
    pairs.sort_by(|a, b| a.1.cmp(b.1));

    let part1: usize = pairs.iter().rev().take(3).map(|kv| kv.0).product();
    println!("part1 = {part1}");

    let part2: usize = pairs.iter().take(3).map(|kv| kv.0).product();
    println!("part2 = {part2}");
}

#[cfg(test)]
mod test {
    use aoc::lines_from_str;

    #[test]
    fn test_parse() {}
}
