extern crate core;

use std::cmp::PartialEq;
use std::{collections::VecDeque, fs};

const FILE_PATH: &str = "./input.txt";
const COLOUR_TAPE: [Colour; 6] = [
    Colour::Red,
    Colour::Orange,
    Colour::Yellow,
    Colour::Green,
    Colour::Blue,
    Colour::Violet,
];

#[derive(PartialEq, Copy, Clone)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    pub fn distance_to(&self, o: Colour) -> usize {
        if self == &o {
            6
        } else {
            let mut t_idx = COLOUR_TAPE.iter().position(|v| v == self).unwrap();
            let mut disp = 0;
            loop {
                if COLOUR_TAPE[t_idx % COLOUR_TAPE.len()] != o {
                    disp += 1;
                    t_idx += 1;
                } else {
                    break disp;
                }
            }
        }
    }
}

impl From<char> for Colour {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            x => panic!("Invalid colour: {x}"),
        }
    }
}

impl From<&Colour> for char {
    fn from(value: &Colour) -> Self {
        match value {
            Colour::Red => 'r',
            Colour::Orange => 'o',
            Colour::Yellow => 'y',
            Colour::Green => 'g',
            Colour::Blue => 'b',
            Colour::Violet => 'v',
        }
    }
}

struct Robot {
    program: VecDeque<Colour>,
    travelled: usize,
}

impl Robot {
    pub fn new(program: &str) -> Self {
        let program_colours = program.chars().map(Colour::from);

        Self {
            program: program_colours.collect(),
            travelled: 0,
        }
    }

    pub fn rearrange_for_max_distance(&mut self) {
        let mut sorting_tape = COLOUR_TAPE;
        sorting_tape.rotate_left(1);

        let max_dist_colour = sorting_tape.iter().rev();
        let mut sorted_vec = Vec::with_capacity(self.program.len());
        for current_colour in max_dist_colour {
            while let Some(pos) = self.program.iter().position(|v| v == current_colour) {
                sorted_vec.push(self.program.remove(pos).unwrap())
            }
        }

        self.program = VecDeque::from_iter(sorted_vec)
    }
}

impl Iterator for Robot {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        let next_waypoint = self.program.pop_front()?;
        let mut displacement = 0;
        if COLOUR_TAPE[self.travelled % COLOUR_TAPE.len()] == next_waypoint {
            displacement += 1;
            self.travelled += 1;
        }

        loop {
            if COLOUR_TAPE[self.travelled % COLOUR_TAPE.len()] != next_waypoint {
                displacement += 1;
                self.travelled += 1;
            } else {
                break;
            }
        }

        Some(displacement)
    }
}

fn main() {
    let program = fs::read_to_string(FILE_PATH).unwrap();
    let mut robot = Robot::new(&program);

    // Part 2
    robot.rearrange_for_max_distance();

    println!("Total distance travelled: {}", robot.sum::<usize>())
}

#[cfg(test)]
mod part1 {
    use crate::Robot;

    fn new_robot(program: &str) -> Robot {
        Robot::new(program)
    }

    #[test]
    fn case1() {
        const PROGRAM: &str = "roygbv";

        let r = new_robot(PROGRAM);
        assert_eq!(r.sum::<usize>(), 11usize)
    }

    #[test]
    fn case2() {
        const PROGRAM: &str = "vbgyor";

        let r = new_robot(PROGRAM);
        assert_eq!(r.sum::<usize>(), 30usize)
    }

    #[test]

    fn case3() {
        const PROGRAM: &str = "vvvvvv";
        let r = new_robot(PROGRAM);
        assert_eq!(r.sum::<usize>(), 35usize)
    }
}

#[cfg(test)]
mod part2 {
    use crate::Robot;

    #[test]
    fn case1() {
        const PROGRAM: &str = "vrvbvg";
        let mut bot = Robot::new(PROGRAM);
        bot.rearrange_for_max_distance();

        assert_eq!(
            bot.program.iter().map(char::from).collect::<String>(),
            "rvvvbg"
        );
        assert_eq!(bot.sum::<usize>(), 33usize)
    }

    #[test]
    fn case2() {
        const PROGRAM: &str = "groovyyoyo";
        let mut bot = Robot::new(PROGRAM);
        bot.rearrange_for_max_distance();

        assert_eq!(bot.sum::<usize>(), 55usize)
    }

    #[test]
    fn case3() {
        const PROGRAM: &str = "roygbvroygbvroygbv";
        let mut bot = Robot::new(PROGRAM);
        bot.rearrange_for_max_distance();

        assert_eq!(bot.sum::<usize>(), 103usize)
    }
}
