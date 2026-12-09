//! https://adventofcode.com/2026/day/9

struct Grid<T> {
    width: usize,
    data: Vec<T>,
}

/// Each trace shape and the sides it connects to: (shape, left, right, up, down).
const SHAPES: [(u8, bool, bool, bool, bool); 6] = [
    (b'|', false, false, true, true),
    (b'-', true, true, false, false),
    (b'F', false, true, false, true),
    (b'7', true, false, false, true),
    (b'L', false, true, true, false),
    (b'J', true, false, true, false),
];

impl Grid<u8> {
    /// Parses a newline-separated grid. Width is taken from the first line;
    /// newlines are dropped and any trailing junk past `width` is ignored.
    fn from(input: &[u8]) -> Self {
        let mut lines = input.split(|&b| b == b'\n').filter(|l| !l.is_empty());
        let first = lines.next().unwrap_or_default();
        let width = first.len();
        let mut data = first.to_vec();
        for line in lines {
            data.extend_from_slice(&line[..width.min(line.len())]);
        }
        Self { width, data }
    }

    fn solve(&mut self) {
        let width = self.width;
        let len = self.data.len();
        // Loop until nothing more can be solved
        loop {
            let dots_before = self.data.iter().filter(|&&b| b == b'.').count();
            for i in 0..len {
                if self.data[i] != b'.' {
                    continue;
                }
                let x = i % width;
                let y = i / width;

                if x == 0 && y == 0 {
                    self.data[i] = b'F';
                } else if x == width - 1 && y == 0 {
                    self.data[i] = b'7';
                } else if i == len - width {
                    self.data[i] = b'L';
                } else if i == len - 1 {
                    self.data[i] = b'J';
                } else {
                    // Not a corner, check the 4 points above, below left right to work out what this
                    // char should be. Off the grid counts as an obstruction.
                    let left = if x > 0 { self.data[i - 1] } else { b'#' };
                    let right = if x + 1 < width {
                        self.data[i + 1]
                    } else {
                        b'#'
                    };
                    let up = if y > 0 { self.data[i - width] } else { b'#' };
                    let down = if i + width < len {
                        self.data[i + width]
                    } else {
                        b'#'
                    };

                    let from_left = matches!(left, b'-' | b'F' | b'L');
                    let from_right = matches!(right, b'-' | b'7' | b'J');
                    let from_up = matches!(up, b'|' | b'F' | b'7');
                    let from_down = matches!(down, b'|' | b'L' | b'J');

                    let open_left = from_left || left == b'.';
                    let open_right = from_right || right == b'.';
                    let open_up = from_up || up == b'.';
                    let open_down = from_down || down == b'.';

                    let side_ok = |uses: bool, from: bool, open: bool| {
                        if uses { open } else { !from }
                    };

                    // Every damaged tile is some trace: fill it when only one shape fits.
                    let mut fits = SHAPES.iter().filter(|&&(_, l, r, u, d)| {
                        side_ok(l, from_left, open_left)
                            && side_ok(r, from_right, open_right)
                            && side_ok(u, from_up, open_up)
                            && side_ok(d, from_down, open_down)
                    });
                    // If fits has one item take it out, throw away the from,open bools,
                    // send next makes sure a second shape didn't match
                    if let (Some(&(shape, ..)), None) = (fits.next(), fits.next()) {
                        self.data[i] = shape;
                    }
                }
            }
            let dots_after = self.data.iter().filter(|&&b| b == b'.').count();
            if dots_after == dots_before {
                break;
            }
        }
    }

    fn calc_time(&self) -> usize {
        let mut total = 0;

        for (i, item) in self.data.iter().enumerate() {
            let x = i % self.width;
            let y = i / self.width;
            let char_factor = match *item {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            let sum = (1 + (1000 * x) + (y)) * char_factor;
            total += sum;
        }

        total
    }
}

impl std::fmt::Debug for Grid<u8> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.width == 0 {
            return Ok(());
        }
        for row in self.data.chunks(self.width) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

pub fn part1(input: &str) -> usize {
    let mut grid = Grid::from(input.as_bytes());
    grid.solve();
    grid.calc_time()
}

pub fn part2(_input: &str) -> crate::Unsolved {
    crate::Unsolved
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
    const EXAMPLE_ANS: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    #[test]
    fn test_calc_time() {
        let grid = Grid::from(EXAMPLE_ANS.as_bytes());
        assert_eq!(grid.calc_time(), 1853455);
    }

    #[test]
    fn part1_example() {
        let mut grid = Grid::from(EXAMPLE.as_bytes());
        grid.solve();
        assert_eq!(
            part1(EXAMPLE),
            1853455,
            "\nExpected;\n{}\nGot:\n{:?}",
            EXAMPLE_ANS,
            grid
        );
    }

    #[test]
    #[ignore = "add the example and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
