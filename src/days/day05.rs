//! https://adventofcode.com/2026/day/5

// [A]      Append A to value, if value is 0 value = A
// [*A]     Mutiply current value by A
// [/A]     Divide round down by A
// [A->B]   Replace all instances of A with B
// [oct]    Replace digits with octs representation 123->173
// [bksp]   Remove right most digit if last digit becomes 0

use std::collections::{HashSet, VecDeque};

/// The display: `len` digits whose value is `value`. `len` counts leading
/// zeros, so 099 is { value: 99, len: 3 } and differs from 99 { len: 2 }.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    value: u16,
    len: u8,
}

impl State {
    const EMPTY: State = State { value: 0, len: 0 };
}

/// Number of decimal digits in `n`, with 0 having none (an empty display).
fn digits(n: u16) -> u8 {
    if n == 0 { 0 } else { n.ilog10() as u8 + 1 }
}

const OFFSET: [usize; 5] = [0, 1, 11, 111, 1111];
const STATES: usize = 11111;
/// Distinct display values: 0..=9999.
const VALUES: usize = 10_000;

fn id(s: State) -> usize {
    OFFSET[s.len as usize] + s.value as usize
}

#[derive(Debug, Clone)]
enum Button {
    Append { val: u16 },
    Multiply { val: u16 },
    Divide { val: u16 },
    Replace { a: u16, b: u16 },
    Oct,
    Bksp,
}

impl Button {
    fn from(input: &str) -> Self {
        match input.len() {
            3 => {
                let val = input.chars().nth(1).unwrap().to_digit(10).unwrap() as u16;
                Button::Append { val }
            }
            4 => {
                let val = input.chars().nth(2).unwrap().to_digit(10).unwrap() as u16;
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
                    let a = input.chars().nth(1).unwrap().to_digit(10).unwrap() as u16;
                    let b = input.chars().nth(4).unwrap().to_digit(10).unwrap() as u16;
                    Button::Replace { a, b }
                }
            }
            _ => unreachable!("Input {input} was of length {}", input.len()),
        }
    }
}

#[derive(Debug)]
struct Microwave {
    state: State,
    limit: usize,
}

impl Microwave {
    fn new() -> Self {
        Microwave {
            state: State::EMPTY,
            limit: 4,
        }
    }

