//! https://adventofcode.com/2026/day/3

#[derive(Hash, PartialEq, Eq, Debug)]
struct Tree {
    x: usize,
    y: usize,
}

pub fn part1(input: &str) -> u64 {
    let mut trees = Vec::new();
    let lines = input.trim().lines().collect::<Vec<_>>();
    let max_y = lines.len();
    let max_x = lines[0].len();
    lines.iter().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.push(Tree { x, y });
            }
        });
    });

    trees.iter().fold(0, |acc, tree| {
        let mut c = 0;
        for xp in (tree.x + 1)..max_x {
            for yp in (tree.y + 1)..max_y {
                if (xp - tree.x) == (yp - tree.y) {
                    let tr = Tree { x: xp, y: tree.y };
                    let br = Tree { x: xp, y: yp };
                    let bl = Tree { x: tree.x, y: yp };

                    if trees.contains(&tr) && trees.contains(&br) && trees.contains(&bl) {
                        c += 1
                    }
                }
            }
        }
        acc + c
    })
}

pub fn part2(input: &str) -> u64 {
    let mut trees = Vec::new();
    let lines = input.trim().lines().collect::<Vec<_>>();
    let max_y = lines.len();
    let max_x = lines[0].len();
    lines.iter().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.push(Tree { x, y });
            }
        });
    });

    trees.iter().fold(0, |acc, tree| {
        let mut c = 0;
        for xp in (tree.x + 1)..max_x {
            for yp in (tree.y + 1)..max_y {
                if (xp - tree.x) == (yp - tree.y) { // TODO: Replace with rotation check
                    let tr = Tree { x: xp, y: tree.y };
                    let br = Tree { x: xp, y: yp };
                    let bl = Tree { x: tree.x, y: yp };

                    if trees.contains(&tr) && trees.contains(&br) && trees.contains(&bl) {
                        c += 1
                    }
                }
            }
        }
        acc + c
    })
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
        assert_eq!(part2(EXAMPLE), 196);
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2(EXAMPLE_2), 6);
    }
}
