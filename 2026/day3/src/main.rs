#![feature(breakpoint)]
#![feature(share_trait)]

use std::clone::Share;
use std::collections::HashSet;
use std::convert::Infallible;
use std::fs;
use std::str::FromStr;
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, RwLock, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

const CORE_COUNT: usize = 16;

enum Tile {
    Tree,
    Ground,
}

struct Forest {
    tiles: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl FromStr for Forest {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let l_count = s.lines().count();
        let mut input_lines = s.lines();
        let mut tiles: Vec<Vec<Tile>> = Vec::with_capacity(l_count);
        let row = input_lines
            .next()
            .unwrap()
            .chars()
            .map(Tile::from)
            .collect::<Vec<Tile>>();
        let width = row.len();
        tiles.push(row);

        for char_tiles in input_lines {
            let mut row = Vec::with_capacity(width);
            row.extend(char_tiles.chars().map(Tile::from));
            tiles.push(row);
        }

        let height = tiles.len();

        Ok(Self {
            tiles,
            width,
            height,
        })
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Ground,
            '#' => Self::Tree,
            x => panic!("Unknown tile: {x}"),
        }
    }
}

type X = usize;
type Y = usize;
type Position = (X, Y);

impl Forest {
    /// Returns `true` if a square is found with the given size<br>
    /// `size` should be set to the edge to edge length of the square, not the inner size of the square
    /// This function will panic if `size <= 1`<br>
    fn is_square(&self, f_tree_pos: Position, size: usize) -> bool {
        assert!(
            self.get_tile(f_tree_pos.0, f_tree_pos.1)
                .is_some_and(|v| matches!(v, Tile::Tree))
        );
        assert!(size > 1);

        matches!(
            (
                self.get_tile(f_tree_pos.0, f_tree_pos.1),
                self.get_tile(f_tree_pos.0 + (size - 1), f_tree_pos.1),
                self.get_tile(f_tree_pos.0, f_tree_pos.1 + (size - 1)),
                self.get_tile(f_tree_pos.0 + (size - 1), f_tree_pos.1 + (size - 1))
            ),
            (
                Some(Tile::Tree),
                Some(Tile::Tree),
                Some(Tile::Tree),
                Some(Tile::Tree)
            )
        )
    }

    /// Mathematical definition of a square is a polygon with 4 **equal** sides, also all corners equal 90deg
    fn is_mathematically_square(tree_positions: [&Position; 4]) -> bool {
        let tl = tree_positions[0];
        let tr = tree_positions[1];
        let bl = tree_positions[2];
        let br = tree_positions[3];

        let p1_to_p2 = Self::euclidian_distance(*tl, *tr);
        let p1_to_p3 = Self::euclidian_distance(*tl, *bl);

        let p2_to_p4 = Self::euclidian_distance(*tr, *br);
        let p3_to_p4 = Self::euclidian_distance(*bl, *br);

        let p1_to_p4 = Self::euclidian_distance(*tl, *br);
        let p2_to_p3 = Self::euclidian_distance(*tr, *bl);

        let values = [p1_to_p2, p1_to_p3, p2_to_p4, p3_to_p4];
        let first = values.first().unwrap();

        // For a square the diagonal length should be longer than a single edge length
        p1_to_p4 == p2_to_p3
            && p1_to_p4 > p1_to_p2
            && p2_to_p3 > p2_to_p4
            && values.iter().all(|v| v == first)
    }

    // https://en.wikipedia.org/wiki/Euclidean_distance
    fn euclidian_distance(p1: Position, p2: Position) -> f64 {
        let (x1, y1) = (p1.0 as f64, p1.1 as f64);
        let (x2, y2) = (p2.0 as f64, p2.1 as f64);

        Self::pythagorean_addition(x2 - x1, y2 - y1)
    }

    // https://en.wikipedia.org/wiki/Pythagorean_addition#Distance_and_diameter
    fn pythagorean_addition(a: f64, b: f64) -> f64 {
        (a.powi(2) + b.powi(2)).sqrt()
    }

    fn get_tile(&self, x: usize, y: usize) -> Option<&Tile> {
        self.tiles.get(y)?.get(x)
    }

    pub fn count_squares(&self) -> usize {
        let mut cnt = 0;

        for (y, v) in self.tiles.iter().enumerate() {
            for (x, t) in v.iter().enumerate() {
                if let Tile::Tree = t {
                    for s in 2..(v.len() + 1) {
                        if self.is_square((x, y), s) {
                            cnt += 1;
                        }
                    }
                }
            }
        }

        cnt
    }

