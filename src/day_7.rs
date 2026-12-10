use const_format::formatcp;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder, Rgb, RgbImage};
use regex::Regex;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap, HashSet},
    fmt::Display,
    fs::File,
    ops::{Add, Div, Sub},
    path::MAIN_SEPARATOR,
};

use crate::{day, util};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_7", MAIN_SEPARATOR);

// --- Day 7: Lava Flows ---
// The Elves bring the train to a stop at the base of a large volcano. An entire barrel of quantum uncertainty has been buried here under the ash and volcanic rock for security reasons.
// For additional security reasons (and definitely not just because the Elf responsible for bringing the shovel forgot to bring the shovel), the Elves didn't bring the shovel.
// Fortunately, there is an emergency backup shovel nearby, which can be found by following the very convenient emergency backup shovel location instructions (your puzzle input) that one of the Elves keeps taped to the inside of his hat at all times.
// The location instructions describe a set of 2D locations, each named by a unique sequence of capital letters. The locations are described in the following ways:
//
// X is at 123,456 means that location X is at coordinates 123,456.
// Y is -2,+8 from X means that location Y's coordinates can be found by starting at location X and then going -2,+8 from there. (So, if X were at 123,456, then Y would be at 121,464.)
// Z is between X and Y means that location Z is exactly halfway between locations X and Y. (So, if X were at 123,456 and Y were at 121,464, then Z would be at 122,460.)
// For example:

// A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B
// You can find the SHOVEL by following the instructions as necessary:

// SHOVEL is between F and C. F is at 9960,13817, but C is unknown.
// C is -91,+60 from D, but the location of D is unknown.
// D is between E (at 10379,13888) and B (unknown).
// B is +17,-161 from A (which is at 10606,13707). So, B must be at 10623,13546.
// Now that B and E are known, D must be exactly halfway between them at 10501,13717.
// That means C must be at 10410,13777 (-91,+60 from D).
// Since SHOVEL is exactly halfway between F (9960,13817) and C, SHOVEL must be at 10185,13797.
// So, in this example, the SHOVEL is at 10185,13797.

// As he hands you the document from the inside of his hat, the Elf warns you to be careful; there are a lot of extra unrelated instructions in there for non-shovel things. What are the coordinates of the SHOVEL?
// Answer: 18360,14915
//
// --- Part Two ---
// The Elves excitedly locate the shovel under a pile of excellent metamorphic rocks! Unfortunately, there's another problem.
// As an even further layer of security, the Elves also don't actually know where the barrel of quantum uncertainty was buried.
// Fortunately, the Elf who gave you the instructions remembers one important detail: they buried it under a giant X.
// Check your location instructions again. What are the coordinates of the X?

pub struct DaySeven {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    x: f64,
    y: f64,
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Add for Coordinate {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coordinate {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.x,
        }
    }
}

impl Div<f64> for Coordinate {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::Output {
            x: self.x.div(rhs),
            y: self.y.div(rhs),
        }
    }
}

pub struct BackupShovelLocations {
    pub locations: HashMap<String, Coordinate>,
}

#[derive(Debug, Clone, PartialEq)]
struct Expression {
    x: f64,
    y: f64,
    unknowns: BTreeMap<String, f64>,
}

impl Expression {
    fn constant(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            unknowns: BTreeMap::new(),
        }
    }

    fn unknown(key: &str) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            unknowns: BTreeMap::from([(key.to_string(), 1.0)]),
        }
    }

    fn add(&self, other: &Self, factor: f64) -> Self {
        let mut unknowns = self.unknowns.clone();
        for (key, coefficient) in &other.unknowns {
            let sum = unknowns.get(key).copied().unwrap_or(0.0) + factor * coefficient;
            if sum.abs() < f64::EPSILON {
                unknowns.remove(key);
            } else {
                unknowns.insert(key.clone(), sum);
            }
        }

        Self {
            x: self.x + factor * other.x,
            y: self.y + factor * other.y,
            unknowns,
        }
    }

    fn scale(&self, factor: f64) -> Self {
        Self::constant(0.0, 0.0).add(self, factor)
    }
}

