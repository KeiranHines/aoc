//! https://adventofcode.com/2026/day/11

use std::ops::{Add, Sub};

fn parse_chunk(input: &str, acc: i64) -> i64 {
    let a = match input.parse::<i64>() {
        Ok(n) => n,
        Err(_) => {
            if input == "acc" {
                acc
            } else {
                unreachable!("Could not parse: {input}");
            }
        }
    };
    a
}

pub fn part1(input: &str) -> i64 {
    input.lines().fold(2026, |acc, inst| {
        let (_, cmd) = inst.split_once(" = ").unwrap();
        let parts = cmd.split(" ").collect::<Vec<_>>();
        if parts.len() > 3 {
            //acc = acc + 96226502858610 if acc < -25513415229599
            let a = parse_chunk(parts[0], acc);
            let b = parse_chunk(parts[2], acc);
            let l = parse_chunk(parts[4], acc);
            let r = parse_chunk(parts[6], acc);
            let op = if parts[5] == ">" { l.gt(&r) } else { l.lt(&r) };
            if op {
                if parts[1] == "+" { a.add(b) } else { a.sub(b) }
            } else {
                acc
            }
        } else {
            let a = parse_chunk(parts[0], acc);
            let b = parse_chunk(parts[2], acc);
            if parts[1] == "+" { a.add(b) } else { a.sub(b) }
        }
    })
}

/// Undo `a op b` (one side being `acc`) for every value in `lo..=hi`.
fn invert_chunk(parts: &[&str], (lo, hi): (i64, i64)) -> (i64, i64) {
    match (parts[0], parts[1], parts[2]) {
        ("acc", "+", b) => (lo - parse_chunk(b, 0), hi - parse_chunk(b, 0)),
        ("acc", _, b) => (lo + parse_chunk(b, 0), hi + parse_chunk(b, 0)),
        (a, "+", _) => (lo - parse_chunk(a, 0), hi - parse_chunk(a, 0)),
        (a, _, _) => (parse_chunk(a, 0) - hi, parse_chunk(a, 0) - lo),
    }
}

fn intersect((lo, hi): (i64, i64), (l, r): (i64, i64)) -> Option<(i64, i64)> {
    let (lo, hi) = (lo.max(l), hi.min(r));
    if lo <= hi { Some((lo, hi)) } else { None }
}

pub fn part2(input: &str) -> u64 {
    // Work backwards from 2026, invert the commands and keep track of which ranges still work
    let ranges = input.lines().rev().fold(vec![(2026, 2026)], |acc, inst| {
        //println!("ACC is now: {acc:?}");
        let (_, cmd) = inst.split_once(" = ").unwrap();
        let parts = cmd.split(" ").collect::<Vec<_>>();
        let mut prev = if parts.len() > 3 {
            let r = parse_chunk(parts[6], 0);
            let (taken, skipped) = if parts[5] == ">" {
                ((r + 1, i64::MAX), (i64::MIN, r))
            } else {
                ((i64::MIN, r - 1), (r, i64::MAX))
            };
            let mut found = Vec::new();
            for &range in &acc {
                // The condition was true: the command ran, so undo it.
                if let Some(r) = intersect(invert_chunk(&parts, range), taken) {
                    found.push(r);
                }
                // The condition was false: acc passed through unchanged.
                if let Some(r) = intersect(range, skipped) {
                    found.push(r);
                }
            }
            found
        } else {
            acc.iter()
                .map(|&range| invert_chunk(&parts, range))
                .collect::<Vec<_>>()
        };
        // Merge overlapping ranges so no starting seed is counted twice.
        prev.sort_unstable();
        prev.into_iter().fold(Vec::new(), |mut merged, (lo, hi)| {
            match merged.last_mut() {
                Some((_, end)) if lo <= end.saturating_add(1) => *end = (*end).max(hi),
                _ => merged.push((lo, hi)),
            }
            merged
        })
    });
    //println!("Final ranges: {:?}", ranges.len());
    ranges.iter().map(|(lo, hi)| (hi - lo + 1) as u64).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
