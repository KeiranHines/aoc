//! https://adventofcode.com/2026/day/3

use std::collections::HashSet;

#[derive(Ord, PartialOrd, Hash, PartialEq, Eq, Debug)]
struct Tree {
    x: i64,
    y: i64,
}

pub fn part1(input: &str) -> u64 {
    let mut trees = HashSet::new();
    let lines = input.trim().lines().collect::<Vec<_>>();
    let max_y = lines.len() as i64;
    let max_x = lines[0].len() as i64;
    lines.iter().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.insert(Tree {
                    x: x as i64,
                    y: y as i64,
                });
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
    input.trim().lines().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.push(Tree {
                    x: x as i64,
                    y: y as i64,
                });
            }
        });
    });
    // Set for fast lookup
    let tree_set = trees.iter().collect::<HashSet<_>>();
    // util inline fn to see if a tree exists in the set.
    // x/y could be negative so handle that.

    let total: usize = trees
        .iter()
        .enumerate()
        .map(|(i, t1)| {
            trees[i + 1..]
                .iter()
                .map(|t2| {
                    // Assume t1 -> t2 is one edge.
                    let (x1, y1) = (t1.x, t1.y);
                    let (x2, y2) = (t2.x, t2.y);
                    let (dx, dy) = (x2 - x1, y2 - y1);

                    // Check both connected edges to see if they end in a valid tree.
                    [(-dy, dx), (dy, -dx)]
                        .into_iter()
                        .filter(|&(rx, ry)| {
                            tree_set.contains(&Tree {
                                x: x1 + rx,
                                y: y1 + ry,
                            }) && tree_set.contains(&Tree {
                                x: x2 + rx,
                                y: y2 + ry,
                            })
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
