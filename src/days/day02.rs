//! https://adventofcode.com/2026/day/2

pub fn part1(input: &str) -> u64 {
    let mut loc = b'r';
    let mut count = 0;

    input.bytes().for_each(|c| {
        count += match loc {
            b'r' => match c {
                b'r' => 6,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => 0,
            },
            b'o' => match c {
                b'r' => 5,
                b'o' => 6,
                b'y' => 1,
                b'g' => 2,
                b'b' => 3,
                b'v' => 4,
                _ => 0,
            },

            b'y' => match c {
                b'r' => 4,
                b'o' => 5,
                b'y' => 6,
                b'g' => 1,
                b'b' => 2,
                b'v' => 3,
                _ => 0,
            },

            b'g' => match c {
                b'r' => 3,
                b'o' => 4,
                b'y' => 5,
                b'g' => 6,
                b'b' => 1,
                b'v' => 2,
                _ => 0,
            },

            b'b' => match c {
                b'r' => 2,
                b'o' => 3,
                b'y' => 4,
                b'g' => 5,
                b'b' => 6,
                b'v' => 1,
                _ => 0,
            },

            b'v' => match c {
                b'r' => 1,
                b'o' => 2,
                b'y' => 3,
                b'g' => 4,
                b'b' => 5,
                b'v' => 6,
                _ => 0,
            },

            _ => 0,
        };
        loc = c;
    });

    count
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
    let mut v = false;
    let mut t = 0;
    input.trim().bytes().for_each(|c| {
        t += 6;
        match c {
            b'o' => o = true,
            b'y' => y = true,
            b'g' => g = true,
            b'b' => b = true,
            b'v' => v = true,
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
