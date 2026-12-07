use std::convert::Infallible;
use std::fs;
use std::str::FromStr;

#[derive(PartialEq, Copy, Clone, Debug)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Colour {
    fn from(value: char) -> Self {
        match value {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            '?' => panic!("Unknown colours are not allowed here"),
            x => panic!("Unknown puzzle input: {x}"),
        }
    }
}

impl Colour {
    pub fn try_from(value: char) -> Option<Self> {
        match value {
            'r' => Some(Colour::Red),
            'o' => Some(Colour::Orange),
            'y' => Some(Colour::Yellow),
            'g' => Some(Colour::Green),
            'b' => Some(Colour::Blue),
            'v' => Some(Colour::Violet),
            '?' => None,
            x => panic!("Unknown puzzle input: {x}"),
        }
    }
}

struct BarcodePart(Vec<Option<Colour>>);
type ReconstructedBarcode = Vec<Colour>;
impl BarcodePart {
    // pub fn resolve(&self) -> Instruction {
    //     let bc_len = self.0.len();
    //
    //     if self.0.iter().all(Option::is_none) {
    //         return Instruction(vec![Colour::Red], self.0.len());
    //     }
    //
    //     // for c_idx in colour_indexes {
    //     //     if self.0.chunks(self.0.len() - c_idx).all(Self::is_same) {
    //     //         return Instruction(vec![Colour::Red; self.0.chunks(self.0.len() - c_idx).count()], self.0.len());
    //     //     }
    //     // }
    //
    //     unimplemented!();
    //     // Instruction(_, bc_len)
    // }

    // It was revealed to me in the shower
    pub fn get_instr_len(&self) -> usize {
        for wrap_idx in 1..self.0.len() {
            let mut c_copy = self.0.clone();
            if self.0.iter().enumerate().all(|(idx, c)| {
                let element = c_copy.get_mut(idx % wrap_idx).unwrap();

                if let None = element
                  && let Some(clr) = c
                {
                    let _ = element.insert(*clr);
                }

                c.is_none_or(|c| element.is_some_and(|col| col == c))
            }) {
                return wrap_idx;
            }
        }

        self.0.len()
    }

    fn is_same(slice: &[Option<Colour>]) -> bool {
        if let Some(Some(first_colour)) = slice.iter().find(|v| v.is_some()) {
            return slice
              .iter()
              .all(|c| c.is_some_and(|c| &c == first_colour) || c.is_none());
        }

        true
    }

    fn is_same_iter<'a>(mut iter: impl Iterator<Item = &'a Option<Colour>>) -> bool {
        if let Some(Some(colour)) = iter.next() {
            return iter.all(|v| v.is_some_and(|c| &c == colour) || v.is_none());
        }

        true
    }
}

struct Instruction(Vec<Colour>, usize);
struct Printer {
    instructions: Vec<Instruction>,
}

impl Printer {
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
        }
    }

    pub fn load(&mut self, instr: Vec<Instruction>) {
        self.instructions = instr;
    }

    pub fn print(&mut self) -> ReconstructedBarcode {
        let reconstructed_barcode = self
          .instructions
          .iter()
          .flat_map(|i| i.0.iter().cycle().take(i.1))
          .copied()
          .collect();

        self.forget();

        reconstructed_barcode
    }

    pub fn total_instruction_length(&self) -> usize {
        self.instructions
          .iter()
          .fold(0usize, |acc, v| acc + v.0.len())
    }

    fn forget(&mut self) {
        self.instructions.clear();
    }
}

impl FromStr for BarcodePart {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.chars().map(Colour::try_from).collect()))
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    // let mut p = Printer::new();

    println!(
        "Total instructions: {}",
        input
          .lines()
          .map(|bc| BarcodePart::from_str(bc).unwrap())
          .map(|bc| bc.get_instr_len())
          .sum::<usize>()
    );

    // Part 2
    let input = fs::read_to_string("input.txt").unwrap();
    println!("Total Instructions: {}", BarcodePart::from_str(&input.lines().collect::<String>()).unwrap().get_instr_len());
}

#[cfg(test)]
mod base {
    use crate::{Colour, Instruction, Printer};

    fn new_p() -> Printer {
        Printer::new()
    }

    #[test]
    fn print() {
        let mut p = new_p();

        p.load(vec![Instruction(
            "rgb".chars().map(Colour::from).collect(),
            5,
        )]);
        assert_eq!(
            p.print(),
            vec![
                Colour::Red,
                Colour::Green,
                Colour::Blue,
                Colour::Red,
                Colour::Green
            ]
        );
        assert!(p.instructions.is_empty())
    }

    #[test]
    fn instr_len() {
        let mut p = new_p();
        p.load(vec![Instruction(vec![Colour::Red; 3], 5)]);

        assert_eq!(p.total_instruction_length(), 3)
    }
}

#[cfg(test)]
mod part1 {
    use crate::{BarcodePart, Printer};
    use std::str::FromStr;

    const C1_INPUT: &str = "?rv";
    const C2_INPUT: &str = "o??v???y";
    const C3_INPUT: &str = "??bg?v??";
    const C4_INPUT: &str = "??b?????";
    const C5_INPUT: &str = "???";
    const C6_INPUT: &str = "rgbrgbrgbr";

    fn new_p() -> Printer {
        Printer::new()
    }

    #[test]
    fn case1() {
        let bc = BarcodePart::from_str(C1_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 2)
    }

    #[test]
    fn case2() {
        let bc = BarcodePart::from_str(C2_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 5)
    }

    #[test]
    fn case3() {
        let bc = BarcodePart::from_str(C3_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 4)
    }

    #[test]
    fn case4() {
        let bc = BarcodePart::from_str(C4_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 1)
    }

    #[test]
    fn case5() {
        let bc = BarcodePart::from_str(C5_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 1)
    }

    // Not actually Case 6 but I forgot to put this in the tests
    #[test]
    fn case6() {
        let bc = BarcodePart::from_str(C6_INPUT).unwrap();

        assert_eq!(bc.get_instr_len(), 3)
    }

    #[test]
    fn all_cases() {
        const ALL_INPUTS: [&str; 6] = [C1_INPUT, C2_INPUT, C3_INPUT, C4_INPUT, C5_INPUT, C6_INPUT];

        assert_eq!(
            ALL_INPUTS
              .iter()
              .map(|i| BarcodePart::from_str(i).unwrap())
              .map(|bcp| bcp.get_instr_len())
              .sum::<usize>(),
            16
        );
    }
}

#[cfg(test)]
mod part2 {}
