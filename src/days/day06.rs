//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, VecDeque};

#[derive(Clone)]
struct Light {
    connected: Vec<u16>,
}

impl Light {
    const UNSET: Light = Light { connected: vec![] };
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
        println!("")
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

pub fn part2(_input: &str) -> crate::Unsolved {
    crate::Unsolved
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
    #[ignore = "add the example and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
