//! https://adventofcode.com/2026/day/5

// [A]      Append A to value, if value is 0 value = A
// [*A]     Mutiply current value by A
// [/A]     Divide round down by A
// [A->B]   Replace all instances of A with B
// [oct]    Replace digits with octs representation 123->173
// [bksp]   Remove right most digit if last digit becomes 0

use std::collections::{HashSet, VecDeque};

use itertools::Itertools;

#[derive(Debug, Clone)]
enum Button {
    Append { val: u8 },
    Multiply { val: u8 },
    Divide { val: u8 },
    Replace { a: u8, b: u8 },
    Oct,
    Bksp,
}

impl Button {
    fn from(input: &str) -> Self {
        match input.len() {
            3 => {
                let val = input.chars().nth(1).unwrap().to_digit(10).unwrap() as u8;
                Button::Append { val }
            }
            4 => {
                let val = input.chars().nth(2).unwrap().to_digit(10).unwrap() as u8;
                match input.chars().nth(1).unwrap() {
                    '*' => Button::Multiply { val },
                    '/' => Button::Divide { val },
                    _ => unreachable!("Tried to parse {input}"),
                }
            }
            5 => Button::Oct,
            6 => {
                //1->9 or bksp
                if input == "[bksp]" {
                    Button::Bksp
                } else {
                    let a = input.chars().nth(1).unwrap().to_digit(10).unwrap() as u8;
                    let b = input.chars().nth(4).unwrap().to_digit(10).unwrap() as u8;
                    Button::Replace { a, b }
                }
            }
            _ => unreachable!("Input {input} was of length {}", input.len()),
        }
    }
}

#[derive(Debug)]
struct Microwave {
    state: Vec<u8>,
    limit: usize,
}

impl Microwave {
    fn new() -> Self {
        Microwave {
            state: vec![],
            limit: 4,
        }
    }

    fn time(&self) -> u64 {
        self.state.iter().join("").parse().unwrap_or(0)
    }
    fn num_to_state(&mut self, n: u64) {
        if n == 0 {
            self.state = vec![];
        } else {
            let next: Vec<u8> = n
                .to_string()
                .chars()
                .map(|c| c.to_digit(10).unwrap() as u8)
                .collect();
            if next.len() <= self.limit {
                self.state = next
            }
        }
    }
    fn compute(&mut self, button: &Button) {
        match button {
            Button::Append { val } => {
                if self.state.len() < self.limit {
                    self.state.push(*val)
                }
            }
            Button::Multiply { val } => {
                let n = self.state.iter().join("").parse::<u64>().unwrap_or(0) * (*val) as u64;
                self.num_to_state(n);
            }
            Button::Divide { val } => {
                let n = self.state.iter().join("").parse::<u64>().unwrap_or(0) / *val as u64;
                self.num_to_state(n);
            }
            Button::Replace { a, b } => {
                if self.state.is_empty() && *a == 0 {
                    self.state = vec![*b];
                } else {
                    let n = self
                        .state
                        .iter()
                        .map(|s| if s == a { *b } else { *s })
                        .collect::<Vec<u8>>();
                    self.state = n;
                }
            }
            Button::Oct => {
                let n = self.state.iter().join("").parse::<u64>().unwrap_or(0);
                let next: Vec<u8> = format!("{:o}", n)
                    .to_string()
                    .chars()
                    .map(|c| c.to_digit(14).unwrap() as u8)
                    .collect();
                if next.len() <= self.limit {
                    self.state = next
                }
            }
            Button::Bksp => {
                self.state.pop();
            }
        };
    }
}

fn str_to_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|bs| Button::from(bs))
        .collect::<Vec<Button>>()
}

