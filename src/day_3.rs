use const_format::formatcp;
use std::{fmt::Display, path::MAIN_SEPARATOR, usize};

use crate::{day, util};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_3", MAIN_SEPARATOR);
const MAP_SIZE: usize = 141;

// --- Day 3: Foggy Forest ---
// The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest quality petrichor possible.
// The best petrichor comes from natural forests, but the Elves are having trouble remembering whether this part of the forest is natural or artificial.
// The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them to sometimes appear in predictable arrangements.
// Even if the forest has been left unattended for a while, these predictable arrangements can sometimes still be detected.
// That's where you come in. The Elves hand you a map of all of the trees in the area (your puzzle input).
// The map is a grid where each position either contains a tree (#) or just ground (.).
// Your job is to count the number of times that four trees occur exactly at the four corners of a grid-aligned square.
// For example, each of these small maps contains one square:

// #...#
// .....
// .....
// .....
// #...#
// .#..#
// .....
// .....
// .#..#
// .....
// .....
// .....
// .##..
// .##..
// .....
// #.###
// .##.#
// ##.##
// .#.#.
// .##.#
// These maps each contain two squares:

// #..#
// .##.
// .##.
// #..#
// #...#
// .....
// ..#.#
// .....
// #.#.#
// #...#..
// .......
// ..#...#
// .......
// #...#..
// .......
// ..#...#
// .##..
// .##.#
// .....
// #.##.
// ..##.
// This map contains 5 squares (four small and one large):

// #.#.#
// .....
// #.#.#
// .....
// #.#.#
// This map contains 30 squares:

// #####
// #####
// #####
// #####
// #####
// Analyze your map of all the trees in the area. How many squares does the map contain?

// --- Part Two ---
// As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees be planted in a grid-aligned way. The resulting squares might be rotated!
// Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one square:

// #...#
// .....
// .....
// .....
// #...#
// .#...
// ....#
// .....
// #....
// ...#.
// ..#..
// .....
// #...#
// .....
// ..#..
// ....#..
// .......
// #......
// .......
// ......#
// .......
// ..#....
// These maps each contain 6 squares (four small squares, a medium square, and a large square):

// #..#..#
// .......
// .......
// #..#..#
// .......
// .......
// #..#..#
// ..#....
// ....#..
// .#....#
// ...#...
// #....#.
// ..#....
// ....#..
// This map contains 5 squares:

// #.###
// .##.#
// ##.##
// .#.#.
// .##.#
// This map contains 196 squares:

// #######
// #######
// #######
// #######
// #######
// #######
// #######
// Analyze your map again. Allowing for rotated squares, how many squares does the map contain?

pub struct Map {
    map: Vec<Vec<char>>,
}

impl Map {
    fn from_input(input: Vec<String>, size: usize) -> Map {
        let mut array = vec![vec!['.'; size]; size];

        input.iter().enumerate().for_each(|row| {
            row.1.char_indices().for_each(|col| {
                if col.1 == '#' {
                    array[row.0][col.0] = '#';
                }
            });
        });

        Map { map: array }
    }

    fn valid_index(&self, i: isize) -> bool {
        return i >= 0 && i < self.map.len() as isize;
    }

    fn is_square(&self, pos: (isize, isize), offset: isize, rotation: isize) -> bool {
        assert!(offset > 0 && rotation >= 0 && rotation < offset);

        let (row, col) = pos;
        let corners = [
            (row, col + rotation),
            (row + rotation, col + offset),
            (row + offset, col + offset - rotation),
            (row + offset - rotation, col),
        ];
        corners.iter().all(|&(row, col)| {
            self.valid_index(row)
                && self.valid_index(col)
                && self.map[row as usize][col as usize] == '#'
        })
    }

    fn iterations(&self, window: usize) -> usize {
        self.map.len() - window
    }

