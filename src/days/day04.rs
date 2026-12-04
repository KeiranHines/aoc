//! https://adventofcode.com/2026/day/4

pub fn part1(input: &str) -> u64 {
    input.lines().fold(0, |acc, line| {
        let count = 0;
        let chars = line.as_bytes();
        // Get all substrings from length 1 up to full lengh
        for i in 1..line.len() {
            let mut found = true;
            let seq = &chars[0..i];
            //TODO: For the ?'s in seq, replace them with all possible chars and check if one works.

            //println!("testing: {line} for {seq:?}");
            for (j, c) in chars.iter().enumerate() {
                // Work out which char of seq this should be
                let k = if j == 0 {0} else {j % i}; 
                //println!("i is {i} j is {j} k is {k}");
                let s = seq[k]; 
                // TODO: Push this up to the other todo
                let to_check: Vec<_> = if s == b'?' {
                    vec![b'r',b'o',b'y',b'g',b'b',b'v']
                } else {vec![s]};
                let mut f = false; 
                for t in to_check {
                    if t == *c || *c == b'?' {
                        f = true;
                    }
                    /*if t != *c && *c != b'?' {
                        f = false;
                        // This one didn't make, go to the next one 
                    }*/
                }
                if !f {
                    found = false;
                    break;
                }
            }
            if found {
                // Iterated all the string, if found is still true we are good
                let result = std::str::from_utf8(&seq).expect("Invalid UTF-8");
                println!("Found {result} for {line} {}", result.len());
                return acc + seq.len() as u64;
            }
        }
        println!("Failed to find: {line}");
        acc + count
    })
}

pub fn part2(_input: &str) -> crate::Unsolved {
    crate::Unsolved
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

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1("?rv"),2);
    }

    #[test]
    #[ignore = "add the example and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