pub fn part1(input: &str) -> u64 {
    let buttons = str_to_buttons(input);
    let mut m = Microwave::new();

    let mut seen: HashSet<Vec<u8>> = HashSet::from([vec![]]);
    let mut queue: VecDeque<Vec<u8>> = VecDeque::from([vec![]]);
    // Hack backport of part2
    // Initial state, first for loop is single button press
    let state = queue.pop_front().unwrap();
    for b in &buttons {
        m.state.clone_from(&state);
        m.compute(b);
        if !seen.contains(&m.state) {
            seen.insert(m.state.clone());
            queue.push_back(m.state.clone());
        }
    }
    // Grab the number of states in the queue currently,
    // That should be all the new states that require a second press.
    // pop them one and a time and press a second time
    let second_button = queue.len();
    for _ in 0..second_button {
        let state = queue.pop_front().unwrap();
        for b in &buttons {
            m.state.clone_from(&state);
            m.compute(b);
            if !seen.contains(&m.state) {
                seen.insert(m.state.clone());
                queue.push_back(m.state.clone());
            }
        }
    }
    // Same hack only take the thirds off.
    let third_button = queue.len();
    for _ in 0..third_button {
        let state = queue.pop_front().unwrap();
        for b in &buttons {
            m.state.clone_from(&state);
            m.compute(b);
            if !seen.contains(&m.state) {
                seen.insert(m.state.clone());
                // no point adding the the queue, we'll stop here
                //queue.push_back(m.state.clone());
            }
        }
    }

    // Oct command can create leading 0 numbers in the cache, that's
    // not correct. 099 and 99 shouldn't both be in the list.
    seen.iter()
        .map(|s| {
            m.state.clone_from(s);
            m.time()
        })
        .collect::<HashSet<u64>>()
        .iter()
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let buttons = str_to_buttons(input);
    let mut m = Microwave::new();

    let mut seen: HashSet<Vec<u8>> = HashSet::from([vec![]]);
    let mut queue: VecDeque<Vec<u8>> = VecDeque::from([vec![]]);
    // First run with an empty state and calculate all the first buttons
    // Then go from first to all the second cloning the orianl state
    // if we haven't seen that answer, add it to the queue to keep expanding
    while let Some(state) = queue.pop_front() {
        for b in &buttons {
            m.state.clone_from(&state);
            m.compute(b);
            if !seen.contains(&m.state) {
                seen.insert(m.state.clone());
                queue.push_back(m.state.clone());
            }
        }
    }

    // Oct command can create leading 0 numbers in the cache, that's
    // not correct. 099 and 99 shouldn't both be in the list.
    seen.iter()
        .map(|s| {
            m.state.clone_from(s);
            m.time()
        })
        .collect::<HashSet<u64>>()
        .iter()
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_simple_1() {
        let mut m = Microwave::new();
        let input = "[9] [oct] [bksp]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.time(), 1);
    }

    #[test]
    fn part1_simple_2() {
        let mut m = Microwave::new();
        let input = "[9] [9] [9]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.time(), 999);
    }

    #[test]
    fn part1_simple_3() {
        let mut m = Microwave::new();
        let input = "[9] [*9] [1->9]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.time(), 89);
    }

    #[test]
    fn part1_simple_4() {
        let mut m = Microwave::new();
        let input = "[*9] [3] [0->7]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.time(), 3);
    }

    #[test]
    fn part2_simple_1() {
        // oct on an empty set will create a leading 0
        // If you don't handle that correctly caching may
        // not work correctly and you'll be debugging a bit
        let mut m = Microwave::new();
        let input = "[oct] [9] [9] [9] [9]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.time(), 9999);
    }

    #[test]
    fn button_add() {
        let mut m = Microwave::new();
        m.compute(&Button::Append { val: 1 });
        assert_eq!(m.time(), 1);
    }

    #[test]
    fn button_mult() {
        let mut m = Microwave::new();
        m.state.push(2);
        m.compute(&Button::Multiply { val: 3 });
        assert_eq!(m.time(), 6);
    }

    #[test]
    fn button_div() {
        let mut m = Microwave::new();
        m.state.push(1);
        m.state.push(0);
        m.compute(&Button::Divide { val: 5 });
        assert_eq!(m.time(), 2);
    }

    #[test]
    fn button_replace() {
        let mut m = Microwave::new();
        m.state.push(1);
        m.state.push(0);
        m.compute(&Button::Replace { a: 1, b: 3 });
        assert_eq!(m.time(), 30);
    }

    #[test]
    fn button_bksp() {
        let mut m = Microwave::new();
        m.state.push(1);
        m.state.push(0);
        m.compute(&Button::Bksp);
        assert_eq!(m.time(), 1);
    }

    #[test]
    fn button_oct() {
        let mut m = Microwave::new();
        m.state.push(1);
        m.state.push(2);
        m.state.push(3);
        m.compute(&Button::Oct {});
        assert_eq!(m.time(), 173);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
