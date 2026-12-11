use std::fs::File;
use std::io;
use std::io::{BufRead, Read};
use std::ops::{Add, Sub};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

pub fn read_complete_input(path: &str) -> Result<String, std::string::FromUtf8Error> {
    let mut file_buf = Vec::new();

    File::open(path)
        .unwrap()
        .read_to_end(&mut file_buf)
        .unwrap();

    String::from_utf8(file_buf)
}

pub fn read_input_with_custom_parser(path: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    result
}

pub fn read_input_into_string_vec(path: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    if let Ok(lines) = read_lines(path) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.flatten() {
            // dbg!(&line);
            result.push(line);
        }
    }

    result
}

pub const UNIT_LEFT: Position = Position { x: -1, y: 0 };
pub const UNIT_RIGHT: Position = Position { x: 1, y: 0 };
pub const UNIT_UP: Position = Position { x: 0, y: -1 };
pub const UNIT_DOWN: Position = Position { x: 0, y: 1 };

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Position {
    pub x: isize,
    pub y: isize,
}

impl Add for Position {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add for &Position {
    type Output = Position;

    fn add(self, rhs: &Position) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Position {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.x,
        }
    }
}

impl Sub for &Position {
    type Output = Position;

    fn sub(self, rhs: &Position) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.x,
        }
    }
}

const X: Position = Position { x: 1, y: 0 };
const NEG_X: Position = Position { x: -1, y: 0 };
const Y: Position = Position { x: 0, y: 1 };
const NEG_Y: Position = Position { x: 0, y: -1 };

#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Direction {
    East,
    West,
    South,
    North,
}

impl Position {
    pub fn distance(&self, other: &Position) -> u32 {
        (self.x.abs_diff(other.x) + self.y.abs_diff(other.y)) as u32
    }

    pub fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