impl BackupShovelLocations {
    fn create_map_image(&self) -> &'static str {
        const OUTPUT_PATH: &str = "day_7_map.png";
        const MARGIN: u32 = 24;
        const MAX_SIZE: u32 = 4096;
        const POINT_RADIUS: u32 = 2;

        let (min_x, max_x, min_y, max_y) = self.locations.values().fold(
            (
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ),
            |(min_x, max_x, min_y, max_y), coordinate| {
                (
                    min_x.min(coordinate.x),
                    max_x.max(coordinate.x),
                    min_y.min(coordinate.y),
                    max_y.max(coordinate.y),
                )
            },
        );
        assert!(
            !self.locations.is_empty(),
            "cannot create a map without locations"
        );

        let x_span = max_x - min_x;
        let y_span = max_y - min_y;
        let available_size = (MAX_SIZE - MARGIN * 2) as f64;
        let scale = (available_size / x_span.max(y_span).max(1.0)).min(1.0);
        let width = (x_span * scale).round() as u32 + MARGIN * 2 + 1;
        let height = (y_span * scale).round() as u32 + MARGIN * 2 + 1;
        let mut image = RgbImage::from_pixel(width, height, Rgb([255, 255, 255]));

        for (key, coordinate) in &self.locations {
            let x = MARGIN + ((coordinate.x - min_x) * scale).round() as u32;
            let y = MARGIN + ((max_y - coordinate.y) * scale).round() as u32;
            let (radius, color) = if key == "X" {
                (POINT_RADIUS * 3, Rgb([220, 0, 0]))
            } else {
                (POINT_RADIUS, Rgb([0, 0, 0]))
            };

            for pixel_y in y.saturating_sub(radius)..=(y + radius).min(height - 1) {
                for pixel_x in x.saturating_sub(radius)..=(x + radius).min(width - 1) {
                    image.put_pixel(pixel_x, pixel_y, color);
                }
            }
        }

        let output = File::create(OUTPUT_PATH).expect("could not create map image");
        PngEncoder::new(output)
            .write_image(image.as_raw(), width, height, ExtendedColorType::Rgb8)
            .expect("could not encode map image");

