use std::collections::{HashMap, HashSet};

use aoc::{
    fetch_input, lines,
    two::{DenseField, IPoint, pt},
};
use itertools::Itertools;

fn main() {
    let input = lines(fetch_input(2026, 6));
    let mut connections = HashMap::<isize, Vec<isize>>::new();

    for line in input {
        let (a, rest) = line.split_once("-").unwrap();
        let a = a.parse().unwrap();
        for b in rest.split(',') {
            let b = b.parse().unwrap();
            // make bidirectional
            connections.entry(a).or_default().push(b);
            connections.entry(b).or_default().push(a);
        }
    }

    let corners = connections
        .iter()
        .filter(|conns| conns.1.len() == 2)
        .collect_vec();

    // Follow the outer edges to find the height and width of the grid.
    let side_len = find_grid_len(&connections, &corners);
    println!("Grid size is {side_len}x{side_len}");

    // Make an empty grid with -1 as sentinel.
    let mut grid = DenseField::new(side_len, side_len, -1isize);

    // Flood fill in 2 edges as a starting point.
    *grid.get_mut(pt(0, 0)) = *corners[0].0;
    flood_2edge(&mut grid, &connections, pt(0, 0));

    // Then use that to fill every column.
    for x in 1..grid.width() {
        flood_col(&mut grid, &connections, x);
    }

    println!(
        "part1 = {}",
        grid.get(pt(grid.width() / 2, grid.height() / 2))
    );

    // Find the right orientation, and the translation required to make our zero
    // based grid be in the right place.
    let translation = orient(&mut grid);

    let p = grid.find(&2026).unwrap() + translation;
    println!("part2 = {},{}", p.x, p.y);
}

fn find_grid_len(
    connections: &HashMap<isize, Vec<isize>>,
    corners: &Vec<(&isize, &Vec<isize>)>,
) -> isize {
    let mut side_len = None;
    for corner in corners {
        let (len, _) = lens_from_corner(connections, *corner.0);
        if let Some(side_len) = side_len {
            assert_eq!(side_len, len);
        } else {
            side_len = Some(len);
        }
    }
    side_len.unwrap()
}

fn orient(grid: &mut DenseField<isize>) -> IPoint {
    // Grossly go through each orientation and flip to find the correct grid
    // orientation. We do the brute force transform of the grid each time.
    let reqs = [(pt(47, 30), 1), (pt(29, 59), 2), (pt(56, 35), 3)];
    for _ in 0..2 {
        grid.transpose();

        for _ in 0..4 {
            grid.rotate_clockwise();

            // Find ID 1 and the translation to make it fit.
            let p = grid.find(&1).unwrap();
            let translation = reqs[0].0 - p;

            // With that translation, do we fit?
            if reqs
                .iter()
                .all(|(p, id)| grid.try_get(*p - translation) == Some(id))
            {
                return translation;
            }
        }
    }
    panic!()
}

fn flood_2edge(
    grid: &mut DenseField<isize>,
    connections: &HashMap<isize, Vec<isize>>,
    start: IPoint,
) {
    let mut edge_dir_ids = vec![];
    let corner_id = *grid.get(start);
    let corner = &connections[&corner_id];
    let mut far_corners = vec![];

    // For a corner, which of its connections only connect to 3 other nodes (and
    // is therefore an edge)
    for fork in corner {
        let dirs = &connections[fork];
        if dirs.len() == 3 {
            edge_dir_ids.push(fork);
        }
    }

    // Should be exactly 2 IDs we follow along the edges.
    assert_eq!(edge_dir_ids.len(), 2);

    for i in 0..2 {
        let edge = edge_dir_ids[i];
        let delta = [pt(0, 1), pt(1, 0)][i];

        // following one edge.
        let mut seen: HashSet<isize> = HashSet::from_iter([corner_id]);
        let mut current = *edge;
        let mut current_pt = start + delta;

        loop {
            seen.insert(current);
            *grid.get_mut(current_pt) = current;
            current_pt += delta;

            // println!("{}", current);
            // which ID are we connected to with 3 connections itself? Should be
            // exactly 1.
            let nexts = connections[&current]
                .iter()
                .filter(|c| connections[c].len() == 3 && !seen.contains(c))
                .cloned()
                .collect_vec();

            // println!("nexts {:?}", nexts);

            if nexts.is_empty() {
                // we hit the corner?
                let corner = connections[&current]
                    .iter()
                    .filter(|c| connections[c].len() == 2)
                    .cloned()
                    .collect_vec();
                assert_eq!(1, corner.len());
                let corner = corner[0];

                seen.insert(corner);
                *grid.get_mut(current_pt) = corner;

                far_corners.push(corner);
                break;
            }

            assert_eq!(nexts.len(), 1);
            current = nexts[0];
        }
    }
}

