//! https://adventofcode.com/2026/day/2

pub fn part1(input: &str) -> u64 {
    let mut loc = 'r';
    let mut count = 0;

    input.chars().for_each(|c| {
        let add = match loc {
            'r' => match c {
                'r' => 6,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => 0,
            },
            'o' => match c {
                'r' => 5,
                'o' => 6,
                'y' => 1,
                'g' => 2,
                'b' => 3,
                'v' => 4,
                _ => 0,
            },

            'y' => match c {
                'r' => 4,
                'o' => 5,
                'y' => 6,
                'g' => 1,
                'b' => 2,
                'v' => 3,
                _ => 0,
            },

            'g' => match c {
                'r' => 3,
                'o' => 4,
                'y' => 5,
                'g' => 6,
                'b' => 1,
                'v' => 2,
                _ => 0,
            },

            'b' => match c {
                'r' => 2,
                'o' => 3,
                'y' => 4,
                'g' => 5,
                'b' => 6,
                'v' => 1,
                _ => 0,
            },

            'v' => match c {
                'r' => 1,
                'o' => 2,
                'y' => 3,
                'g' => 4,
                'b' => 5,
                'v' => 6,
                _ => 0,
            },

            _ => 0,
        };
        count += add;
        loc = c;
    });

    count
}

pub fn part2(input: &str) -> usize {
    // Technically correct solution asssuming you have atleast
    // one of each char in the input.
    // -5 one for each transition r->v
    //input.trim().len()*6-4
    let mut r = 0;
    let mut o = 0;
    let mut y = 0;
    let mut g = 0;
    let mut b = 0;
    let mut v = 0;
    input.bytes().for_each(|c| {
        match c {
            b'r' => r += 6,
            b'o' => o += 6,
            b'y' => y += 6,
            b'g' => g += 6,
            b'b' => b += 6,
            b'v' => v += 6,
            _ => {}
        };
    });
    let mut t = r + o + y + g + b + v;
    t -= if o > 0 { 1 } else { 2 };
    t -= if y > 0 { 1 } else { 2 };
    t -= if g > 0 { 1 } else { 2 };
    t -= if b > 0 { 1 } else { 2 };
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
