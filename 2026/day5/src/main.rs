#![feature(int_roundings)]
#![feature(breakpoint)]

use std::arch::breakpoint;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::num::ParseIntError;
use std::ops::DivAssign;
use std::str::FromStr;

enum Button {
    Single(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            div if s.starts_with("[/") => {
                let num = div[2..3].parse()?;
                Ok(Button::Div(num))
            }
            mul if s.starts_with("[*") => {
                let num = mul[2..3].parse()?;
                Ok(Button::Mul(num))
            }
            "[bksp]" => Ok(Button::Backspace),
            repl if repl.contains("->") => {
                let search = repl[1..2].parse()?;
                let replace = repl[4..5].parse()?;

                Ok(Button::Replace(search, replace))
            }
            "[oct]" => Ok(Button::Octal),
            single if s.starts_with("[") && s.ends_with("]") && s.len() == 3 => {
                let num = &single[1..2];

                Ok(Button::Single(num.parse()?))
            }
            x => panic!("Invalid puzzle input: {x}"),
        }
    }
}

struct MicrowaveDisplay(usize);

impl MicrowaveDisplay {
    pub fn new() -> Self {
        Self(0)
    }

    pub fn as_usize(&mut self) -> usize {
        self.0
    }

    pub fn clear_display(&mut self) {
        self.0 = 0;
    }

    pub fn digits(&self) -> usize {
        let mut dig = 0;

        if self.0 == 0 {
            return 1;
        }

        let mut n = self.0;
        while n > 0 {
            n /= 10;
            dig += 1;
        }

        dig
    }
}

struct Microwave {
    display: MicrowaveDisplay,
}

impl Microwave {
    pub fn new() -> Self {
        Self {
            display: MicrowaveDisplay::new(),
        }
    }

    pub fn push_number_single(&mut self, num: usize) {
        if self.display.0 == 0 {
            self.display.0 = num;
        } else {
            self.display.0 = self.display.0 * 10 + num
        }
    }

    pub fn push_number_mul(&mut self, num: usize) {
        self.display.0 *= num;
    }

    // Div floor
    pub fn push_number_div(&mut self, num: usize) {
        self.display.0 = self.display.0.div_floor(num)
    }

    pub fn push_number_replace(&mut self, search: usize, replace: usize) {
        let str = format!("{}", self.display.0);
        let r_str = str.replace(&search.to_string(), &replace.to_string());
        self.display.0 = r_str.parse().unwrap();
    }

    pub fn push_oct(&mut self) {
        let val = format!("{:o}", self.display.as_usize());
        self.display.0 = val.parse().unwrap()
    }

    pub fn push_backspace(&mut self) {
        self.display.0 /= 10;
    }

    pub fn get_display_value(&mut self) -> usize {
        self.display.0
    }

    pub fn clear_display(&mut self) {
        self.display.clear_display();
    }
}

fn main() {
    let mut microwave = Microwave::new();

    let input = fs::read_to_string("./input.txt").unwrap();
    let buttons = input
        .split_whitespace()
        .map(|b| Button::from_str(b).unwrap())
        .collect::<Vec<Button>>();
    let butt_len = buttons.len();

    let idxs = (0..butt_len)
        .flat_map(|i| (0..butt_len).flat_map(move |j| (0..butt_len).map(move |k| [i, j, k])));

    #[cfg(debug_assertions)]
    breakpoint();

    let mut microwave_values: HashSet<usize> = HashSet::from_iter([0]);

    for button_sequence_indexes in idxs {
        for button_idx in button_sequence_indexes {
            match buttons[button_idx] {
                Button::Single(s) => microwave.push_number_single(s),
                Button::Mul(m) => microwave.push_number_mul(m),
                Button::Div(d) => microwave.push_number_div(d),
                Button::Replace(search, replace) => microwave.push_number_replace(search, replace),
                Button::Octal => microwave.push_oct(),
                Button::Backspace => microwave.push_backspace(),
            }

            microwave_values.insert(microwave.get_display_value());
        }

        microwave.clear_display();
    }

    println!(
        "microwave timer sum: {}",
        microwave_values.iter().sum::<usize>()
    );

    // Part 2
    microwave.clear_display();
    microwave_values.clear();
    microwave_values.insert(0);

    bfs(&mut microwave, &mut microwave_values, &buttons);

    println!("Max value: {}", microwave_values.iter().sum::<usize>())
}

// https://en.wikipedia.org/wiki/Breadth-first_search#Pseudocode
fn bfs(micro: &mut Microwave, values: &mut HashSet<usize>, unexplored: &[Button]) {

    let mut number_queue: VecDeque<usize> = VecDeque::new();
    number_queue.push_back(*values.iter().next().unwrap());

    while let Some(number) = number_queue.pop_front() {
        for button in unexplored {
            micro.display.0 = number;
            match button {
                Button::Single(s) => micro.push_number_single(*s),
                Button::Mul(m) => micro.push_number_mul(*m),
                Button::Div(d) => micro.push_number_div(*d),
                Button::Replace(search, replace) => micro.push_number_replace(*search, *replace),
                Button::Octal => micro.push_oct(),
                Button::Backspace => micro.push_backspace(),
            }

            if micro.display.digits() > 4 {
                continue;
            }

            if values.insert(micro.get_display_value()) {
                number_queue.push_back(micro.get_display_value())
            }
        }
    }
}

