//! https://adventofcode.com/2026/day/2

// Not a Hash Map :judgement_duck
const RANK: [u8; 256] = {
    let mut t = [0u8; 256];
    t[b'r' as usize] = 0;
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t
};

pub fn part1(input: &str) -> usize {
    let s = input.trim_end().as_bytes();
    let mut wraps = 0;
    wraps += s
        .windows(2)
        .filter(|w| RANK[w[0] as usize] > RANK[w[1] as usize])
        .count();
    // Always start at r so final will be the last value + 6 time we wrap
    RANK[*s.last().unwrap() as usize] as usize + 6 * wraps
}

pub fn part2(input: &str) -> usize {
    let s = input.trim_end().as_bytes();
    let missing = [b'o', b'y', b'g', b'b', b'v']
        .iter()
        .filter(|c| !s.contains(c))
        .count();
    6 * s.len() - 4 - missing
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "roygbv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 11);
    }

    #[test]
    #[ignore = "add the example and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
