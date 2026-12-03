//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

#[derive(Ord, PartialOrd, Hash, PartialEq, Eq, Debug)]
struct Tree {
    x: usize,
    y: usize,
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
    // Set for fast lookup
    let tree_set = trees.iter().collect::<HashSet<_>>();
    // util inline fn to see if a tree exists in the set.
    // x/y could be negative so handle that.
    let has_tree = |x: i64, y: i64| match (usize::try_from(x), usize::try_from(y)) {
        (Ok(x), Ok(y)) => tree_set.contains(&Tree { x, y }),
        _ => false,
    };

    let total: usize = trees
        .iter()
        .enumerate()
        .map(|(i, t1)| {
            trees[i + 1..]
                .iter()
                .map(|t2| {
                    // Assume t1 -> t2 is one edge.
                    let (x1, y1) = (t1.x as i64, t1.y as i64);
                    let (x2, y2) = (t2.x as i64, t2.y as i64);
                    let (dx, dy) = (x2 - x1, y2 - y1);

                    // Check both connected edges to see if they end in a valid tree.
                    [(-dy, dx), (dy, -dx)]
                        .into_iter()
                        .filter(|&(rx, ry)| {
                            has_tree(x1 + rx, y1 + ry) && has_tree(x2 + rx, y2 + ry)
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum();
    // counted valid sides, div 4 to get square counts.
    total / 4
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
}