#[cfg(test)]
mod base {
    use crate::Microwave;

    fn new_m() -> Microwave {
        Microwave::new()
    }

    #[test]
    fn single() {
        let mut m = new_m();

        m.push_number_single(3);
        assert_eq!(m.display.0, 3);

        m.push_number_single(3);
        assert_eq!(m.display.0, 33);
    }

    #[test]
    fn mul() {
        let mut m = new_m();

        m.push_number_mul(11);
        assert_eq!(m.display.0, 0);

        m.display.clear_display();

        m.display.0 = 123;

        m.push_number_mul(11);
        assert_eq!(m.display.0, 1353);
    }

    #[test]
    fn div() {
        let mut m = new_m();

        m.display.0 = 118;
        m.push_number_div(7);

        assert_eq!(m.display.0, 16);

        m.push_number_div(7);
        assert_eq!(m.display.0, 2)
    }

    #[test]
    fn replace() {
        let mut m = new_m();

        m.display.0 = 101;
        m.push_number_replace(1, 8);

        assert_eq!(m.display.0, 808);

        m.display.0 = 0;
        m.push_number_replace(0, 8);

        assert_eq!(m.display.0, 8)
    }

    #[test]
    fn oct() {
        let mut m = new_m();

        m.display.0 = 123;
        m.push_oct();

        assert_eq!(m.display.0, 173);
        m.push_oct();

        assert_eq!(m.display.0, 255);
    }

    #[test]
    fn backspace() {
        let mut m = new_m();

        m.display.0 = 26;

        m.push_backspace();
        assert_eq!(m.display.0, 2);

        m.push_backspace();
        assert_eq!(m.display.0, 0)
    }

    #[test]
    fn extra_display() {
        let mut m = new_m();

        m.display.0 = 123;
        assert_eq!(m.get_display_value(), 123);
    }

    #[test]
    fn extra_digits() {
        let mut m = new_m();

        m.display.0 = 123;
        assert_eq!(m.display.digits(), 3);

        m.display.0 = 0;
        assert_eq!(m.display.digits(), 1);

        m.display.0 = 1234;
        assert_eq!(m.display.digits(), 4);
    }
}

#[cfg(test)]
mod part1 {
    use crate::{Button, Microwave};
    use std::collections::HashSet;
    use std::ops;
    use std::str::FromStr;

    const BUTTONS: [Button; 6] = [
        Button::Single(9),
        Button::Mul(9),
        Button::Div(2),
        Button::Replace(1, 9),
        Button::Octal,
        Button::Backspace,
    ];
    const BUTT_ITER_IDX: ops::Range<usize> = 0..BUTTONS.len();

    const BUTTON_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn case1() {
        let idxs = BUTT_ITER_IDX.clone().flat_map(|i| {
            BUTT_ITER_IDX
                .clone()
                .flat_map(move |j| BUTT_ITER_IDX.map(move |k| [i, j, k]))
        });

        let mut m = Microwave::new();
        let mut values: HashSet<usize> = HashSet::new();

        for butt_idxs in idxs {
            for butt_idx in butt_idxs {
                match BUTTONS[butt_idx] {
                    Button::Single(s) => m.push_number_single(s),
                    Button::Mul(mul) => m.push_number_mul(mul),
                    Button::Div(d) => m.push_number_div(d),
                    Button::Replace(search, replace) => m.push_number_replace(search, replace),
                    Button::Octal => m.push_oct(),
                    Button::Backspace => m.push_backspace(),
                }

                values.insert(m.get_display_value());
            }

            m.clear_display();
        }

        assert_eq!(values.iter().sum::<usize>(), 4268);
        assert_eq!(
            values,
            HashSet::from_iter([
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ])
        )
    }

    #[test]
    fn case1_ext() {
        let buttons = BUTTON_INPUT
            .split_whitespace()
            .map(|s| Button::from_str(s).unwrap())
            .collect::<Vec<Button>>();
        let buttons_len = buttons.len();

        let idxs = (0..=buttons_len).flat_map(|i| {
            (0..=buttons_len).flat_map(move |j| (0..=buttons_len).map(move |k| [i, j, k]))
        });

        let mut m = Microwave::new();
        let mut values: HashSet<usize> = HashSet::new();

        for butt_idxs in idxs {
            for butt_idx in butt_idxs {
                match buttons.get(butt_idx) {
                    Some(Button::Single(s)) => m.push_number_single(*s),
                    Some(Button::Mul(mul)) => m.push_number_mul(*mul),
                    Some(Button::Div(d)) => m.push_number_div(*d),
                    Some(Button::Replace(search, replace)) => {
                        m.push_number_replace(*search, *replace)
                    }
                    Some(Button::Octal) => m.push_oct(),
                    Some(Button::Backspace) => m.push_backspace(),
                    None => {}
                }

                values.insert(m.get_display_value());
            }

            m.clear_display();
        }

        assert_eq!(values.iter().sum::<usize>(), 4268);
        assert_eq!(
            values,
            HashSet::from_iter([
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ])
        )
    }
}

#[cfg(test)]
mod part2 {}
