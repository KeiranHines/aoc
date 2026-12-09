//! https://adventofcode.com/2026/day/9

#[derive(Clone)]
struct Grid<T> {
    width: usize,
    data: Vec<T>,
}

/// Result of running `solve` until nothing more can be deduced.
enum State {
    Solved,
    Stuck,
    Contradiction,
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

    /// Every shape that could go at `i` given its current neighbours.
    /// Corners need no special case: two of their sides are off the grid, so only one shape fits.
    fn candidates(&self, i: usize) -> Vec<u8> {
        let width = self.width;
        let len = self.data.len();
        let x = i % width;
        let y = i / width;

        // Check the 4 points above, below left right to work out what this char could be.
        // Off the grid counts as an obstruction.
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

        SHAPES
            .iter()
            .filter(|&&(_, l, r, u, d)| {
                side_ok(l, from_left, open_left)
                    && side_ok(r, from_right, open_right)
                    && side_ok(u, from_up, open_up)
                    && side_ok(d, from_down, open_down)
            })
            .map(|&(shape, ..)| shape)
            .collect()
    }

    fn solve(&mut self) -> State {
        let len = self.data.len();
        // Loop until nothing more can be solved
        loop {
            let dots_before = self.data.iter().filter(|&&b| b == b'.').count();
            for i in 0..len {
                if self.data[i] != b'.' {
                    continue;
                }
                // Every damaged tile is some trace: fill it when only one shape fits,
                // and give up if none do.
                let fits = self.candidates(i);
                match fits.len() {
                    0 => return State::Contradiction,
                    1 => self.data[i] = fits[0],
                    _ => {}
                }
            }
            let dots_after = self.data.iter().filter(|&&b| b == b'.').count();
            if dots_after == 0 {
                return State::Solved;
            }
            if dots_after == dots_before {
                return State::Stuck;
            }
        }
    }

    /// Solve what we can, then guess at the dot with the fewest options and recurse on a
    /// clone. Only backtrack on a contradiction. If stuck recurse again.
    /// Returns true (and keeps the solved grid) if a complete solution was found.
    fn replace_and_solve(&mut self) -> bool {
        match self.solve() {
            State::Contradiction => return false,
            State::Solved => return self.is_one_loop(),
            // Don't bother guessing if the pieces can no longer make one loop
            State::Stuck if !self.can_be_joined() => return false,
            State::Stuck => {}
        }

        // Pick the unsolved dot with the fewest candidates to keep the search small
        let Some((i, fits)) = (0..self.data.len())
            .filter(|&i| self.data[i] == b'.')
            .map(|i| (i, self.candidates(i)))
            .min_by_key(|(_, fits)| fits.len())
        else {
            return true;
        };

        for shape in fits {
            let mut guess = self.clone();
            guess.data[i] = shape;
            if guess.replace_and_solve() {
                *self = guess;
                return true;
            }
        }
        false
    }

