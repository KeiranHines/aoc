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

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Debug,
};

#[derive(PartialEq, Eq, Clone)]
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

impl Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let form = match self {
            Instruction::At { loc, coord } => format!("{loc} is at {},{}", coord.0, coord.1),
            Instruction::Between { loc, a, b } => format!("{loc} is between {a} and {b}"),
            // Y is -2,+8 from X means that location Y's coordinates can be found by
            Instruction::From { loc, dist, from } => {
                format!("{loc} is {},{} from {from}", dist.0, dist.1)
            }
        };
        write!(f, "{form}")
    }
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

    /// Every location this instruction mentions: its own, then any it refers to.
    fn names(&self) -> Vec<&str> {
        match self {
            Self::At { loc, .. } => vec![loc],
            Self::From { loc, from, .. } => vec![loc, from],
            Self::Between { loc, a, b } => vec![loc, a, b],
        }
    }

    /// Replace every mention of location `old` with `new`.
    fn rename(&mut self, old: &str, new: &str) {
        let fields: Vec<&mut String> = match self {
            Self::At { loc, .. } => vec![loc],
            Self::From { loc, from, .. } => vec![loc, from],
            Self::Between { loc, a, b } => vec![loc, a, b],
        };
        for field in fields {
            if field == old {
                *field = new.to_string();
            }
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
    let next = map.get(target).expect(&format!("Unable to find: {target}"));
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

fn options(key: String, instructions: &[Instruction]) -> Vec<&Instruction> {
    instructions
        .iter()
        .filter(|i| i.loc() == key && matches!(i, Instruction::At { loc: _, coord: _ }))
        .collect()
}

fn solve_what_you_can(instructions: &mut [Instruction]) -> u32 {
    let mut solved = 1;
    let mut total_solved = 0;
    while solved > 0 {
        solved = 0;
        for i in 0..instructions.len() {
            // Build the replacement while only borrowing `instructions` immutably...
            let replacement = match &instructions[i] {
                Instruction::From { loc, dist, from } => {
                    let opts = options(from.clone(), instructions);
                    if opts.len() == 1 {
                        if let Instruction::At { loc: _, coord } = opts[0] {
                            Some(Instruction::At {
                                loc: loc.clone(),
                                coord: (coord.0 + dist.0, coord.1 + dist.1),
                            })
                        } else {
                            // Unreachable, filter in options covers this
                            None
                        }
                    } else {
                        None
                    }
                }
                Instruction::Between { loc, a, b } => {
                    let a_opts = options(a.clone(), instructions);
                    let b_opts = options(b.clone(), instructions);
                    if a_opts.len() == 1 && b_opts.len() == 1 {
                        if let Instruction::At { coord: a_coord, .. } = a_opts[0]
                            && let Instruction::At { coord: b_coord, .. } = b_opts[0]
                        {
                            Some(Instruction::At {
                                loc: loc.clone(),
                                coord: ((a_coord.0 + b_coord.0) / 2, (a_coord.1 + b_coord.1) / 2),
                            })
                        } else {
                            // Unreachable, filter in options covers this
                            None
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            };
            // ...then that borrow has ended, so we can write back.
            if let Some(r) = replacement {
                instructions[i] = r;
                solved += 1;
                total_solved += 1;
            }
        }
    }
    total_solved
}

fn connected(target: &Instruction, instructions: &[Instruction]) -> Vec<Instruction> {
    let mut connected: Vec<Instruction> = Vec::new();
    let mut queue: VecDeque<&str> = target.names().into();
    let mut seen_names: HashSet<&str> = queue.iter().copied().collect();
    let mut taken = vec![false; instructions.len()];

    while let Some(name) = queue.pop_front() {
        for (idx, inst) in instructions.iter().enumerate() {
            if taken[idx] || !inst.names().contains(&name) {
                continue;
            }
            taken[idx] = true;
            for n in inst.names() {
                if seen_names.insert(n) {
                    queue.push_back(n);
                }
            }
            connected.push(inst.clone());
        }
    }

    connected
}

fn reverse_solve_what_you_can(instructions: &mut [Instruction]) -> u32 {
    // For instructions e.g. `BPTGR is -122,-134 from DH` and `BPTGR is at 11868,12752` solve
    // the first for DH, do that for all instructions, until no more can be solved

    // Only solve for a location that has no `At` yet
    let mut solved = 1;
    let mut total_solved = 0;
    while solved > 0 {
        solved = 0;
        for i in 0..instructions.len() {
            // Build the replacement while only borrowing `instructions` immutably...
            let replacement = match &instructions[i] {
                Instruction::From { loc, dist, from } => {
                    // loc = from + dist  =>  from = loc - dist
                    let loc_opts = options(loc.clone(), instructions);
                    let from_opts = options(from.clone(), instructions);
                    if loc_opts.len() == 1 && from_opts.is_empty() {
                        if let Instruction::At { loc: _, coord } = loc_opts[0] {
                            Some(Instruction::At {
                                loc: from.clone(),
                                coord: (coord.0 - dist.0, coord.1 - dist.1),
                            })
                        } else {
                            // Unreachable, filter in options covers this
                            None
                        }
                    } else {
                        None
                    }
                }
                Instruction::Between { loc, a, b } => {
                    // loc = (a + b) / 2  =>  b = 2 * loc - a  (and likewise for a)
                    let loc_opts = options(loc.clone(), instructions);
                    let a_opts = options(a.clone(), instructions);
                    let b_opts = options(b.clone(), instructions);
                    if loc_opts.len() == 1 && (a_opts.len() == 1) != (b_opts.len() == 1) {
                        // Exactly one of a/b is known: solve for the other.
                        let (known_opts, unknown_opts, unknown) = if a_opts.len() == 1 {
                            (&a_opts, &b_opts, b)
                        } else {
                            (&b_opts, &a_opts, a)
                        };
                        if unknown_opts.is_empty()
                            && let Instruction::At {
                                coord: loc_coord, ..
                            } = loc_opts[0]
                            && let Instruction::At {
                                coord: known_coord, ..
                            } = known_opts[0]
                        {
                            Some(Instruction::At {
                                loc: unknown.clone(),
                                coord: (
                                    2 * loc_coord.0 - known_coord.0,
                                    2 * loc_coord.1 - known_coord.1,
                                ),
                            })
                        } else {
                            // The unknown side already has more than one `At` option
                            None
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            };
            // ...then that borrow has ended, so we can write back.
            if let Some(r) = replacement {
                instructions[i] = r;
                solved += 1;
                total_solved += 1;
            }
        }
    }
    total_solved
}
fn remove_aliases(instructions: &mut [Instruction]) -> u32 {
    // Some rules exist such as BBSWG is 160,-179 from JQFS, BBSWG is 160,-179 from N. This
    // implies JQFD and N are the same point, pick one to keep. update loc references to the
    // other to point to the one we are keeping.
    // do this for all instructions.
    //
    // Also handles two locations with the same definition, e.g. HK is -16,259 from JF and
    // DKHW is -16,259 from JF: HK and DKHW are the same point.
    let mut total_removed = 0;

    while let Some((keep, drop)) = find_alias(instructions) {
        for inst in instructions.iter_mut() {
            inst.rename(&drop, &keep);
        }
        total_removed += 1;
    }

    total_removed
}

/// Two instructions say the same thing about where their `loc` is.
/// `At`s are ignored: those locations are already known.
fn same_definition(x: &Instruction, y: &Instruction) -> bool {
    match (x, y) {
        (
            Instruction::From {
                dist: d1, from: f1, ..
            },
            Instruction::From {
                dist: d2, from: f2, ..
            },
        ) => d1 == d2 && f1 == f2,
        (Instruction::Between { a: a1, b: b1, .. }, Instruction::Between { a: a2, b: b2, .. }) => {
            (a1 == a2 && b1 == b2) || (a1 == b2 && b1 == a2)
        }
        _ => false,
    }
}

/// Find one pair of names that must be the same point, as (keep, drop).
fn find_alias(instructions: &[Instruction]) -> Option<(String, String)> {
    for (i, x) in instructions.iter().enumerate() {
        for y in &instructions[i + 1..] {
            let pair = if x.loc() != y.loc() && same_definition(x, y) {
                // HK is -16,259 from JF, DKHW is -16,259 from JF => HK == DKHW
                Some((x.loc(), y.loc()))
            } else if let (
                Instruction::From {
                    loc: l1,
                    dist: d1,
                    from: f1,
                },
                Instruction::From {
                    loc: l2,
                    dist: d2,
                    from: f2,
                },
            ) = (x, y)
                && l1 == l2
                && d1 == d2
                && f1 != f2
            {
                // BBSWG is 160,-179 from JQFS, BBSWG is 160,-179 from N => JQFS == N
                Some((f1.as_str(), f2.as_str()))
            } else {
                None
            };

            if let Some((keep, drop)) = pair {
                // If both are already known, merging them would only leave two `At`s
                // for the same name, which stops `options` finding a unique answer.
                if !options(keep.to_string(), instructions).is_empty()
                    && !options(drop.to_string(), instructions).is_empty()
                {
                    continue;
                }
                return Some((keep.to_string(), drop.to_string()));
            }
        }
    }
    None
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

pub fn part2(input: &str) -> String {
    let instructions: Vec<Instruction> =
        input.lines().map(|line| Instruction::from(line)).collect();
    let x = instructions.iter().find(|i| i.loc() == "X").unwrap();
    let mut connected = connected(x, &instructions);
    let (i, _) = connected
        .iter()
        .enumerate()
        .find(|(_, ins)| ins.loc() == "X")
        .unwrap();

    let mut loops = 0;
    loop {
        loops += 1;
        let s = solve_what_you_can(&mut connected);
        let r = reverse_solve_what_you_can(&mut connected);
        let a = remove_aliases(&mut connected);
        if let Instruction::At { loc: _, coord } = connected[i] {
            return format!("{},{}", coord.0, coord.1);
        }
        if s == 0 && r == 0 && a == 0 {
            println!("Loops: {loops}, Connected: {connected:#?}");
            break;
        }
    }
    "".to_string()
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
    fn connected_example() {
        let instructions: Vec<Instruction> = EXAMPLE.lines().map(Instruction::from).collect();
        let group = connected(
            &Instruction::from("SHOVEL is between F and C"),
            &instructions,
        );
        let mut locs: Vec<&str> = group.iter().map(|i| i.loc()).collect();
        locs.sort();
        // G and H are not linked to anything else, so they are left out.
        assert_eq!(locs, ["A", "B", "C", "D", "E", "F", "SHOVEL"]);
    }

    #[test]
    fn remove_aliases_example() {
        let mut instructions: Vec<Instruction> = "\
HK is -16,259 from JF
DKHW is -16,259 from JF
Z is between DKHW and Q
BBSWG is 160,-179 from JQFS
BBSWG is 160,-179 from N
M is between N and P"
            .lines()
            .map(Instruction::from)
            .collect();
        assert_eq!(remove_aliases(&mut instructions), 2);
        assert_eq!(instructions[2], Instruction::from("Z is between HK and Q"));
        assert_eq!(
            instructions[5],
            Instruction::from("M is between JQFS and P")
        );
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

    #[test]
    #[ignore]
    fn part2_real() {
        let input = std::fs::read_to_string("inputs/day07.txt").unwrap();
        println!("{}", part2(&input));
    }
}
