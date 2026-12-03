//! https://adventofcode.com/2026/day/3

use std::{
    collections::HashSet,
    sync::atomic::{AtomicUsize, Ordering},
};

use itertools::Itertools;
use rayon::prelude::*;

#[derive(Ord, PartialOrd, Hash, PartialEq, Eq, Debug)]
struct Tree {
    x: usize,
    y: usize,
}
impl Tree {
    pub fn dist_sq(&self, other: &Tree) -> i64 {
        let dx = self.x as i64 - other.x as i64;
        let dy = self.y as i64 - other.y as i64;
        dx * dx + dy * dy
    }
}

fn is_square(trees: &Vec<&Tree>) -> bool {
    let mut dists = [
        trees[0].dist_sq(&trees[1]),
        trees[0].dist_sq(&trees[2]),
        trees[0].dist_sq(&trees[3]),
        trees[1].dist_sq(&trees[2]),
        trees[1].dist_sq(&trees[3]),
        trees[2].dist_sq(&trees[3]),
    ];

    dists.sort_unstable();

    dists[0] > 0
        && dists[0] == dists[1]
        && dists[1] == dists[2]
        && dists[2] == dists[3]
        && dists[4] == dists[5]
        && dists[4] == 2 * dists[0]
}

pub fn part1(input: &str) -> u64 {
    let mut trees = HashSet::new();
    let lines = input.trim().lines().collect::<Vec<_>>();
    let max_y = lines.len();
    let max_x = lines[0].len();
    lines.iter().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.insert(Tree { x, y });
            }
        });
    });

    trees.iter().fold(0, |acc, tree| {
        let mut c = 0;
        let min_d = (max_x - tree.x).min(max_y - tree.x);
        for d in 1..min_d {
            let xp = tree.x + d;
            let yp = tree.y + d;
            let tr = Tree { x: xp, y: tree.y };
            let br = Tree { x: xp, y: yp };
            let bl = Tree { x: tree.x, y: yp };

            if trees.contains(&tr) && trees.contains(&br) && trees.contains(&bl) {
                c += 1
            }
        }
        acc + c
    })
}

pub fn part2(input: &str) -> usize {
    let mut trees = Vec::new();
    let lines = input.trim().lines().collect::<Vec<_>>();
    lines.iter().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.push(Tree { x, y });
            }
        });
    });

    let done = AtomicUsize::new(0);
    trees
        .iter()
        .combinations(4)
        .par_bridge()
        .filter(|sq| {
            let count = done.fetch_add(1, Ordering::Relaxed) + 1;
            if count % 100_000_000 == 0 {
                println!("Processed {count} items");
            }
            is_square(sq)
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#####
#####
#####
#####
#####
";
    const EXAMPLE_2: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
    const EXAMPLE_4: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 30);
        println!("");
    }
    #[test]
    fn part1_example_2() {
        assert_eq!(part1(EXAMPLE_2), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_4), 196);
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2(EXAMPLE_2), 6);
    }

    #[test]
    fn is_square_example() {
        /*
        .#...
        ....#
        .....
        #....
        ...#.*/
        let t1 = Tree { x: 1, y: 0 };
        let t2 = Tree { x: 4, y: 1 };
        let t3 = Tree { x: 0, y: 3 };
        let t4 = Tree { x: 3, y: 4 };
        let v = vec![&t1, &t2, &t3, &t4];
        assert!(is_square(&v));
    }
}
