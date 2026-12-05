//! https://adventofcode.com/2026/day/4

#[inline(always)]
fn min_period(line: &[u8]) -> usize {
    // Split the line into a period of n size i.e.
    // o??v???y gets split into 1 char periods, then 2 etc
    (1..=line.len())
        .find(|&period| {
            (0..period).all(|offset| {
                let mut expected = b'?';
                // Check if the period is valid e.g. split the string into
                // period sized chunks [[o,?],[?,v],[??],[?,y]]
                // then check that each column only contains one char,
                // filtering ? first. period 2 fails for the example
                // [[o,?,?,v,?],[?,?,?,y]] would match, col 0 is only o, col 3
                // is only v col 5 is only y
                line[offset..]
                    .iter()
                    .step_by(period)
                    .filter(|&&c| c != b'?')
                    .all(|&c| {
                        if expected == b'?' {
                            expected = c;
                        }
                        expected == c
                    })
            })
        })
        .unwrap_or(line.len())
}

pub fn part1(input: &str) -> usize {
    input
        .split_ascii_whitespace()
        .fold(0, |acc, line| acc + min_period(line.as_bytes()))
}

pub fn part2(input: &str) -> usize {
    let joined: Vec<u8> = input.bytes().filter(|b| b != &b'\n').collect();
    min_period(&joined)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1("?rv"), 2);
    }

    #[test]
    fn part_real_1() {
        assert_eq!(part1("y??br"), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }
}
