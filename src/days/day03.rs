//! https://adventofcode.com/2026/day/3

struct Forset {
    w: usize,
    h: usize,
    grid: Vec<bool>,
    trees: Vec<(i64, i64)>,
}

impl Forset {
    fn parse(input: &str) -> Self {
        let input = input.trim();
        let w = input.find('\n').unwrap_or(input.len());
        // Store the forest as a flat list of true/false for tree or not tree
        // e.g. ..#... would be F,F,T,F,F,F
        let grid: Vec<bool> = input
            .split('\n')
            .flat_map(|line| line.bytes().map(|b| b == b'#'))
            .collect();
        let h = grid.len() / w;

        // List of all trees,
        let trees: Vec<(i64, i64)> = grid
            .iter()
            .enumerate()
            .filter(|&(_, &t)| t)
            .map(|(i, _)| ((i % w) as i64, (i / w) as i64))
            .collect();
        Forset { w, h, grid, trees }
    }

    fn is_tree(&self, x: i64, y: i64) -> bool {
        // Make sure x any y are >0 and within w/h
        // then check true false value in grid lookup
        x >= 0
            && y >= 0
            && (x as usize) < self.w
            && (y as usize) < self.h
            && self.grid[y as usize * self.w + x as usize]
    }
}

pub fn part1(input: &str) -> u64 {
    let forest = Forset::parse(input);
    forest.trees.iter().fold(0, |acc, tree| {
        let mut c = 0;
        let min_d = (forest.w as i64 - tree.0).min(forest.h as i64 - tree.1);
        for d in 1..min_d {
            let xp = tree.0 + d;
            let yp = tree.1 + d;
            let tr = (xp, tree.1);
            let br = (xp, yp);
            let bl = (tree.0, yp);

            if forest.is_tree(tr.0, tr.1)
                && forest.is_tree(br.0, br.1)
                && forest.is_tree(bl.0, bl.1)
            {
                c += 1
            }
        }
        acc + c
    })
}

pub fn part2(input: &str) -> usize {
    let forest = Forset::parse(input);
    let total: usize = forest
        .trees
        .iter()
        .enumerate()
        .map(|(i, t1)| {
            forest.trees[i + 1..]
                .iter()
                .map(|t2| {
                    // Assume t1 -> t2 is one edge.
                    let (x1, y1) = (t1.0, t1.1);
                    let (x2, y2) = (t2.0, t2.1);
                    let (dx, dy) = (x2 - x1, y2 - y1);

                    // Check both connected edges to see if they end in a valid tree.
                    [(-dy, dx), (dy, -dx)]
                        .into_iter()
                        .filter(|&(rx, ry)| {
                            forest.is_tree(x1 + rx, y1 + ry) && forest.is_tree(x2 + rx, y2 + ry)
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