    // Check if there is a loop, or ends that are cut off from the rest of the
    // grid and can't be connected
    fn can_be_joined(&self) -> bool {
        let width = self.width;
        let len = self.data.len();
        let shape_of = |b: u8| SHAPES.iter().find(|&&(shape, ..)| shape == b);
        // Neighbours of i as (left, right, up, down), None if off the grid
        let neighbours = |i: usize| -> [Option<usize>; 4] {
            let x = i % width;
            [
                (x > 0).then(|| i - 1),
                (x + 1 < width).then(|| i + 1),
                (i >= width).then(|| i - width),
                (i + width < len).then(|| i + width),
            ]
        };

        // Flood fill to give every trace chunk and every dot region a group id.
        // Traces join along their connections, dots join to any neighbouring dot.
        let mut group = vec![usize::MAX; len];
        let mut is_region = Vec::new();
        let mut chunks = 0;
        for start in 0..len {
            let is_dot = self.data[start] == b'.';
            if group[start] != usize::MAX || (!is_dot && shape_of(self.data[start]).is_none()) {
                continue;
            }
            if !is_dot {
                chunks += 1;
            }
            let id = is_region.len();
            is_region.push(is_dot);
            let mut stack = vec![start];
            while let Some(i) = stack.pop() {
                if group[i] != usize::MAX {
                    continue;
                }
                group[i] = id;
                if is_dot {
                    for j in neighbours(i).into_iter().flatten() {
                        if self.data[j] == b'.' {
                            stack.push(j);
                        }
                    }
                } else {
                    let &(_, l, r, u, d) = shape_of(self.data[i]).unwrap();
                    for (uses, j) in [l, r, u, d].into_iter().zip(neighbours(i)) {
                        if let (true, Some(j)) = (uses, j)
                            && self.data[j] != b'.'
                        {
                            stack.push(j);
                        }
                    }
                }
            }
        }
        if chunks == 0 {
            return true;
        }

        // Every trace pointing to a dot means that traces chunk need to include that group of dots.
        let groups = is_region.len();
        let mut ends = vec![0; groups];
        let mut region_chunk = vec![usize::MAX; groups];
        let mut mixed = vec![false; groups];
        let mut parent: Vec<usize> = (0..groups).collect();
        fn find(parent: &mut [usize], mut a: usize) -> usize {
            while parent[a] != a {
                parent[a] = parent[parent[a]];
                a = parent[a];
            }
            a
        }
        for i in 0..len {
            let Some(&(_, l, r, u, d)) = shape_of(self.data[i]) else {
                continue;
            };
            for (uses, j) in [l, r, u, d].into_iter().zip(neighbours(i)) {
                let (true, Some(j)) = (uses, j) else {
                    continue;
                };
                if self.data[j] != b'.' {
                    continue;
                }
                let (chunk, region) = (group[i], group[j]);
                ends[chunk] += 1;
                ends[region] += 1;
                if region_chunk[region] == usize::MAX {
                    region_chunk[region] = chunk;
                } else if region_chunk[region] != chunk {
                    mixed[region] = true;
                }
                let (a, b) = (find(&mut parent, chunk), find(&mut parent, region));
                parent[a] = b;
            }
        }

        for g in 0..groups {
            // A chunk with no ends can't be reached,
            // if there is an odd number of ends one will
            // be left out.
            if ends[g] == 0 || ends[g] % 2 == 1 {
                return false;
            }

            // If there is two ends into a region with more than one chunk
            // one will get left behind
            if is_region[g] && !mixed[g] && chunks > 1 {
                return false;
            }
        }

        // Every chunk and region has to be tied together into one piece
        let root = find(&mut parent, 0);
        (0..groups).all(|g| find(&mut parent, g) == root)
    }

    /// Walk from the first trace tile following its connections; true if that reaches every
    /// trace tile on the grid.
    fn is_one_loop(&self) -> bool {
        let width = self.width;
        let is_trace = |b: u8| SHAPES.iter().any(|&(shape, ..)| shape == b);
        let total = self.data.iter().filter(|&&b| is_trace(b)).count();
        let Some(start) = self.data.iter().position(|&b| is_trace(b)) else {
            return false;
        };

        let mut seen = vec![false; self.data.len()];
        let mut stack = vec![start];
        let mut visited = 0;
        while let Some(i) = stack.pop() {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            visited += 1;
            let &(_, l, r, u, d) = SHAPES
                .iter()
                .find(|&&(shape, ..)| shape == self.data[i])
                .unwrap();
            // Solved grids are consistent, so a connected side always has a trace beside it
            if l {
                stack.push(i - 1);
            }
            if r {
                stack.push(i + 1);
            }
            if u {
                stack.push(i - width);
            }
            if d {
                stack.push(i + width);
            }
        }
        visited == total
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

pub fn part2(input: &str) -> usize {
    let mut grid = Grid::from(input.as_bytes());
    grid.solve();
    grid.replace_and_solve();
    grid.calc_time()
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
    const TRACED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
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
    fn part2_example() {
        let mut grid = Grid::from(EXAMPLE.as_bytes());
        grid.solve();
        grid.replace_and_solve();
        assert_eq!(
            grid.calc_time(),
            2663193,
            "\nExpected;\n{}\nGot:\n{:?}",
            TRACED,
            grid
        );
    }
}
