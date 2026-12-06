//! https://adventofcode.com/2026/day/6

use std::collections::{HashSet, VecDeque};

#[derive(Clone)]
struct Light {
    connected: Vec<u16>,
}

impl Light {
    const UNSET: Light = Light { connected: vec![] };
}

// BFS shortest path, or None if path not found
fn shortest_path(lights: &[Light], from: u16, to: u16) -> Option<u64> {
    let mut visited = vec![false; lights.len()];
    let mut queue = VecDeque::new();
    visited[from as usize] = true;
    queue.push_back((from, 0u64));
    while let Some((node, dist)) = queue.pop_front() {
        for &next in &lights[node as usize].connected {
            if next == to {
                return Some(dist + 1);
            }
            if !visited[next as usize] {
                visited[next as usize] = true;
                queue.push_back((next, dist + 1));
            }
        }
    }
    None
}

/// Every grid coordinate exactly `distance` steps (Manhattan distance) from the light
/// `from = (light, x, y)`. Coordinates that would fall outside `u16` are dropped.
fn coords_at_distance(from: (u16, u16, u16), distance: u64) -> Vec<(u16, u16)> {
    let (_, x, y) = from;
    let (x, y, d) = (x as i64, y as i64, distance as i64);
    let in_range = |v: i64| (0..=u16::MAX as i64).contains(&v);
    let mut coords = Vec::new();
    for dx in -d..=d {
        let rem = d - dx.abs();
        let nx = x + dx;
        if !in_range(nx) {
            continue;
        }
        for dy in if rem == 0 { vec![0] } else { vec![-rem, rem] } {
            let ny = y + dy;
            if in_range(ny) {
                coords.push((nx as u16, ny as u16));
            }
        }
    }
    coords
}

pub fn part1(input: &str) -> u16 {
    let mut lights = vec![Light::UNSET; u16::MAX as usize];
    let mut max = 0;
    input.split('\n').for_each(|line| {
        if let Some((start, others)) = line.split_once('-') {
            let start = start.parse::<u16>().unwrap();
            if start > max {
                max = start;
            }
            others
                .split(',')
                .map(|s| s.parse::<u16>().unwrap())
                .for_each(|n| {
                    if n > max {
                        max = n;
                    }
                    if !lights[start as usize].connected.contains(&n) {
                        lights[start as usize].connected.push(n);
                        lights[n as usize].connected.push(start);
                    }
                });
        }
    });

    // Find the middle of the graph?
    let graph = &lights[..=max as usize];
    let mut sums = vec![0u64; max as usize];
    for i in 0..max {
        // Find the distance from this light to all other lights
        let mut sum = 0;
        if graph[i as usize].connected.is_empty() {
            continue;
        }
        for j in 0..=max {
            if j != i {
                if graph[i as usize].connected.contains(&j) {
                    sum += 1;
                } else if let Some(dist) = shortest_path(graph, i, j) {
                    sum += dist;
                }
            }
        }
        sums[i as usize] = sum;
    }
    let mut min_sum = u64::MAX;
    let mut min_i = usize::MAX;
    for (i, sum) in sums.into_iter().enumerate() {
        //lights[i].sum = sum;
        if sum > 0 && sum < min_sum {
            min_sum = sum;
            min_i = i;
        }
    }

    min_i as u16
}

fn common_in_all<T: Eq + std::hash::Hash + Clone>(vecs: &[Vec<T>]) -> Vec<T> {
    let Some((first, rest)) = vecs.split_first() else {
        return Vec::new();
    };

    let mut common: HashSet<T> = first.iter().cloned().collect();

    for v in rest {
        let set: HashSet<T> = v.iter().cloned().collect();
        common.retain(|item| set.contains(item));
    }

    common.into_iter().collect()
}

fn part2_wrapper(input: &str, known: &[(u16, u16, u16); 3], target: u16) -> String {
    // Find distance from known to target as a radius?
    // based on that triangulate where target could be.
    // use co-ords from known to calculate co-ords of target
    let mut lights = vec![Light::UNSET; u16::MAX as usize];
    let mut max = 0;
    input.split('\n').for_each(|line| {
        if let Some((start, others)) = line.split_once('-') {
            let start = start.parse::<u16>().unwrap();
            if start > max {
                max = start;
            }
            others
                .split(',')
                .map(|s| s.parse::<u16>().unwrap())
                .for_each(|n| {
                    if n > max {
                        max = n;
                    }
                    if !lights[start as usize].connected.contains(&n) {
                        lights[start as usize].connected.push(n);
                        lights[n as usize].connected.push(start);
                    }
                });
        }
    });

    // Find the middle of the graph?
    let graph = &lights[..=max as usize];

    // Above was a copy paste of part 1, improve that.
    let mut options: Vec<Vec<(u16, u16)>> = Vec::with_capacity(3);
    for k in known {
        let mut sum_t = 0;
        let t = k.0;
        if let Some(dist) = shortest_path(graph, t as u16, target) {
            sum_t += dist;
        }
        // Dist from known to target is sum_t, find all lights that distance away.
        let opt = coords_at_distance(*k, sum_t);
        options.push(opt);
    }
    let mut sums = vec![0u64; max as usize];
    for i in 0..max {
        // Find the distance from this light to all other lights
        let mut sum = 0;
        if graph[i as usize].connected.is_empty() {
            continue;
        }
        for j in 0..=max {
            if j != i {
                if graph[i as usize].connected.contains(&j) {
                    sum += 1;
                } else if let Some(dist) = shortest_path(graph, i, j) {
                    sum += dist;
                }
            }
        }
        sums[i as usize] = sum;
    }
    let mut min_sum = u64::MAX;
    let mut min_i = usize::MAX;
    for (i, sum) in sums.into_iter().enumerate() {
        //lights[i].sum = sum;
        if sum > 0 && sum < min_sum {
            min_sum = sum;
            min_i = i;
        }
    }

    min_i as u16;
    let common = common_in_all(&options);
    println!("Common: {common:?}");
    format!("{},{}", common[0].0, common[0].1)
}

pub fn part2(input: &str) -> String {
    part2_wrapper(
        input,
        &[
            (1u16, 47u16, 30u16),
            (2u16, 29u16, 59u16),
            (3u16, 56u16, 35u16),
        ],
        2026,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2_wrapper(
                EXAMPLE,
                &[
                    (1u16, 11u16, 20u16),
                    (2u16, 10u16, 22u16),
                    (3u16, 12u16, 20u16)
                ],
                7
            ),
            "12,22"
        );
    }
}