    pub fn count_rotated_squares(&self) -> usize {
        let tree_poss = (0..self.height)
            .flat_map(|y| (0..self.width).map(move |x| (x, y)))
            .filter(|(x, y)| matches!(self.get_tile(*x, *y), Some(Tile::Tree)))
            .collect::<Vec<Position>>();

        std::thread::scope(|thread_scope| {
            let t_len = tree_poss.len();

            let t_ptr = &tree_poss;

            let tree_iter = (0..t_len).flat_map(move |t1| {
                ((t1 + 1)..t_len).flat_map(move |t2| {
                    ((t2 + 1)..t_len)
                        .flat_map(move |t3| ((t3 + 1)..t_len).map(move |t4| (&t_ptr[t1], &t_ptr[t2], &t_ptr[t3], &t_ptr[t4])))
                })
            });

            let tree_lock = RwLock::new(tree_iter);
            let atomic_lock = Arc::new(tree_lock);

            let threads: Vec<_> = (0..CORE_COUNT).map(|_| {
                let iter_lock = atomic_lock.share();
                thread_scope.spawn(move || {
                    let mut squares = Vec::new();
                    let mut batch: Vec<_> = Vec::with_capacity(CORE_COUNT * 2);

                    loop {
                        let mut guard = iter_lock.write().unwrap();
                        batch.extend(guard.by_ref().take(CORE_COUNT * 2));
                        drop(guard);

                        if batch.is_empty() {
                            break
                        }

                        for poss in batch.drain(0..) {
                            if Self::is_mathematically_square([
                                poss.0,
                                poss.1,
                                poss.2,
                                poss.3,
                            ]) {
                                squares.push(poss);
                            }
                        }
                    }

                    squares
                })
            }).collect();

            threads.into_iter().flat_map(|t| t.join()).flatten().count()
        })

        // #[cfg(debug_assertions)]
        // {
        //     let mut f = File::create("squares.csv").unwrap();
        //     for sq in squares.iter() {
        //         let _ = writeln!(f, "{:?},{:?},{:?},{:?}", sq[0], sq[1], sq[2], sq[3]);
        //     }
        // }
    }
}

fn main() {
    let input = fs::read_to_string("./input.txt").unwrap();
    let forest = Forest::from_str(&input).unwrap();

    println!("Part1: Squares: {}", forest.count_squares());

    // Part 2
    println!("Part2: Squares: {}", forest.count_rotated_squares())
}

#[cfg(test)]
mod base {
    use crate::{Forest, Position};
    use std::str::FromStr;

    #[test]
    fn serialisation() {
        const INPUT: &str = "#...#\n.....\n.....\n.....\n#...#";

        let forest = Forest::from_str(INPUT).unwrap();
        assert_eq!(forest.tiles.len(), 5usize);
        assert!(forest.tiles.first().is_some_and(|l| l.len() == 5usize));
    }

    #[test]
    fn is_square() {
        const POINTS: [Position; 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];
        const POINTS_REF: [&Position; 4] = [&POINTS[0], &POINTS[1], &POINTS[2], &POINTS[3]];

        assert!(Forest::is_mathematically_square(POINTS_REF));
    }

    #[test]
    fn isnt_square() {
        const POINTS: [Position; 4] = [(0, 0), (1, 0), (0, 2), (1, 1)];
        const POINTS_REF: [&Position; 4] = [&POINTS[0], &POINTS[1], &POINTS[2], &POINTS[3]];

        assert!(!Forest::is_mathematically_square(POINTS_REF))
    }
}

#[cfg(test)]
mod part1 {
    mod one_square {
        use crate::Forest;
        use std::str::FromStr;

        const C1_INPUT: &str = "#...#\n.....\n.....\n.....\n#...#";
        const C2_INPUT: &str = ".#..#\n.....\n.....\n.#..#\n.....";
        const C3_INPUT: &str = ".....\n.....\n.##..\n.##..\n.....";
        const C4_INPUT: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";

        #[test]
        fn case1() {
            let forest = Forest::from_str(C1_INPUT).unwrap();
            assert!(forest.is_square((0, 0), 5))
        }

        #[test]
        fn case2() {
            let forest = Forest::from_str(C2_INPUT).unwrap();
            assert!(forest.is_square((1, 0), 4))
        }

        #[test]
        fn self_case() {
            const INPUT: &str = "##..\n##..\n....\n....";
            let forest = Forest::from_str(INPUT).unwrap();
            assert!(forest.is_square((0, 0), 2))
        }

        #[test]
        fn self_case_2() {
            const INPUT: &str = "#.#..\n.....\n#.#..\n.....\n.....";
            let forest = Forest::from_str(INPUT).unwrap();
            assert!(forest.is_square((0, 0), 3))
        }