    fn num_to_state(&mut self, n: u16) {
        let len = digits(n);
        if len as usize <= self.limit {
            self.state = State {
                value: n as u16,
                len,
            };
        }
    }
    fn compute(&mut self, button: &Button) {
        match button {
            Button::Append { val } => {
                if (self.state.len as usize) < self.limit {
                    self.state = State {
                        value: self.state.value * 10 + *val,
                        len: self.state.len + 1,
                    };
                }
            }
            Button::Multiply { val } => {
                let n = self.state.value * *val;
                self.num_to_state(n);
            }
            Button::Divide { val } => {
                let n = self.state.value / *val;
                self.num_to_state(n);
            }
            Button::Replace { a, b } => {
                if self.state.len == 0 && *a == 0 {
                    // Replacing [] with [b]
                    self.state = State { value: *b, len: 1 };
                } else {
                    // Google how to math replace digits
                    let mut rest = self.state.value;
                    let mut value = 0;
                    let mut place = 1;
                    for _ in 0..self.state.len {
                        let d = (rest % 10) as u16;
                        rest /= 10;
                        value += if d == *a { *b } else { d } * place;
                        place *= 10;
                    }
                    self.state.value = value;
                }
            }
            Button::Oct => {
                // Octal digits read back as decimal. 0 shows as "0": one digit.
                let mut n = self.state.value;
                let mut value = 0;
                let mut place = 1;
                let mut len = 0;
                loop {
                    value += (n % 8) * place;
                    place *= 10;
                    len += 1;
                    n /= 8;
                    if n == 0 {
                        break;
                    }
                }
                if len <= self.limit {
                    self.state = State {
                        value: value,
                        len: len as u8,
                    };
                }
            }
            Button::Bksp => {
                if self.state.len > 0 {
                    self.state = State {
                        value: self.state.value / 10,
                        len: self.state.len - 1,
                    };
                }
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

    let mut seen: HashSet<State> = HashSet::from([State::EMPTY]);
    let mut queue: VecDeque<State> = VecDeque::from([State::EMPTY]);
    let mut counted = [false; VALUES];
    let mut sum = 0;
    // Hack backport of part2
    // Initial state, first for loop is single button press
    let state = queue.pop_front().unwrap();
    for b in &buttons {
        m.state = state;
        m.compute(b);
        if !seen.contains(&m.state) {
            seen.insert(m.state);
            queue.push_back(m.state);
            let value = m.state.value as usize;
            if !counted[value] {
                counted[value] = true;
                sum += value as u64;
            }
        }
    }
    // Grab the number of states in the queue currently,
    // That should be all the new states that require a second press.
    // pop them one and a time and press a second time
    let second_button = queue.len();
    for _ in 0..second_button {
        let state = queue.pop_front().unwrap();
        for b in &buttons {
            m.state = state;
            m.compute(b);
            if !seen.contains(&m.state) {
                seen.insert(m.state);
                queue.push_back(m.state);
                let value = m.state.value as usize;
                if !counted[value] {
                    counted[value] = true;
                    sum += value as u64;
                }
            }
        }
    }
    // Same hack only take the thirds off.
    let third_button = queue.len();
    for _ in 0..third_button {
        let state = queue.pop_front().unwrap();
        for b in &buttons {
            m.state = state;
            m.compute(b);
            if !seen.contains(&m.state) {
                seen.insert(m.state);
                // no point adding the the queue, we'll stop here
                //queue.push_back(m.state);
                let value = m.state.value as usize;
                if !counted[value] {
                    counted[value] = true;
                    sum += value as u64;
                }
            }
        }
    }
    sum
}

pub fn part2(input: &str) -> u64 {
    let buttons = str_to_buttons(input);
    let mut m = Microwave::new();

    // Init all possible states to false
    let mut seen = [false; STATES];
    seen[id(State::EMPTY)] = true;
    let mut queue: Vec<State> = vec![State::EMPTY];
    // Oct command can create leading 0 numbers in the cache, so 099 and 99
    // are different states with the same value. Only sum a value the first
    // time any state shows it. (The empty state is value 0, adding nothing.)
    let mut counted = [false; VALUES];
    let mut sum = 0;
    // First run with an empty state and calculate all the first buttons
    // Then go from first to all the second cloning the original state
    // if we haven't seen that answer, add it to the queue to keep expanding
    // If the value hasn't been seen before, mark it as counted and add it to the some
    while let Some(state) = queue.pop() {
        for b in &buttons {
            m.state = state;
            m.compute(b);
            let id = id(m.state);
            if !seen[id] {
                seen[id] = true;
                queue.push(m.state);
                let value = m.state.value as usize;
                if !counted[value] {
                    counted[value] = true;
                    sum += value as u64;
                }
            }
        }
    }
    sum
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
        assert_eq!(m.state.value, 1);
    }

    #[test]
    fn part1_simple_2() {
        let mut m = Microwave::new();
        let input = "[9] [9] [9]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.state.value, 999);
    }

    #[test]
    fn part1_simple_3() {
        let mut m = Microwave::new();
        let input = "[9] [*9] [1->9]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.state.value, 89);
    }

    #[test]
    fn part1_simple_4() {
        let mut m = Microwave::new();
        let input = "[*9] [3] [0->7]";
        let buttons = str_to_buttons(input);
        for b in buttons {
            m.compute(&b);
        }
        assert_eq!(m.state.value, 3);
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
        assert_eq!(m.state.value, 9999);
    }

    #[test]
    fn button_add() {
        let mut m = Microwave::new();
        m.compute(&Button::Append { val: 1 });
        assert_eq!(m.state.value, 1);
    }

    #[test]
    fn button_mult() {
        let mut m = Microwave::new();
        m.state = State { value: 2, len: 1 };
        m.compute(&Button::Multiply { val: 3 });
        assert_eq!(m.state.value, 6);
    }

    #[test]
    fn button_div() {
        let mut m = Microwave::new();
        m.state = State { value: 10, len: 2 };
        m.compute(&Button::Divide { val: 5 });
        assert_eq!(m.state.value, 2);
    }

    #[test]
    fn button_replace() {
        let mut m = Microwave::new();
        m.state = State { value: 10, len: 2 };
        m.compute(&Button::Replace { a: 1, b: 3 });
        assert_eq!(m.state.value, 30);
    }

    #[test]
    fn button_bksp() {
        let mut m = Microwave::new();
        m.state = State { value: 10, len: 2 };
        m.compute(&Button::Bksp);
        assert_eq!(m.state.value, 1);
    }

    #[test]
    fn button_oct() {
        let mut m = Microwave::new();
        m.state = State { value: 123, len: 3 };
        m.compute(&Button::Oct {});
        assert_eq!(m.state.value, 173);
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
