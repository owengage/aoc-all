use std::collections::{HashMap, VecDeque};

use aoc::{fetch_input, lines};
use itertools::Itertools;

fn main() {
    let input = lines(fetch_input(2026, 4));
    let mut count = 0;

    for line in &input {
        let instr = shortest_instr(line);
        count += instr.len();
    }

    println!("part1 = {count}"); // 8142

    let supercode = input.into_iter().join("");

    // Get the only possible prefixes for the code. From here we can rule out
    // candidates by guessing a random questionmark. For each questionmark
    // search each colour, if we rule out every colour the entire code must be invalid.
    let candidates = workable_prefixes(&supercode);
    // println!(
    //     "lens: {:#?}, code len: {}",
    //     candidates.iter().map(|c| c.len()).collect_vec(),
    //     supercode.len()
    // );

    let round2 = candidates
        .iter()
        .filter(|can| is_completable(&supercode, can))
        .collect_vec();

    println!("{} candidates", round2.len());
    // let part2 = shortest_instr(&supercode);
    // println!("part2 = {part2}"); // 1799 guessed from candidates, worked!
}

fn is_completable(supercode: &str, candidate: &str) -> bool {
    let colours = "roygbv".chars().collect_vec();
    println!("is completable? {}", candidate.len());

    'cand: for i in 0..candidate.len() {
        if candidate.as_bytes()[i] != b'?' {
            continue;
        }
        // For each questionmark, is there a valid colour that COULD fill it?
        for col in &colours {
            let mut filled = candidate.to_owned().into_bytes();
            filled[i] = *col as u8;
            let filled = String::from_utf8(filled).unwrap();
            if validate_instr(supercode, &filled) {
                continue 'cand; // can be filled
            }
        }

        return false; // couldn't be filled
    }

    true
}

fn shortest_instr(barcode: &str) -> String {
    let mut heads = VecDeque::new();
    let colours = "roygbv".chars().collect_vec();
    colours.iter().for_each(|c| heads.push_back(c.to_string()));

    while let Some(head) = heads.pop_front() {
        if validate_instr(barcode, &head) {
            // bfs, so by construction this is shortest code
            return head;
        }

        // What're the new heads from here?
        colours.iter().for_each(|c| {
            let mut new = head.clone();
            new.push(*c);
            heads.push_back(new)
        });
    }

    "r".to_string()
}

fn validate_instr(barcode: &str, instr: &str) -> bool {
    let barcode = barcode.chars();
    let mut zip = instr.chars().cycle().zip(barcode);
    zip.all(|(a, b)| a == b || a == '?' || b == '?')
}

fn workable_prefixes(barcode: &str) -> Vec<String> {
    let mut candidates = vec![];

    for i in 1..=barcode.len() {
        let prefix = &barcode[0..i];
        if validate_instr(barcode, prefix) {
            candidates.push(prefix.to_string());
        }
    }

    candidates
}

#[cfg(test)]
mod test {
    use aoc::lines_from_str;

    use crate::shortest_instr;

    #[test]
    fn test_parse() {
        // Thoughts:
        // - the start would be an anchor. Any prefix we know much be the prefix
        //   of the instruction.
        // - Guessing candidates and checking feels potentially too compute
        //   heavy but the isntructions are not very long, so probably viable.
        // - Depth first dearch?
        // - if there's ever a streak like 'rbr' we know it has to be at least 2
        //   long.
        // - it has to be <= the barcode length.
        // - make initial candidates from longest known bit? Tricky.
        // Given instr of length N, we could validate if r???.. fits, then guess
        // another character of that instr length. But have no idea what length
        // is acceptable.
        //
        // If we do this we know that the code prefix has to match our guess.
        // From that we could narrow down code lengths a bit?
        assert_eq!(shortest_instr("???").len(), 1);
        assert_eq!(shortest_instr("rgbrgbrgbr").len(), 3);
        assert_eq!(shortest_instr("?b?????").len(), 1);
        assert_eq!(shortest_instr("??bg?v??").len(), 4);
    }
}