    fn calculate_squares_base(&self) -> usize {
        let mut squares = 0;
        // test all windows from small to big
        for w in 1..=self.map.len() {
            for x in 0..self.iterations(w) {
                for y in 0..self.iterations(w) {
                    if self.is_square(
                        (x.try_into().unwrap(), y.try_into().unwrap()),
                        w.try_into().unwrap(),
                        0,
                    ) {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }

    fn calculate_squares_incl_rotation(&self) -> usize {
        let mut squares = 0;
        // test all windows from small to big
        for w in 1..=self.map.len() {
            for x in 0..self.iterations(w) {
                for y in 0..self.iterations(w) {
                    // also test all rotations
                    for r in 0..w {
                        if self.is_square(
                            (x.try_into().unwrap(), y.try_into().unwrap()),
                            w.try_into().unwrap(),
                            r.try_into().unwrap(),
                        ) {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let map_string: String = self
            .map
            .clone()
            .into_iter()
            .map(|r| format!("{}\n", r.iter().collect::<String>()))
            .collect();
        write!(f, "{}", map_string)
    }
}

pub struct DayThree {}

impl day::Day for DayThree {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        let m = Map::from_input(input, MAP_SIZE);
        m.calculate_squares_base()
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        let m = Map::from_input(input, MAP_SIZE);

        m.calculate_squares_incl_rotation()
    }
}

#[cfg(test)]
mod tests {
    use crate::day_3::Map;

    #[test]
    fn test_iterations() {
        // assert_eq!(110, iterations(31));
        // assert_eq!(137, iterations(4));
        // assert_eq!(1, iterations(140));
    }

    #[test]
    fn test_display_map() {
        let input: Vec<String> = vec![
            "#..#".to_string(),
            "#.##".to_string(),
            ".##.".to_string(),
            "..#.".to_string(),
        ];

        let m = Map::from_input(input, 4);

        // must display:
        // #..#
        // #.##
        // .##.
        // ..#.
        println!("{}", m)
    }

    #[test]
    fn test_is_square_without_rotation() {
        let input: Vec<String> = vec![
            "#.##".to_string(),
            "#.##".to_string(),
            "###.".to_string(),
            "..#.".to_string(),
        ];

        let m = Map::from_input(input, 4);

        // X.X#
        // #.##
        // X#X.
        // ..#.
        assert_eq!(true, m.is_square((0, 0), 2, 0));
        // #.##
        // #.##
        // ##XX
        // ..XX
        assert_eq!(false, m.is_square((2, 2), 1, 0));
        // #.XX
        // #.XX
        // ###.
        // ..#.
        assert_eq!(true, m.is_square((0, 2), 1, 0))
    }

    #[test]
    fn test_is_square_out_of_bounds() {
        let m = Map::from_input(vec!["##".to_string(), "##".to_string()], 2);
        assert!(!m.is_square((-1, 0), 1, 0));
        assert!(!m.is_square((0, -1), 1, 0));
        assert!(!m.is_square((1, 0), 1, 0));
        assert!(!m.is_square((0, 1), 1, 0));
        assert!(!m.is_square((0, 0), 2, 1));
    }

    #[test]
    fn test_calculate_squares_with_rotation() {
        let input = vec![
            ".#...".to_string(),
            "....#".to_string(),
            ".....".to_string(),
            "#....".to_string(),
            "...#.".to_string(),
        ];
        let m = Map::from_input(input, 5);
        assert_eq!(0, m.calculate_squares_base());
        assert_eq!(1, m.calculate_squares_incl_rotation());

        let input = vec![
            "#.###".to_string(),
            ".##.#".to_string(),
            "##.##".to_string(),
            ".#.#.".to_string(),
            ".##.#".to_string(),
        ];
        let m = Map::from_input(input, 5);
        assert_eq!(5, m.calculate_squares_incl_rotation());

        let input = vec![
            "..#....".to_string(),
            "....#..".to_string(),
            ".#....#".to_string(),
            "...#...".to_string(),
            "#....#.".to_string(),
            "..#....".to_string(),
            "....#..".to_string(),
        ];
        let m = Map::from_input(input, 7);
        assert_eq!(6, m.calculate_squares_incl_rotation());
    }

    #[test]
    fn test_calculate_squares_example_one_square() {
        let input: Vec<String> = vec![
            "#...#".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            "#...#".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(1, m.calculate_squares_base());

        let input: Vec<String> = vec![
            ".#..#".to_string(),
            ".....".to_string(),
            ".....".to_string(),
            ".#..#".to_string(),
            ".....".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(1, m.calculate_squares_base());

        let input: Vec<String> = vec![
            ".....".to_string(),
            ".....".to_string(),
            ".##..".to_string(),
            ".##..".to_string(),
            ".....".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(1, m.calculate_squares_base());

        let input: Vec<String> = vec![
            "#.###".to_string(),
            ".##.#".to_string(),
            "##.##".to_string(),
            ".#.#.".to_string(),
            ".##.#".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(1, m.calculate_squares_base());
    }

    #[test]
    fn test_calculate_squares_example_two_square() {
        let input: Vec<String> = vec![
            "#..#".to_string(),
            ".##.".to_string(),
            ".##.".to_string(),
            "#..#".to_string(),
        ];

        let m = Map::from_input(input, 4);
        assert_eq!(2, m.calculate_squares_base());

        let input: Vec<String> = vec![
            "#...#".to_string(),
            ".....".to_string(),
            "..#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(2, m.calculate_squares_base());

        let input: Vec<String> = vec![
            "#...#..".to_string(),
            ".......".to_string(),
            "..#...#".to_string(),
            ".......".to_string(),
            "#...#..".to_string(),
            ".......".to_string(),
            "..#...#".to_string(),
        ];

        let m = Map::from_input(input, 7);
        assert_eq!(2, m.calculate_squares_base());
    }

    #[test]
    fn test_calculate_squares_example_five_square() {
        let input: Vec<String> = vec![
            "#.#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
            ".....".to_string(),
            "#.#.#".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(5, m.calculate_squares_base());
    }

    #[test]
    fn test_calculate_squares_full() {
        let input: Vec<String> = vec![
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
            "#####".to_string(),
        ];

        let m = Map::from_input(input, 5);
        assert_eq!(30, m.calculate_squares_base());

        let input: Vec<String> = vec![
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
            "#######".to_string(),
        ];

        let m = Map::from_input(input, 7);
        assert_eq!(196, m.calculate_squares_incl_rotation());
    }
}