        OUTPUT_PATH
    }

    fn hydrate_locations(&mut self, input: Vec<RawInputLine>) {
        let mut instructions: HashMap<String, Vec<RawInputLine>> = HashMap::new();
        for line in input {
            instructions.entry(line.key()).or_default().push(line);
        }

        let keys: Vec<String> = instructions.keys().cloned().collect();
        for key in keys {
            self.resolve_location(&key, &instructions, &mut HashSet::new());
        }
    }

    fn hydrate_symbolic_locations(&mut self, input: Vec<RawInputLine>) {
        let mut instructions: HashMap<String, Vec<RawInputLine>> = HashMap::new();
        for line in input {
            instructions.entry(line.key()).or_default().push(line);
        }

        let mut expression_cache = HashMap::new();
        let keys: Vec<String> = instructions.keys().cloned().collect();
        for key in &keys {
            self.expression_for_key(
                key,
                &instructions,
                &mut expression_cache,
                &mut HashSet::new(),
            );
        }

        let mut equations = Vec::new();
        for candidates in instructions.values() {
            if candidates.len() < 2 {
                continue;
            }

            let first = self.instruction_expression(
                &candidates[0],
                &instructions,
                &mut expression_cache,
                &mut HashSet::new(),
            );
            for candidate in &candidates[1..] {
                let alternative = self.instruction_expression(
                    candidate,
                    &instructions,
                    &mut expression_cache,
                    &mut HashSet::new(),
                );
                equations.push(first.add(&alternative, -1.0));
            }
        }

        let mut solved_unknowns = BTreeMap::new();
        for _ in 0..=instructions.len() {
            let mut made_progress = false;
            for equation in &equations {
                let expanded =
                    Self::expand_expression(equation, &solved_unknowns, &mut HashSet::new());
                let Some((unknown_id, coefficient)) = expanded
                    .unknowns
                    .iter()
                    .next()
                    .map(|(id, value)| (id.clone(), *value))
                else {
                    continue;
                };

                let mut rest = expanded;
                rest.unknowns.remove(&unknown_id);
                solved_unknowns.insert(unknown_id, rest.scale(-1.0 / coefficient));
                made_progress = true;
            }
            if !made_progress {
                break;
            }
        }

        for (key, expression) in expression_cache {
            let expanded =
                Self::expand_expression(&expression, &solved_unknowns, &mut HashSet::new());
            if !expanded.unknowns.is_empty() {
                continue;
            }

            let coordinate = Self::expression_coordinate(&expanded);
            self.locations.insert(key, coordinate);
        }
    }

    fn expression_for_key(
        &self,
        key: &str,
        instructions: &HashMap<String, Vec<RawInputLine>>,
        cache: &mut HashMap<String, Expression>,
        visiting: &mut HashSet<String>,
    ) -> Expression {
        if let Some(expression) = cache.get(key) {
            return expression.clone();
        }
        if !visiting.insert(key.to_string()) {
            return Expression::unknown(key);
        }

        let expression = match instructions
            .get(key)
            .and_then(|candidates| candidates.first())
        {
            Some(instruction) => {
                self.instruction_expression(instruction, instructions, cache, visiting)
            }
            None => Expression::unknown(key),
        };
        visiting.remove(key);
        cache.insert(key.to_string(), expression.clone());
        expression
    }

    fn instruction_expression(
        &self,
        input_line: &RawInputLine,
        instructions: &HashMap<String, Vec<RawInputLine>>,
        cache: &mut HashMap<String, Expression>,
        visiting: &mut HashSet<String>,
    ) -> Expression {
        if let Some(captures) = Regex::new(r"is at (-?\d+),(-?\d+)$")
            .expect("absolute-location regex should be valid")
            .captures(&input_line.0)
        {
            return Expression::constant(
                captures[1].parse().expect("x coordinate should be numeric"),
                captures[2].parse().expect("y coordinate should be numeric"),
            );
        }

        if let Some(captures) = Regex::new(r"is between ([A-Z]+) and ([A-Z]+)$")
            .expect("between-locations regex should be valid")
            .captures(&input_line.0)
        {
            let a = self.expression_for_key(&captures[1], instructions, cache, visiting);
            let b = self.expression_for_key(&captures[2], instructions, cache, visiting);
            return a.add(&b, 1.0).scale(0.5);
        }

        if let Some(captures) = Regex::new(r"is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$")
            .expect("relative-location regex should be valid")
            .captures(&input_line.0)
        {
            let dependency = self.expression_for_key(&captures[3], instructions, cache, visiting);
            let offset = Expression::constant(
                captures[1].parse().expect("x transform should be numeric"),
                captures[2].parse().expect("y transform should be numeric"),
            );
            return dependency.add(&offset, 1.0);
        }

        panic!("unknown location instruction: {}", input_line.0);
    }

    fn expand_expression(
        expression: &Expression,
        solved_unknowns: &BTreeMap<String, Expression>,
        expanding: &mut HashSet<String>,
    ) -> Expression {
        let mut result = Expression::constant(expression.x, expression.y);
        for (key, coefficient) in &expression.unknowns {
            let unknown = if let Some(solved) = solved_unknowns.get(key) {
                if expanding.insert(key.clone()) {
                    let expanded = Self::expand_expression(solved, solved_unknowns, expanding);
                    expanding.remove(key);
                    expanded
                } else {
                    Expression::unknown(key)
                }
            } else {
                Expression::unknown(key)
            };
            result = result.add(&unknown, *coefficient);
        }
        result
    }

    fn expression_coordinate(expression: &Expression) -> Coordinate {
        Coordinate {
            x: expression.x,
            y: expression.y,
        }
    }

    fn resolve_location(
        &mut self,
        key: &str,
        instructions: &HashMap<String, Vec<RawInputLine>>,
        resolving: &mut HashSet<String>,
    ) -> Option<Coordinate> {
        if let Some(coordinate) = self.locations.get(key) {
            return Some(*coordinate);
        }
        if !resolving.insert(key.to_string()) {
            return None;
        }

        let candidates = instructions.get(key).cloned().unwrap_or_default();
        for input_line in candidates {
            let dependencies = input_line.dependencies();
            let dependencies_resolved = dependencies.iter().all(|dependency| {
                self.resolve_location(dependency, instructions, resolving)
                    .is_some()
            });

            if dependencies_resolved {
                let coordinate = self.match_parse_function(input_line);
                self.locations.insert(key.to_string(), coordinate);
                resolving.remove(key);
                return Some(coordinate);
            }
        }

        resolving.remove(key);
        None
    }

    fn match_parse_function(&self, input_line: RawInputLine) -> Coordinate {
        if input_line.0.contains(" is at ") {
            self.parse_at_cord(input_line)
        } else if input_line.0.contains(" is between ") {
            self.parse_between_cord(input_line)
        } else if input_line.0.contains(" from ") {
            self.parse_from_cord(input_line)
        } else {
            panic!("unknown location instruction: {}", input_line.0);
        }
    }

    fn get_coordinate_between_locations(&self, a: &String, b: &String) -> Coordinate {
        let a_cord = self
            .locations
            .get(a)
            .expect("at this point a should have a Coordinate");
        let b_cord = self
            .locations
            .get(b)
            .expect("at this point b should have a Coordinate");

        Coordinate {
            x: (a_cord.x + b_cord.x) / 2.0,
            y: (a_cord.y + b_cord.y) / 2.0,
        }
    }

    fn translate_coord(&self, a: &String, transform: Coordinate) -> Coordinate {
        let a_cord = self
            .locations
            .get(a)
            .expect("at this point a should have a Coordinate");
        *a_cord + transform
    }
    // takes a string like 'GCRH is at 18559,15149' and extracts the numbers at the end into a Coordinate
    fn parse_at_cord(&self, input_line: RawInputLine) -> Coordinate {
        let coordinate_pattern =
            Regex::new(r"([+-]?\d+),([+-]?\d+)").expect("coordinate regex should be valid");
        let captures = coordinate_pattern
            .captures(&input_line.0)
            .expect("input line should end with a coordinate pair");

        Coordinate {
            x: captures[1]
                .parse()
                .expect("x coordinate should be an integer"),
            y: captures[2]
                .parse()
                .expect("y coordinate should be an integer"),
        }
    }

    // takes a string like 'QRQCMP is between JGG and GNCGPB' and extracts the two later keys, looks into the locations hashmap and calculates the Cooridnate for key at the start
    fn parse_between_cord(&self, input_line: RawInputLine) -> Coordinate {
        let locations_pattern = Regex::new(r"is between ([A-Z]+) and ([A-Z]+)$")
            .expect("between-locations regex should be valid");
        let captures = locations_pattern
            .captures(&input_line.0)
            .expect("input line should end with two location names");
        let a = captures[1].to_string();
        let b = captures[2].to_string();

        self.get_coordinate_between_locations(&a, &b)
    }

    // takes a string like 'PMGR is -268,+65 from TPW' and extracts the later keys, looks into the locations hashmap and calculates the Cooridnate for key at the start with the transform in the string (-268,+65)
    fn parse_from_cord(&self, input_line: RawInputLine) -> Coordinate {
        let transform_pattern = Regex::new(r"is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$")
            .expect("from-locations regex should be valid");
        let captures = transform_pattern
            .captures(&input_line.0)
            .expect("input line should contain a transform and source location");
        let transform = Coordinate {
            x: captures[1]
                .parse()
                .expect("x transform should be an integer"),
            y: captures[2]
                .parse()
                .expect("y transform should be an integer"),
        };
        let source = captures[3].to_string();

        self.translate_coord(&source, transform)
    }
}

