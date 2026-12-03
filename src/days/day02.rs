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
    // Example doesn't start at r 
    let mut wraps = (s[0] == b'r') as usize;
    wraps += s
        .windows(2)
        .filter(|w| RANK[w[0] as usize] >= RANK[w[1] as usize])
        .count();
    RANK[*s.last().unwrap() as usize] as usize + 6 * wraps
}

pub fn part2(input: &str) -> usize {
    let s = input.trim_end().as_bytes();
    let last = s
        .iter()
        .map(|&c| RANK[c as usize])
        .filter(|&r| r > 0)
        .min()
        .unwrap_or(6) as usize;
    6 * (s.len() - 1) + last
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
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    
}
