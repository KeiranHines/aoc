//! https://adventofcode.com/2026/day/1

use std::collections::HashMap;

pub fn part1(input: &str) -> u32 {
    let freq = input.lines().fold(HashMap::new(), |mut acc, s| {
        let num = s.parse::<u32>().unwrap_or(0);
        *acc.entry(num).or_insert(0) += 1;
        acc
    });
    let mut entties = freq.iter().collect::<Vec<(&u32, &i32)>>();
    entties.sort_unstable_by(|a,b| b.1.cmp(a.1));
    entties.into_iter().take(3).map(|(k , _ )| k).product()
}

pub fn part2(input: &str) -> u32 {
    let freq = input.lines().fold(HashMap::new(), |mut acc, s| {
        let num = s.parse::<u32>().unwrap_or(0);
        *acc.entry(num).or_insert(0) += 1;
        acc
    });
    let mut entties = freq.iter().collect::<Vec<(&u32, &i32)>>();
    entties.sort_unstable_by(|a,b| a.1.cmp(b.1));
    entties.into_iter().take(3).map(|(k , _ )| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