#[derive(Debug, Clone, Eq)]
pub struct RawInputLine(String);

impl From<String> for RawInputLine {
    fn from(input: String) -> Self {
        RawInputLine(input)
    }
}

impl RawInputLine {
    fn key(&self) -> String {
        let idx = self.0.find(' ').unwrap();
        let mut key = self.0.clone();
        _ = key.split_off(idx);
        key
    }

    fn dependencies(&self) -> Vec<String> {
        if let Some(captures) = Regex::new(r"is between ([A-Z]+) and ([A-Z]+)$")
            .expect("between-locations regex should be valid")
            .captures(&self.0)
        {
            return vec![captures[1].to_string(), captures[2].to_string()];
        }

        if let Some(captures) = Regex::new(r" from ([A-Z]+)$")
            .expect("source-location regex should be valid")
            .captures(&self.0)
        {
            return vec![captures[1].to_string()];
        }

        Vec::new()
    }
}

impl Ord for RawInputLine {
    fn cmp(&self, other: &Self) -> Ordering {
        // between > rest
        if self.0.contains("is between") && !other.0.contains("is between") {
            return Ordering::Greater;
        }
        // at < rest
        if self.0.contains("is at") && !other.0.contains("is at") {
            return Ordering::Less;
        }

        // self is middle, other is smaller
        if self.0.contains("from") && other.0.contains("is between") {
            return Ordering::Less;
        }
        // self is middle, other is smaller
        if self.0.contains("from") && other.0.contains("is at") {
            return Ordering::Greater;
        }

        Ordering::Equal
    }
}