fn flood_col(grid: &mut DenseField<isize>, connections: &HashMap<isize, Vec<isize>>, x: isize) {
    for y in 1..grid.height() {
        let target = pt(x, y);
        let confounder = target + pt(-1, -1); // this is the 'other' neighbour.
        let confounder_id = *grid.get(confounder);
        assert_ne!(-1, confounder_id);

        // get neighbours that are known
        let ns = grid
            .neighbours4_bounded(target)
            .filter(|(nid, _n)| **nid != -1)
            .map(|(nid, _s)| connections[nid].iter().cloned().collect::<HashSet<isize>>())
            .collect_vec();
        assert_eq!(ns.len(), 2);
        let mut candidates: HashSet<isize> = ns[0].intersection(&ns[1]).cloned().collect();
        assert!(candidates.remove(&confounder_id));
        assert_eq!(1, candidates.len());
        let answer = *candidates.iter().next().unwrap();

        *grid.get_mut(target) = answer;
    }
}

fn lens_from_corner(
    connections: &HashMap<isize, Vec<isize>>,
    corner_id: isize,
) -> (isize, Vec<isize>) {
    let mut edge_dir_ids = vec![];
    let mut lens = vec![];
    let corner = &connections[&corner_id];
    let mut far_corners = vec![];

    // For a corner, which of its connections only connect to 3 other nodes (and
    // is therefore an edge)
    for fork in corner {
        let dirs = &connections[fork];
        if dirs.len() == 3 {
            edge_dir_ids.push(fork);
        }
    }

    // Should be exactly 2 IDs we follow along the edges.
    assert_eq!(edge_dir_ids.len(), 2);

    // Want to follow the 3-connections IDs until we hit a 2 connection one. The
    // number of jumps is the grid size.
    for edge in edge_dir_ids {
        // following one edge.
        let mut seen: HashSet<isize> = HashSet::from_iter([corner_id]);
        let mut current = *edge;

        loop {
            seen.insert(current);

            // println!("{}", current);
            // which ID are we connected to with 3 connections itself? Should be
            // exactly 1.
            let nexts = connections[&current]
                .iter()
                .filter(|c| connections[c].len() == 3 && !seen.contains(c))
                .cloned()
                .collect_vec();

            // println!("nexts {:?}", nexts);

            if nexts.is_empty() {
                // we hit the corner?
                let corner = connections[&current]
                    .iter()
                    .filter(|c| connections[c].len() == 2)
                    .cloned()
                    .collect_vec();
                assert_eq!(1, corner.len());
                let corner = corner[0];

                seen.insert(corner);
                far_corners.push(corner);
                break;
            }

            assert_eq!(nexts.len(), 1);
            current = nexts[0];
        }

        lens.push(seen.len() as isize);
    }

    assert_eq!(2, lens.len());
    assert_eq!(lens[0], lens[1]);
    (lens[0], far_corners)
}

pub fn debug_print(grid: &DenseField<isize>) {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            print!("{:>5}", grid.get(pt(x, y)))
        }
        println!()
    }
}
