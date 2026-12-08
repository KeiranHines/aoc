//! https://adventofcode.com/2026/day/8

//abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
//          ^^^^^^^^^^^                                       vvvvvvvvvvv
//abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
//abcdeacbed
//ccaedebcae
//cdebcaaccd
//ebcdeaccde
//bbedeaccde
//acbedeaccdceacbedeacc

pub fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let (mut data, start, length) = (
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .to_string(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .parse::<u16>()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .parse::<u16>()
            .unwrap(),
    );
    let mut step = 1;
    let min_length: usize = (start + length + 1) as usize;
    while data.len() < min_length {
        let sub: String = data[step - 1..2 * step - 1].chars().rev().collect();
        data.push_str(&sub);
        step += 1;
    }

    data.chars()
        .skip(start as usize - 1)
        .take(length as usize)
        .collect()
}

pub fn part2(input: &str) -> String {
    let mut lines = input.lines();
    let (mut data, mut start, length) = (
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .to_string(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .parse::<u64>()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1
            .parse::<u64>()
            .unwrap(),
    );
    let mut step = 1;
    start += 100000000000000;
    let min_length: usize = (start + length + 1) as usize;
    while data.len() < min_length {
        if step % 100_000 == 0 {
            println!("Length {}/{}", data.len(), start);
        }
        let sub: String = data[step - 1..2 * step - 1].chars().rev().collect();
        data.push_str(&sub);
        // TODO: Stip off head of the string before step, setback the rest.
        step += 1;
    }

    data.chars()
        .skip(start as usize - 1)
        .take(length as usize)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }

    #[test]
    #[ignore]
    fn part2_real() {
        let input = std::fs::read_to_string("inputs/day08.txt").unwrap();
        println!("{}", part2(&input));
    }
}