impl PartialOrd for RawInputLine {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for RawInputLine {
    fn eq(&self, other: &Self) -> bool {
        self.0.contains("is at") && other.0.contains("is at")
            || self.0.contains("is between") && other.0.contains("is between")
            || self.0.contains("from") && other.0.contains("from")
    }
}

impl day::Day for DaySeven {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);

        let raw_input: Vec<RawInputLine> = input.into_iter().map(|s| s.into()).collect();

        // dbg!(&raw_input);
        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        shovel_locations.hydrate_locations(raw_input);

        let result = shovel_locations
            .locations
            .get("SHOVEL")
            .expect("SHOVEL should be in result");

        *result
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);

        let raw_input: Vec<RawInputLine> = input.into_iter().map(|s| s.into()).collect();

        // dbg!(&raw_input);
        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        shovel_locations.hydrate_symbolic_locations(raw_input);

        shovel_locations.create_map_image();

        *shovel_locations
            .locations
            .get("X")
            .expect("X should be solvable from the location equations")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::day_7::{BackupShovelLocations, Coordinate, RawInputLine};

    #[test]
    fn test_input_SHOVEL() {
        let input = vec![
            "A is at 10606,13707".to_string(),
            "B is +17,-161 from A".to_string(),
            "C is -91,+60 from D".to_string(),
            "E is at 10379,13888".to_string(),
            "G is +0,-0 from H".to_string(),
            "SHOVEL is between F and C".to_string(),
            "F is at 9960,13817".to_string(),
            "D is between E and B".to_string(),
        ];
        let mut raw_input: Vec<RawInputLine> = input.into_iter().map(|s| s.into()).collect();
        raw_input.sort();

        dbg!(&raw_input);

        let expected_location = Coordinate {
            x: 10185.0,
            y: 13797.0,
        };

        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        shovel_locations.hydrate_locations(raw_input);

        let actual_location = shovel_locations
            .locations
            .get("SHOVEL")
            .expect("SHOVEL should be in result");

        assert_eq!(expected_location, *actual_location,);
    }

    #[test]
    fn test_parse_at_cords() {
        let locations = BackupShovelLocations {
            locations: HashMap::new(),
        };

        assert_eq!(
            Coordinate {
                x: 18559.0,
                y: 15149.0,
            },
            locations.parse_at_cord(RawInputLine::from("GCRH is at 18559,15149".to_string()),),
        );
        assert_eq!(
            Coordinate { x: -91.0, y: 60.0 },
            locations.parse_at_cord(RawInputLine::from("C is -91,+60 from D".to_string()),),
        );
    }

    #[test]
    fn test_parse_from_cords() {
        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        shovel_locations
            .locations
            .insert("TPW".to_string(), Coordinate { x: 500.0, y: 100.0 });

        assert_eq!(
            Coordinate { x: 232.0, y: 165.0 },
            shovel_locations
                .parse_from_cord(RawInputLine::from("PMGR is -268,+65 from TPW".to_string(),)),
        );
    }

    #[test]
    fn test_parse_between_cords() {
        let locations = HashMap::from([
            ("JGG".to_string(), Coordinate { x: 100.0, y: 200.0 }),
            ("GNCGPB".to_string(), Coordinate { x: 120.0, y: 220.0 }),
        ]);
        let shovel_locations = BackupShovelLocations { locations };

        assert_eq!(
            Coordinate { x: 110.0, y: 210.0 },
            shovel_locations.parse_between_cord(RawInputLine::from(
                "QRQCMP is between JGG and GNCGPB".to_string(),
            )),
        );
    }

    #[test]
    fn test_hydrate_locations_uses_matching_parser() {
        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        let input = vec![
            RawInputLine::from("D is -5,+2 from C".to_string()),
            RawInputLine::from("C is between A and B".to_string()),
            RawInputLine::from("B is at 30,40".to_string()),
            RawInputLine::from("A is at 10,20".to_string()),
            RawInputLine::from("G is +0,+0 from MISSING".to_string()),
        ];

        shovel_locations.hydrate_locations(input);

        assert_eq!(
            Some(&Coordinate { x: 10.0, y: 20.0 }),
            shovel_locations.locations.get("A"),
        );
        assert_eq!(
            Some(&Coordinate { x: 20.0, y: 30.0 }),
            shovel_locations.locations.get("C"),
        );
        assert_eq!(
            Some(&Coordinate { x: 15.0, y: 32.0 }),
            shovel_locations.locations.get("D"),
        );
        assert!(!shovel_locations.locations.contains_key("G"));
    }

    #[test]
    fn test_hydrate_symbolic_locations_solves_missing_key() {
        let mut shovel_locations = BackupShovelLocations {
            locations: HashMap::new(),
        };
        let input = vec![
            RawInputLine::from("A is at 0,0".to_string()),
            RawInputLine::from("B is +10,+20 from X".to_string()),
            RawInputLine::from("C is between A and B".to_string()),
            RawInputLine::from("C is at 15,30".to_string()),
        ];

        shovel_locations.hydrate_symbolic_locations(input);

        assert_eq!(
            Some(&Coordinate { x: 20.0, y: 40.0 }),
            shovel_locations.locations.get("X"),
        );
        assert_eq!(
            Some(&Coordinate { x: 30.0, y: 60.0 }),
            shovel_locations.locations.get("B"),
        );
        assert_eq!(
            Some(&Coordinate { x: 15.0, y: 30.0 }),
            shovel_locations.locations.get("C"),
        );
    }

    #[test]
    fn test_order() {
        // EQ
        assert!(
            RawInputLine("A is at 10606,13707".to_string())
                == RawInputLine("F is at 9960,13817".to_string())
        );
        assert!(
            RawInputLine("B is +17,-161 from A".to_string())
                == RawInputLine("C is -91,+60 from D".to_string())
        );
        assert!(
            RawInputLine("SHOVEL is between F and C".to_string())
                == RawInputLine("D is between E and B".to_string())
        );

        // AT < FROM
        assert!(
            RawInputLine("A is at 10606,13707".to_string())
                < RawInputLine("C is -91,+60 from D".to_string())
        );
        // AT < BETWEEN
        assert!(
            RawInputLine("A is at 10606,13707".to_string())
                < RawInputLine("SHOVEL is between F and C".to_string())
        );

        // FROM < BETWEEN
        assert!(
            RawInputLine("C is -91,+60 from D".to_string())
                < RawInputLine("SHOVEL is between F and C".to_string())
        );
    }

    #[test]
    fn test_order_input() {
        let input = vec![
            "A is at 10606,13707".to_string(),
            "B is +17,-161 from A".to_string(),
            "C is -91,+60 from D".to_string(),
            "E is at 10379,13888".to_string(),
            "G is +0,-0 from H".to_string(),
            "SHOVEL is between F and C".to_string(),
            "F is at 9960,13817".to_string(),
            "D is between E and B".to_string(),
        ];

        let mut raw_input: Vec<RawInputLine> = input.into_iter().map(|s| s.into()).collect();

        raw_input.sort();

        let expected_output = vec![
            RawInputLine("A is at 10606,13707".to_string()),
            RawInputLine("E is at 10379,13888".to_string()),
            RawInputLine("F is at 9960,13817".to_string()),
            RawInputLine("C is -91,+60 from D".to_string()),
            RawInputLine("B is +17,-161 from A".to_string()),
            RawInputLine("G is +0,-0 from H".to_string()),
            RawInputLine("SHOVEL is between F and C".to_string()),
            RawInputLine("D is between E and B".to_string()),
        ];

        assert_eq!(expected_output, raw_input);
    }
}
