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
    // Technically correct solution asssuming you have atleast
    // one of each char in the input.
    // -5 one for each transition r->v
    //input.trim().len()*6-4
    let mut o = false;
    let mut y = false;
    let mut g = false;
    let mut b = false;
    let mut t = 0;
    input.trim_end().as_bytes().iter().for_each(|c| {
        t += 6;
        match c {
            b'o' => o = true,
            b'y' => y = true,
            b'g' => g = true,
            b'b' => b = true,
            _ => {}
        };
    });
    t -= if o { 1 } else { 2 };
    t -= if y { 1 } else { 2 };
    t -= if g { 1 } else { 2 };
    t -= if b { 1 } else { 2 };
    t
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