        #[test]
        fn case3() {
            let forest = Forest::from_str(C3_INPUT).unwrap();
            assert!(forest.is_square((1, 2), 2))
        }

        #[test]
        fn case4() {
            let forest = Forest::from_str(C4_INPUT).unwrap();
            assert!(forest.is_square((1, 1), 4))
        }

        #[test]
        fn all_cases_solution() {
            const ALL_CASES: [&str; 4] = [C1_INPUT, C2_INPUT, C3_INPUT, C4_INPUT];

            for case in ALL_CASES {
                let f = Forest::from_str(case).unwrap();
                assert_eq!(f.count_squares(), 1)
            }
        }
    }

    mod two_square {
        use crate::Forest;
        use std::str::FromStr;
        const C1_INPUT: &str = "#..#\n.##.\n.##.\n#..#";
        const C2_INPUT: &str = "#...#\n.....\n..#.#\n.....\n#.#.#";
        const C3_INPUT: &str = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
        const C4_INPUT: &str = ".##..\n.##.#\n.....\n#.##.\n..##.";

        #[test]
        fn case1() {
            let forest = Forest::from_str(C1_INPUT).unwrap();
            assert!(forest.is_square((0, 0), 4));
            assert!(forest.is_square((1, 1), 2))
        }

        #[test]
        fn case2() {
            let forest = Forest::from_str(C2_INPUT).unwrap();
            assert!(forest.is_square((0, 0), 5));
            assert!(forest.is_square((2, 2), 3))
        }

        #[test]
        fn case3() {
            let forest = Forest::from_str(C3_INPUT).unwrap();
            assert!(forest.is_square((0, 0), 5));
            assert!(forest.is_square((2, 2), 5))
        }

        #[test]
        fn case4() {
            let forest = Forest::from_str(C4_INPUT).unwrap();
            assert!(forest.is_square((1, 0), 2));
            assert!(forest.is_square((2, 3), 2))
        }

        #[test]
        fn all_cases_solution() {
            const ALL_CASES: [&str; 4] = [C1_INPUT, C2_INPUT, C3_INPUT, C4_INPUT];

            for case in ALL_CASES {
                let f = Forest::from_str(case).unwrap();
                assert_eq!(f.count_squares(), 2)
            }
        }
    }

    mod extra {
        use crate::Forest;
        use std::str::FromStr;

        const C1_INPUT: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        const C2_INPUT: &str = "#####\n#####\n#####\n#####\n#####";

        #[test]
        fn case1() {
            let f = Forest::from_str(C1_INPUT).unwrap();
            assert_eq!(f.count_squares(), 5)
        }

        #[test]
        fn case2() {
            let f = Forest::from_str(C2_INPUT).unwrap();
            assert_eq!(f.count_squares(), 30)
        }
    }
}

#[cfg(test)]
mod part2 {
    mod single_square {
        use crate::Forest;
        use std::str::FromStr;

        const C1_INPUT: &str = "#...#\n.....\n.....\n.....\n#...#";
        const C2_INPUT: &str = ".#...\n....#\n.....\n#....\n...#.";
        const C3_INPUT: &str = "..#..\n.....\n#...#\n.....\n..#..";
        const C4_INPUT: &str = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";

        #[test]
        fn case1() {
            let f = Forest::from_str(C1_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 1)
        }

        #[test]
        fn case2() {
            let f = Forest::from_str(C2_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 1)
        }

        #[test]
        fn case3() {
            let f = Forest::from_str(C3_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 1)
        }

        #[test]
        fn case4() {
            let f = Forest::from_str(C4_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 1)
        }
    }

    mod six_square {
        use crate::Forest;
        use std::str::FromStr;

        const C1_INPUT: &str = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#";
        const C2_INPUT: &str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";

        #[test]
        fn case1() {
            let f = Forest::from_str(C1_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 6)
        }

        #[test]
        fn case2() {
            let f = Forest::from_str(C2_INPUT).unwrap();
            assert_eq!(f.count_rotated_squares(), 6)
        }
    }

    mod extra {
        use crate::Forest;
        use std::str::FromStr;

        const FIVE_INPUT: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        const ONE_HUNDRED_NINETY_SIX_INPUT: &str =
            "#######\n#######\n#######\n#######\n#######\n#######\n#######";

        #[test]
        fn case_five() {
            let f = Forest::from_str(FIVE_INPUT).unwrap();

            assert_eq!(f.count_rotated_squares(), 5)
        }

        #[test]
        fn case_196() {
            let f = Forest::from_str(ONE_HUNDRED_NINETY_SIX_INPUT).unwrap();

            assert_eq!(f.count_rotated_squares(), 196);
        }
    }
}
