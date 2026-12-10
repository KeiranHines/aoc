//! https://adventofcode.com/2026/day/10

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[derive(Clone, Copy)]
enum Direction {
    U,
    D,
    L,
    R,
}

impl Direction {
    const ALL: [Direction; 4] = [Self::U, Self::D, Self::L, Self::R];
}

#[derive(Clone)]
struct Grid<T> {
    width: usize,
    data: Vec<T>,
    robots: Vec<usize>,
    shelters: Vec<usize>, //indexes
    /// Shortest distance from (start, end), `usize::MAX` if there is no path.
    paths: HashMap<(usize, usize), usize>,
}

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
        // FIXME: Improve this so we only iterate the map once
        let robots = data
            .iter()
            .enumerate()
            .filter_map(|(index, &value)| (value == b'@').then_some(index))
            .collect();
        let shelters = data
            .iter()
            .enumerate()
            .filter_map(|(index, &value)| (value == b'S').then_some(index))
            .collect();
        Self {
            width,
            data,
            robots,
            shelters,
            paths: HashMap::new(),
        }
    }

    /// A* from `start` to `end`, stepping up, down, left or right onto '.', '@' or 'S'
    /// tiles. Returns `usize::MAX` if `end` can't be reached.
    /// Every tile on the path found gets its distance to `end` cached.
    fn find_shortest_path(&mut self, start: usize, end: usize) -> usize {
        if let Some(&dist) = self.paths.get(&(start, end)) {
            return dist;
        }

        let width = self.width;
        let len = self.data.len();
        let (end_x, end_y) = (end % width, end / width);
        let manhattan = |i: usize| (i % width).abs_diff(end_x) + (i / width).abs_diff(end_y);
        let is_open = |b: u8| matches!(b, b'.' | b'@' | b'S');

        let mut best = vec![usize::MAX; len];
        let mut came_from = vec![usize::MAX; len];
        let mut queue = BinaryHeap::new();
        best[start] = 0;
        queue.push(Reverse((manhattan(start), 0, start)));
        while let Some(Reverse((_, dist, i))) = queue.pop() {
            if i == end {
                break;
            }
            // A cheaper way here was already found and queued
            if dist > best[i] {
                continue;
            }
            let x = i % width;
            let neighbours = [
                (x > 0).then(|| i - 1),
                (x + 1 < width).then(|| i + 1),
                (i >= width).then(|| i - width),
                (i + width < len).then(|| i + width),
            ];
            for j in neighbours.into_iter().flatten() {
                if !is_open(self.data[j]) || dist + 1 >= best[j] {
                    continue;
                }
                best[j] = dist + 1;
                came_from[j] = i;
                queue.push(Reverse((dist + 1 + manhattan(j), dist + 1, j)));
            }
        }

        let dist = best[end];
        if dist == usize::MAX {
            self.paths.insert((start, end), dist);
            return dist;
        }
        // Walk back from the end, caching how far each tile on the path is from the end
        let mut i = end;
        while i != usize::MAX {
            self.paths.insert((i, end), dist - best[i]);
            i = came_from[i];
        }
        dist
    }

    /// Shortest distance from every robot to every shelter it can reach,
    /// as (robot, shelter, distance).
    fn solve(&mut self) -> Vec<(usize, usize, usize)> {
        let mut options = Vec::new();
        for robot in self.robots.clone() {
            for shelter in self.shelters.clone() {
                let dist = self.find_shortest_path(robot, shelter);
                if dist != usize::MAX {
                    options.push((robot, shelter, dist));
                }
            }
        }
        options
    }

    /// The tiles directly up, down, left and right of `i` that aren't walls.
    fn open_neighbours(&self, i: usize) -> Vec<usize> {
        let (x, y) = (i % self.width, i / self.width);
        let height = self.data.len() / self.width;

        let mut neighbours = Vec::new();
        if x > 0 {
            neighbours.push(i - 1);
        }
        if x + 1 < self.width {
            neighbours.push(i + 1);
        }
        if y > 0 {
            neighbours.push(i - self.width);
        }
        if y + 1 < height {
            neighbours.push(i + self.width);
        }
        neighbours.retain(|&j| self.data[j] != b'#');
        neighbours
    }

    /// Distance from every tile to its nearest shelter (`usize::MAX` if none is reachable).
    ///
    /// Works outwards from all the shelters at once one step at a time
    fn shelter_distances(&self) -> Vec<usize> {
        let mut distances = vec![usize::MAX; self.data.len()];
        for &shelter in &self.shelters {
            distances[shelter] = 0;
        }

        let mut step = self.shelters.clone();
        let mut distance = 0;
        while !step.is_empty() {
            distance += 1;
            let mut next_ring = Vec::new();
            for tile in step {
                for neighbour in self.open_neighbours(tile) {
                    if distances[neighbour] == usize::MAX {
                        distances[neighbour] = distance;
                        next_ring.push(neighbour);
                    }
                }
            }
            step = next_ring;
        }
        distances
    }

    /// Where the robot will be after a step in the direction
    fn step(&self, tile: usize, direction: Direction) -> usize {
        let (x, y) = (tile % self.width, tile / self.width);
        let height = self.data.len() / self.width;
        let target = match direction {
            Direction::L if x > 0 => tile - 1,
            Direction::R if x + 1 < self.width => tile + 1,
            Direction::U if y > 0 => tile - self.width,
            Direction::D if y + 1 < height => tile + self.width,
            _ => return tile,
        };
        if self.data[target] == b'#' {
            tile
        } else {
            target
        }
    }

    /// A* over the positions of all robots at once. Each move sends every robot one
    /// step in the same direction; a robot facing a wall '#' stays where it is.
    fn solve_all(&mut self) -> usize {
        let to_shelter = self.shelter_distances();
        // Each move brings a robot at most one step closer, so the robot furthest away goes first,
        // golf style. all robots should finish at the same time right... right...
        let heuristic = |robots: &[usize]| robots.iter().map(|&r| to_shelter[r]).max().unwrap_or(0);

        let mut start = self.robots.clone();
        start.sort_unstable();
        if heuristic(&start) == usize::MAX {
            return usize::MAX;
        }

        let mut best: HashMap<Vec<usize>, usize> = HashMap::from([(start.clone(), 0)]);
        //https://idiomatic-rust-snippets.org/algorithms/graph/a-star.html uses a binary heap
        // Binary heap is a max heap, every call in and out should be reversed, or use negative
        // priority, I don't want to change it signed ints.
        let mut queue = BinaryHeap::from([Reverse((heuristic(&start), 0, start))]);
        while let Some(Reverse((_, dist, robots))) = queue.pop() {
            if robots.iter().all(|&r| self.data[r] == b'S') {
                return dist;
            }
            // A cheaper way here was already found and queued
            if dist > best[&robots] {
                continue;
            }
            for direction in Direction::ALL {
                let mut next: Vec<usize> =
                    robots.iter().map(|&r| self.step(r, direction)).collect();
                // Robots are interchangeable, so sorting merges equivalent states
                next.sort_unstable();
                if best.get(&next).is_some_and(|&d| d <= dist + 1) {
                    continue;
                }
                best.insert(next.clone(), dist + 1);
                queue.push(Reverse((dist + 1 + heuristic(&next), dist + 1, next)));
            }
        }
        usize::MAX
    }

    fn compute_cost(&self, options: &[(usize, usize, usize)]) -> usize {
        let mut taken = Vec::new();
        self.cheapest_from(options, 0, &mut taken)
    }

    fn cheapest_from(
        &self,
        options: &[(usize, usize, usize)],
        next: usize,
        taken: &mut Vec<usize>,
    ) -> usize {
        // Every robot has a shelter
        let Some(&robot) = self.robots.get(next) else {
            return 0;
        };

        let mut best = usize::MAX;
        for &(_, shelter, dist) in options.iter().filter(|&&(r, ..)| r == robot) {
            if taken.contains(&shelter) {
                continue;
            }
            taken.push(shelter);
            let rest = self.cheapest_from(options, next + 1, taken);
            taken.pop();
            best = best.min(dist.saturating_add(rest));
        }
        best
    }
}

pub fn part1(input: &str) -> usize {
    let grids = input.split("\n\n");
    let mut total = 1;
    for g in grids {
        let mut grid = Grid::from(g.as_bytes());
        let options = grid.solve();
        total *= grid.compute_cost(&options);
    }
    total
}

pub fn part2(input: &str) -> usize {
    let grids = input.split("\n\n");
    let mut total = 1;
    for g in grids {
        let mut grid = Grid::from(g.as_bytes());
        total *= grid.solve_all();
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
";
    const EXAMPLE_FULL: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn standalone_1() {
        let mut grid = Grid::from(EXAMPLE_1.as_bytes());
        let options = grid.solve();
        let cost = grid.compute_cost(&options);
        assert_eq!(cost, 28);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_FULL), 48384);
    }

    #[test]
    fn standalone_2() {
        let mut grid = Grid::from(EXAMPLE_1.as_bytes());
        let cost = grid.solve_all();
        assert_eq!(cost, 21);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_FULL), 21 * 16 * 34);
    }
}
