//! https://adventofcode.com/2026/day/7

// X is at 123,456 means that location X is at coordinates 123,456.
//
// Y is -2,+8 from X means that location Y's coordinates can be found by
// starting at location X and then going -2,+8 from there.
// (So, if X were at 123,456, then Y would be at 121,464.)
//
// Z is between X and Y means that location Z is exactly halfway between
// locations X and Y. (So, if X were at 123,456 and Y were at 121,464,
// then Z would be at 122,460.)

use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At {
        loc: String,
        // TODO: May need to be i32 or i64, assuming 0,0 is min
        coord: (i32, i32),
    },
    From {
        loc: String,
        dist: (i32, i32),
        from: String,
    },
    Between {
        loc: String,
        a: String,
        b: String,
    },
}

impl Instruction {
    fn loc(&self) -> &str {
        match self {
            Self::At { loc, coord: _ } => &loc,
            Self::From {
                loc,
                dist: _,
                from: _,
            } => loc,
            Self::Between { loc, a: _, b: _ } => loc,
        }
    }

    fn from(input: &str) -> Self {
        let parts = input.split(" ").collect::<Vec<_>>();
        match parts.len() {
            4 => {
                // at
                let (x, y) = parts[3].split_once(",").unwrap();
                Self::At {
                    loc: parts[0].to_string(),

                    coord: (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()),
                }
            }
            5 => {
                // Y is -2,+8 from X means that location Y's coordinates can be found by
                // from
                let (x, y) = parts[2].split_once(",").unwrap();
                Self::From {
                    loc: parts[0].to_string(),
                    dist: (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()),
                    from: parts[4].to_string(),
                }
            }
            6 => {
                // between
                // Z is between X and Y means that location Z is exactly halfway between
                Self::Between {
                    loc: parts[0].to_string(),
                    a: parts[3].to_string(),
                    b: parts[5].to_string(),
                }
            }
            _ => unreachable!("Got length of {} for {input}", parts.len()),
        }
    }
}

fn solve(target: &str, map: &HashMap<String, Instruction>) -> (i32, i32) {
    let next = map.get(target).unwrap();
    match next {
        Instruction::At { loc: _, coord } => *coord,
        Instruction::From { loc: _, dist, from } => {
            let (x, y) = solve(from, map);
            (x + dist.0, y + dist.1)
        }
        Instruction::Between { loc: _, a, b } => {
            let (x1, y1) = solve(a, map);
            let (x2, y2) = solve(b, map);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

pub fn part1(input: &str) -> String {
    // Find SHOVEL Instruction,
    // Figure out What its dependencies are.
    // Keep going down that tree until dependencies resolve to an At instruction
    // resolve back up the tree determining the At location of each until shovel resolves to At

    // All instructions as raw, find a starting point and solve
    let mut instructions: HashMap<String, Instruction> = input
        .lines()
        .filter_map(|line| {
            let i = Instruction::from(line);
            Some((i.loc().to_string(), i))
        })
        .collect();
    let loc = solve("SHOVEL", &mut instructions);
    format!("{},{}", loc.0, loc.1)
}

pub fn part2(_input: &str) -> crate::Unsolved {
    crate::Unsolved
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parsing_at() {
        assert_eq!(
            Instruction::from("A is at 10606,13707"),
            Instruction::At {
                loc: "A".to_string(),
                coord: (10606, 13707)
            }
        )
    }

    #[test]
    fn parsing_from() {
        assert_eq!(
            Instruction::from("C is -91,+60 from D"),
            Instruction::From {
                loc: "C".to_string(),
                dist: (-91, 60),
                from: "D".to_string()
            }
        )
    }

    #[test]
    fn parsing_between() {
        assert_eq!(
            Instruction::from("D is between E and B"),
            Instruction::Between {
                loc: "D".to_string(),
                a: "E".to_string(),
                b: "B".to_string()
            }
        )
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "10185,13797");
    }

    #[test]
    #[ignore = "add the example and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "");
    }
}
