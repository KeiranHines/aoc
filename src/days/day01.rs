//! https://adventofcode.com/2026/day/1

const MAX_VALUE: usize = 1000;

#[inline(always)]
fn counts(input: &str) -> [u16; MAX_VALUE] {
    let mut counts = [0; MAX_VALUE];
    let mut num = 0;
    let mut in_num = false;
    for &b in input.as_bytes() {
        if b.is_ascii_digit() {
            num = num * 10 + (b - b'0') as usize;
            in_num = true;
        } else if in_num {
            // New line, we have the number, add it.
            counts[num] += 1;
            num = 0;
            in_num = false;
        }
    }
    // At the end of the file, doesn't have a new line at end.
    // Add the last number.
    if in_num {
        counts[num] += 1;
    }
    counts
}

#[inline(always)]
fn insert(best: &mut [(u32, u16); 3], value: u32, count: u16, better: impl Fn(u16, u16) -> bool) {
    // Manually check where this value should go in the best list if anywhere and manually shift the
    // values
    if better(count, best[2].1) {
        if better(count, best[0].1) {
            best[2] = best[1];
            best[1] = best[0];
            best[0] = (value, count);
        } else if better(count, best[1].1) {
            best[2] = best[1];
            best[1] = (value, count);
        } else {
            best[2] = (value, count);
        }
    }
}

// Honorary bash solution
// sort inputs/day01.txt|uniq -c|sort|tail -3|cut -d ' ' -f 8|paste -sd*|bc
pub fn part1(input: &str) -> u32 {
    let mut best = [(0u32, 0u16); 3];
    for (value, &count) in counts(input).iter().enumerate() {
        insert(&mut best, value as u32, count, |a, b| a > b);
    }
    best.iter().map(|&(k, _)| k).product()
}

// Honorary bash solution
// sort inputs/day01.txt|uniq -c|sort|head -3|cut -d ' ' -f 8|paste -sd*|bc
pub fn part2(input: &str) -> u32 {
    let mut best = [(0u32, u16::MAX); 3];
    for (value, &count) in counts(input).iter().enumerate() {
        if count != 0 {
            insert(&mut best, value as u32, count, |a, b| a < b);
        }
    }
    best.iter().map(|&(k, _)| k).product()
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
