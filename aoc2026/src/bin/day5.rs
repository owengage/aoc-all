use std::collections::{HashSet, VecDeque};

use aoc::{StrExt, fetch_input, text};
use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(isize),
    Mult(isize),
    Div(isize),
    Replace(char, char),
    Oct,
    Backspace,
}

impl Button {
    fn apply(self, v: isize) -> isize {
        let new = match self {
            Button::Append(a) => {
                let mut s = v.to_string();
                s.push_str(&a.to_string());
                s.parse().unwrap()
            }
            Button::Mult(m) => v * m,
            Button::Div(d) => v / d,
            Button::Replace(a, b) => v
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Backspace => {
                let mut s = v.to_string();
                s.pop();
                if s.is_empty() { 0 } else { s.parse().unwrap() }
            }
        };

        if new > 9999 {
            v // does nothing
        } else {
            new
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Head {
    v: isize,
    depth: isize,
}

fn main() {
    let input = text(fetch_input(2026, 5));
    let btns = input
        .split_ascii_whitespace()
        .map(|bs| bs.strip_brackets('[', ']').unwrap())
        .map(|btn| match btn {
            "bksp" => Button::Backspace,
            "oct" => Button::Oct,
            s => {
                if let Some(n) = s.strip_prefix("*") {
                    Button::Mult(n.parse().unwrap())
                } else if let Some(n) = s.strip_prefix("/") {
                    Button::Div(n.parse().unwrap())
                } else if s.contains("->") {
                    let parts = s.split_once_parse("->");
                    Button::Replace(parts.0, parts.1)
                } else if let Ok(n) = s.parse() {
                    Button::Append(n)
                } else {
                    panic!()
                }
            }
        })
        .collect_vec();

    part1(&btns);
    part2(&btns);
}

fn part1(btns: &[Button]) {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(Head { v: 0, depth: 0 });

    while let Some(head) = queue.pop_front() {
        seen.insert(head.v);
        if head.depth >= 3 {
            continue;
        }

        for btn in btns {
            let new = btn.apply(head.v);
            queue.push_back(Head {
                v: new,
                depth: head.depth + 1,
            });
        }
    }

    let part1: isize = seen.iter().sum();
    println!("part1 = {part1}");
}

fn part2(btns: &[Button]) {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(Head { v: 0, depth: 0 });

    while let Some(head) = queue.pop_front() {
        let seen_before = !seen.insert(head.v);

        if seen_before {
            // we've already explored everything from here, so no point
            // continuing
            continue;
        }

        for btn in btns {
            let new = btn.apply(head.v);
            queue.push_back(Head {
                v: new,
                depth: head.depth + 1,
            });
        }
    }

    let part2: isize = seen.iter().sum();
    println!("part2 = {part2}");
}
