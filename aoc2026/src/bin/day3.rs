use aoc::{
    fetch_input, lines,
    two::{DenseField, pt},
};

#[derive(Clone, Copy, PartialEq)]
enum Patch {
    Tree,
    Empty,
}

impl From<u8> for Patch {
    fn from(value: u8) -> Self {
        match value {
            b'#' => Patch::Tree,
            b'.' => Patch::Empty,
            _ => panic!("Patch was not tree/empty"),
        }
    }
}

fn main() {
    let input = lines(fetch_input(2026, 3));
    let field = DenseField::<Patch>::from_lines(input);
    println!("part1 = {}", part1(&field));
    println!("part1 = {}", part2(&field));
}

fn part1(field: &DenseField<Patch>) -> i32 {
    let mut count = 0;

    for p in field.points_row_major() {
        if *field.get(p) == Patch::Empty {
            continue;
        }

        let max = (field.width() - p.x).min(field.height() - p.y);

        for len in 1..max {
            let top_right = p + pt(len, 0);
            let bottom_left = p + pt(0, len);
            let bottom_right = p + pt(len, len);

            if [top_right, bottom_left, bottom_right]
                .iter()
                .all(|p| *field.get(*p) == Patch::Tree)
            {
                count += 1;
            }
        }
    }
    count
}

fn part2(field: &DenseField<Patch>) -> i32 {
    let mut count = 0;

    // for each tree, assume it's top left.
    for p in field.points_row_major() {
        if *field.get(p) == Patch::Empty {
            continue;
        }

        // from 1 since we always need to be top-left.
        for x in 1..(field.width() - p.x) {
            for y in 0..(field.height() - p.y) {
                let tl = p;
                let tr = tl + pt(x, y);
                let br = tr + pt(-y, x);
                let bl = tl + pt(-y, x);

                if [tr, br, bl]
                    .iter()
                    .all(|p| field.try_get(*p) == Some(&Patch::Tree))
                {
                    count += 1;
                }
            }
        }
    }
    count
}
