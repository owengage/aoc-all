use aoc::{fetch_input, text};
use itertools::Itertools;

fn main() {
    let input = text(fetch_input(2026, 2));
    let part1 = follow(&input);
    println!("part1 = {part1}");

    // part 2 we want to sort the instructions so when we run out of a letter we
    // then go to the next furthest letter. This order is that.
    let order = "rvbgyo";
    let mut instrs = input.trim().chars().collect_vec();
    instrs.sort_by_key(|v| order.find(*v).unwrap());
    println!("part2 = {}", follow(&instrs.into_iter().join("")))
}

fn follow(input: &str) -> isize {
    let order = "roygbv";

    let mut dist = 0isize;
    let mut pos = 0isize;

    for instr in input.trim().chars() {
        // distance from start
        let i = order.find(instr).unwrap() as isize;
        if pos < i {
            // the new waypoint is infront of us.
            dist += i - pos;
        } else {
            // waypoint is 'behind' us
            dist += order.len() as isize - pos; // get to the end
            dist += i; // then to the next waypoint
        }

        pos = i;
    }

    dist
}

#[cfg(test)]
mod test {
    use crate::follow;

    #[test]
    fn test_parse() {
        assert_eq!(follow("vvvvvv"), 35);
        assert_eq!(follow("vbgyor"), 30)
    }
}
