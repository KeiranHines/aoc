//! https://adventofcode.com/2026/day/6

use std::collections::VecDeque;

struct Graph {
    adj: Vec<Vec<u16>>,
}

impl Graph {
    fn len(&self) -> usize {
        self.adj.len()
    }

    fn neighbours(&self, i: u16) -> &[u16] {
        &self.adj[i as usize]
    }
}

// Parse the input, get back the graph amd the highest ID
fn parse_graph(input: &str) -> (Graph, u16) {
    let mut edges: Vec<(u16, u16)> = Vec::new();
    let mut max = 0;
    for line in input.split('\n') {
        if let Some((start, others)) = line.split_once('-') {
            let start = start.parse::<u16>().unwrap();
            max = max.max(start);
            for n in others.split(',') {
                let n = n.parse::<u16>().unwrap();
                max = max.max(n);
                // Normalise so a-b and b-a dedup to the same edge.
                edges.push((start.min(n), start.max(n)));
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();

    let mut adj = vec![Vec::new(); max as usize + 1];
    for &(a, b) in &edges {
        adj[a as usize].push(b);
        adj[b as usize].push(a);
    }
    (Graph { adj }, max)
}

// BFS shortest path, or None if path not found
fn shortest_path(graph: &Graph, from: u16, to: u16) -> Option<u64> {
    let mut visited = vec![false; graph.len()];
    let mut queue = VecDeque::new();
    visited[from as usize] = true;
    queue.push_back((from, 0u64));
    while let Some((node, dist)) = queue.pop_front() {
        for &next in graph.neighbours(node) {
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

fn distance_sum(graph: &Graph, from: u16, dist: &mut [u32], queue: &mut Vec<u16>) -> u64 {
    dist.fill(u32::MAX);
    queue.clear();
    dist[from as usize] = 0;
    queue.push(from);
    let mut sum = 0u64;
    let mut head = 0;
    while let Some(&node) = queue.get(head) {
        head += 1;
        let d = dist[node as usize] + 1;
        for &next in graph.neighbours(node) {
            if dist[next as usize] == u32::MAX {
                dist[next as usize] = d;
                sum += d as u64;
                queue.push(next);
            }
        }
    }
    sum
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
    let (graph, max) = parse_graph(input);
    let graph = &graph;

    // Find the middle of the graph?
    let mut sums = vec![0u64; max as usize + 1];
    let mut dist = vec![u32::MAX; graph.len()];
    let mut queue = Vec::with_capacity(graph.len());
    // For each light first the distance to all other lights.
    for i in 0..max {
        if graph.neighbours(i).is_empty() {
            continue;
        }
        sums[i as usize] = distance_sum(graph, i, &mut dist, &mut queue);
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

/*fn common_in_all<T: Eq + std::hash::Hash + Clone>(vecs: &[Vec<T>]) -> Vec<T> {
    let Some((first, rest)) = vecs.split_first() else {
        return Vec::new();
    };

    let mut common: HashSet<T> = first.iter().cloned().collect();

    for v in rest {
        let set: HashSet<T> = v.iter().cloned().collect();
        common.retain(|item| set.contains(item));
    }

    common.into_iter().collect()
}*/

fn manhattan(a: (u16, u16), b: (u16, u16)) -> u16 {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}
/// Every square light `id` could be on, given the lights whose positions are known.
/// `dists[i]` holds the graph distance from `known[i]` to every light.
/// Builds the diamond around the first known light that can reach `id`, then keeps only the
/// squares that are the right Manhattan distance from every other known light. This is the
/// same as intersecting all the diamonds, without building each one.
fn candidates(dists: &[Vec<u32>], known: &[(u16, u16, u16)], id: u16) -> Vec<(u16, u16)> {
    let reachable = || {
        known
            .iter()
            .zip(dists)
            .map(move |(k, d)| (k, d[id as usize]))
            .filter(|&(_, d)| d != u32::MAX)
    };
    let Some((first, first_dist)) = reachable().next() else {
        return Vec::new();
    };
    let mut opts = coords_at_distance(*first, first_dist as u64);
    for (k, d) in reachable().skip(1) {
        opts.retain(|&c| manhattan(c, (k.1, k.2)) as u32 == d);
        if opts.is_empty() {
            break;
        }
    }
    opts
}

fn part2_wrapper(input: &str, known: &[(u16, u16, u16); 3], target: u16) -> String {
    // Find distance from known to target as a radius?
    // based on that triangulate where target could be.
    // use co-ords from known to calculate co-ords of target
    //println!("Known start: {known:?}");
    let (graph, max) = parse_graph(input);
    let graph = &graph;

    let mut options: Vec<Vec<(u16, u16)>> = Vec::with_capacity(3);
    for k in known {
        let t = k.0;
        if let Some(dist) = shortest_path(graph, t as u16, target) {
            // Dist from known to target, find all lights that distance away.
            let opt = coords_at_distance(*k, dist);
            options.push(opt);
        }
    }

    // Options at this point is all the points that are possible from each known to the target.
    // find all common ones to reduce the possible options
    //let mut options = common_in_all(&options);
    //println!("Options from known ({}): {options:?}", options.len());

    // Finding centre.
    /*let mut sums = vec![0u64; max as usize + 1];
    let mut dist = vec![u32::MAX; graph.len()];
    let mut queue = Vec::with_capacity(graph.len());
    for i in 0..max {
        if graph.neighbours(i).is_empty() {
            continue;
        }
        sums[i as usize] = distance_sum(graph, i, &mut dist, &mut queue);
    }
    let mut min_sum = u64::MAX;
    let mut centre = usize::MAX;
    for (i, sum) in sums.into_iter().enumerate() {
        if sum > 0 && sum < min_sum {
            min_sum = sum;
            centre = i;
        }
    }
    let mut centres: Vec<Vec<(u16, u16)>> = Vec::with_capacity(3);
    for k in known {
        let t = k.0;
        if let Some(dist) = shortest_path(graph, t as u16, centre as u16) {
            // Dist from known to target, find all lights that distance away.
            let opt = coords_at_distance(*k, dist);
            centres.push(opt);
        }
    }

    let centres = common_in_all(&centres);

    println!("Centres ({}): {centres:?}", centres.len());
    // TOO Many centres, can I get a better 4th point

    let centre_t_x = (known[0].1 + known[1].1 + known[2].1) / 3;
    let centre_t_y = (known[0].2 + known[1].2 + known[2].2) / 3;
    println!("Known {known:?}");
    println!("Centre of triangle of known is: {centre_t_x}, {centre_t_y}");

    // This is the wrong centre, but checking the possible centre points from the target to the
    // known centre ID seems like too many options (19)*/
    //let centre_point = (1657 as u16, 0u16, 0u16);

    // Centre didn't work, trying using neighbours to narrow down

    /*for n in graph.neighbours(target) {
        // Find neighbours of the target and try to make sure they are
        // in range as well.
        let mut around: Vec<Vec<(u16, u16)>> = Vec::with_capacity(known.len());
        for k in known {
            if let Some(dist) = shortest_path(graph, k.0, *n) {
                around.push(coords_at_distance(*k, dist));
            }
        }
        let cands_n = common_in_all(&around);
        // Keep only target squares that have a square for `n` right next to them.
        options.retain(|&t| cands_n.iter().any(|&c| manhattan(t, c) == 1));
        if options.len() == 1 {
            return format!("{},{}", options[0].0, options[0].1);
        }
    }

    println!("Options after neighbours ({}): {options:?}", options.len());
    */

    // Neighbours did nothing useful. Attempt to find any point we can narrow to one point. Test
    // input did this perfectly with the known so surely there is another point
    // Copy original known to a vec to be able to add to it.
    let mut all_known: Vec<(u16, u16, u16)> = known.to_vec();
    // Mark off points we've seen to lookup
    let mut is_known = vec![false; graph.len()];
    let mut queue = Vec::with_capacity(graph.len());
    let mut dists: Vec<Vec<u32>> = Vec::with_capacity(graph.len());
    for k in &all_known {
        is_known[k.0 as usize] = true;
        let mut d = vec![u32::MAX; graph.len()];
        distance_sum(graph, k.0, &mut d, &mut queue);
        dists.push(d);
    }

    loop {
        let target_opts = candidates(&dists, &all_known, target);
        // Found an answer, stop here.
        if target_opts.len() == 1 {
            return format!("{},{}", target_opts[0].0, target_opts[0].1);
        }

        // No answer found. Find another candidate that has a single point
        let mut placed = Vec::new();
        for id in 0..=max {
            if graph.neighbours(id).is_empty() || is_known[id as usize] {
                continue;
            }
            let opts = candidates(&dists, &all_known, id);
            if opts.len() == 1 {
                placed.push((id, opts[0].0, opts[0].1));
            }
        }
        if placed.is_empty() {
            // Couldn't find any points to use, either my code is bad or the solution
            // does not exist
            break;
        }

        // Update known at the end once placed found all possible candidates so we don't
        // create bad placements by messing with the list in place
        for p in placed {
            is_known[p.0 as usize] = true;
            let mut d = vec![u32::MAX; graph.len()];
            distance_sum(graph, p.0, &mut d, &mut queue);
            dists.push(d);
            all_known.push(p);
        }
    }
    "".to_string()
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
