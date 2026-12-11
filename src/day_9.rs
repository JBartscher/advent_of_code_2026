use const_format::formatcp;
use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
    path::MAIN_SEPARATOR,
};

use crate::{
    day,
    util::{self, Position, UNIT_DOWN, UNIT_LEFT, UNIT_RIGHT, UNIT_UP},
};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_9", MAIN_SEPARATOR);

//--- Day 9: Peaceful Parlor ---
// The Elves don't actually need a shipment of anything from this ice cream parlor. They just wanted to stop for ice cream.
// You all head inside and start to order when the staff there politely inform you that their soft serve machine is currently broken.
// Seeing the look of dismay on the Elves' faces, you sigh and ask for a screwdriver.
// The inside of the machine is a tangled mess of wires. You locate the mainboard and discover that something has damaged most of the traces! The side with all the components seems fine, so you make a quick sketch of the damaged side (your puzzle input).
// The mainboard uses an unusual design; everything is aligned to a grid. Each position on the grid contains one of the following tiles:
//
// # is an obstruction; no traces can pass through this tile.
// . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
// | is a vertical trace. It connects to the tiles above and below it.
// - is a horizontal trace. It connects to its left and right.
// The last four types of tiles are all corner-shaped traces:
// F connects to the tile below it and the tile to the right.
// 7 connects to the tile below it and the tile to the left.
// L connects to the tile above it and the tile to the right.
// J connects to the tile above it and the tile to the left.
// Every tile on this side of the mainboard is supposed to be either an obstruction or a trace; you just need to figure out what the damaged traces are supposed to be. Fortunately, if you can figure out the traces, the ice cream parlor has a PCB printer you can use to make a replacement mainboard.
//
// You aren't sure why, but on this side of the mainboard, traces always seem to connect in exactly two directions.
// (There are no T-shaped junctions, for example.) With that knowledge, you should be able to work out what some of the damaged traces must be!
// For example:
//      ...#..
//      ......
//      F...F.
//      L..7..
//      ......
//      ...#..
// This mainboard has many damaged traces, but there are a few damaged traces that could only possibly be a single shape. For instance, the top left corner must be an F shape, since there is no trace above it or to its left:
//      F..#..
//      ......
//      F...F.
//      L..7..
//      ......
//      ...#..
// Similarly, the damaged trace just left of the topmost obstruction must be a 7 shape, since it can't connect to anything above it, nor can it connect to an obstruction:
//
//      F.7#..
//      ......
//      F...F.
//      L..7..
//      ......
//      ...#..
// Now, there is enough information to deduce the shape of the trace between those two: it must be a - shape, since there are already two adjacent traces connecting to it:
//
//      F-7#..
//      ......
//      F...F.
//      L..7..
//      ......
//      ...#..
// Continuing in this way, deduce the shape of as many of the damaged traces as you can. In this example, you would end up with this:
//      F-7#F7
//      L.....
//      F..JF.
//      L..7..
//      F.....
//      L-J#LJ
// The Elves are worried about how long the new mainboard will take to print. Each trace requires a different number of microseconds to print:
//
// | takes 2 microseconds to print.
// - takes 3 microseconds to print.
// F takes 5 microseconds to print.
// 7 takes 7 microseconds to print.
// L takes 11 microseconds to print.
// J takes 13 microseconds to print.
// However, these are only the base print times; to find the actual print time of a tile, you need to multiply the base print time by the tile's position factor.
// The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by 1000 for each tile between this tile and the left edge of the board.
// So, the print time of a tile in the top-left corner would be multiplied by a position factor of 1 (1 + 0 + 0), whereas the print time of a tile in the bottom-right corner of a board which is 26 tiles tall and 3 tiles wide would be multiplied by a position factor of 2026 (1 + 25 + 2000).
// (If that bottom-right tile were a J shape, it would take a total of 26338 microseconds (13 * 2026) to print that one trace.)
// You can estimate how long the new mainboard will take to print by adding up the print time of all of the traces you know about so far. (Don't add any time for obstructions or for damaged traces that you can't deduce the shape of.) In the above example, counting the undamaged traces and the traces that you can deduce must be a specific shape, the total print time would be 290521 microseconds.
// This tiny mainboard would take 50104 microseconds to print:
// F-7
// |#|
// L-J
// This larger mainboard has a lot of damaged traces:
// ..........
// .|.F..|...
// ..|....-..
// ...L.F-..J
// L...#...-.
// .....-...|
// ..7#L..|..
// |.........
// ..||..-.-.
// ..........
// After deducing the shapes of as many traces as possible, this resulting mainboard would take 1853455 microseconds to print:
// F7F-.....7
// |||F..|L..
// ..||FJL-..
// ...LJF-..J
// L..7#L..-7
// F..JF-.F7|
// |F7#L..|||
// |||F...JLJ
// ||||..---7
// LJLJL----J
// Deduce the shapes of as many damaged traces as you can on the soft serve machine's mainboard. How many microseconds would it take to print a partially-repaired mainboard with as many traces as you can deduce?
// Answer: 8088006628

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum MapEntity {
    // # is an obstruction; no traces can pass through this tile.
    Obstruction(Position),
    // . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
    DamagedTrace(Position),
    // | is a vertical trace. It connects to the tiles above and below it.
    VerticalTrace(Position),
    // - is a horizontal trace. It connects to its left and right.
    HorizontalTrace(Position),

    // The last four types of tiles are all corner-shaped traces:
    // F connects to the tile below it and the tile to the right.
    DownRightCornerTrace(Position),
    // 7 connects to the tile below it and the tile to the left.
    DownLeftCornerTrace(Position),
    // L connects to the tile above it and the tile to the right.
    UpRightCornerTrace(Position),
    // J connects to the tile above it and the tile to the left.
    UpLeftCornerTrace(Position),
}

impl MapEntity {
    fn position(&self) -> &Position {
        match self {
            MapEntity::Obstruction(position)
            | MapEntity::DamagedTrace(position)
            | MapEntity::VerticalTrace(position)
            | MapEntity::HorizontalTrace(position)
            | MapEntity::DownRightCornerTrace(position)
            | MapEntity::DownLeftCornerTrace(position)
            | MapEntity::UpRightCornerTrace(position)
            | MapEntity::UpLeftCornerTrace(position) => position,
        }
    }

    // Calculate cost of trace MapEntity '.' and '#' cannot have a cost.
    // | takes 2 microseconds to print.
    // - takes 3 microseconds to print.
    // F takes 5 microseconds to print.
    // 7 takes 7 microseconds to print.
    // L takes 11 microseconds to print.
    // J takes 13 microseconds to print.
    fn cost(&self) -> usize {
        match self {
            MapEntity::Obstruction(_) | MapEntity::DamagedTrace(_) => 0,
            MapEntity::VerticalTrace(pos) => 2 * get_positional_cost(pos),
            MapEntity::HorizontalTrace(pos) => 3 * get_positional_cost(pos),
            MapEntity::DownRightCornerTrace(pos) => 5 * get_positional_cost(pos),
            MapEntity::DownLeftCornerTrace(pos) => 7 * get_positional_cost(pos),
            MapEntity::UpRightCornerTrace(pos) => 11 * get_positional_cost(pos),
            MapEntity::UpLeftCornerTrace(pos) => 13 * get_positional_cost(pos),
        }
    }

    fn directions(&self) -> Vec<Position> {
        match self {
            MapEntity::Obstruction(pos) => {
                vec![]
            }
            // not sure if all or nothing is correct here
            MapEntity::DamagedTrace(pos) => {
                vec![
                    pos + &UNIT_UP,
                    pos + &UNIT_DOWN,
                    pos + &UNIT_LEFT,
                    pos + &UNIT_RIGHT,
                ]
            }
            MapEntity::VerticalTrace(pos) => {
                vec![pos + &UNIT_UP, pos + &UNIT_DOWN]
            }
            MapEntity::HorizontalTrace(pos) => {
                vec![pos + &UNIT_LEFT, pos + &UNIT_RIGHT]
            }
            MapEntity::DownRightCornerTrace(pos) => {
                vec![pos + &UNIT_RIGHT, pos + &UNIT_DOWN]
            }
            MapEntity::DownLeftCornerTrace(pos) => {
                vec![pos + &UNIT_LEFT, pos + &UNIT_DOWN]
            }
            MapEntity::UpRightCornerTrace(pos) => {
                vec![pos + &UNIT_UP, pos + &UNIT_RIGHT]
            }
            MapEntity::UpLeftCornerTrace(pos) => {
                vec![pos + &UNIT_UP, pos + &UNIT_LEFT]
            }
        }
    }
}

struct Map {
    entities: HashSet<MapEntity>,
    x_max: usize,
    y_max: usize,
}

impl From<Vec<String>> for Map {
    fn from(value: Vec<String>) -> Map {
        let x_max = value.first().map_or(0, |row| row.chars().count());
        let y_max = value.len();

        Map {
            entities: parse_to_map_entities(value),
            x_max,
            y_max,
        }
    }
}

impl Map {
    fn entity_at(&self, pos: &Position) -> Option<&MapEntity> {
        self.entities.iter().find(|entity| match entity {
            MapEntity::Obstruction(position)
            | MapEntity::DamagedTrace(position)
            | MapEntity::VerticalTrace(position)
            | MapEntity::HorizontalTrace(position)
            | MapEntity::DownRightCornerTrace(position)
            | MapEntity::DownLeftCornerTrace(position)
            | MapEntity::UpRightCornerTrace(position)
            | MapEntity::UpLeftCornerTrace(position) => position == pos,
        })
    }

    fn is_out_of_bounds(&self, pos: &Position) -> bool {
        pos.x < 0 || pos.x >= self.x_max as isize || pos.y < 0 || pos.y >= self.y_max as isize
    }

    fn is_in_bounds(&self, pos: &Position) -> bool {
        !self.is_out_of_bounds(pos)
    }

    fn replace_at(&mut self, at: &Position, with: MapEntity) {
        if self.is_out_of_bounds(at) {
            return;
        }

        self.entities.retain(|entity| entity.position() != at);
        self.entities.insert(with);
    }

    fn connected_to(&self, pos: &Position, unit: &Position) -> bool {
        self.entity_at(&(pos + unit)).is_some_and(|entity| {
            // filter out obstruction or other damaged traces
            !matches!(
                entity,
                MapEntity::Obstruction(_) | MapEntity::DamagedTrace(_)
            ) && entity.directions().contains(pos)
        })
    }

    fn deduce_solution_at(&self, pos: &Position) -> Option<MapEntity> {
        if self.is_out_of_bounds(pos)
            || !matches!(self.entity_at(pos), Some(MapEntity::DamagedTrace(_)))
        {
            return None;
        }

        let candidates = [
            (
                vec![&UNIT_UP, &UNIT_DOWN],
                MapEntity::VerticalTrace(pos.clone()),
            ),
            (
                vec![&UNIT_LEFT, &UNIT_RIGHT],
                MapEntity::HorizontalTrace(pos.clone()),
            ),
            (
                vec![&UNIT_RIGHT, &UNIT_DOWN],
                MapEntity::DownRightCornerTrace(pos.clone()),
            ),
            (
                vec![&UNIT_LEFT, &UNIT_DOWN],
                MapEntity::DownLeftCornerTrace(pos.clone()),
            ),
            (
                vec![&UNIT_UP, &UNIT_RIGHT],
                MapEntity::UpRightCornerTrace(pos.clone()),
            ),
            (
                vec![&UNIT_UP, &UNIT_LEFT],
                MapEntity::UpLeftCornerTrace(pos.clone()),
            ),
        ];

        let mut valid = candidates.into_iter().filter(|(directions, _)| {
            [&UNIT_UP, &UNIT_DOWN, &UNIT_LEFT, &UNIT_RIGHT]
                .into_iter()
                .all(|unit| {
                    let neighbor_pos = pos + unit;
                    let candidate_connects = directions.contains(&unit);

                    if self.is_out_of_bounds(&neighbor_pos) {
                        return !candidate_connects;
                    }

                    match self.entity_at(&neighbor_pos) {
                        Some(MapEntity::Obstruction(_)) => !candidate_connects,
                        Some(MapEntity::DamagedTrace(_)) => true,
                        Some(entity) => {
                            if candidate_connects {
                                entity.directions().contains(pos)
                            } else {
                                !entity.directions().contains(pos)
                            }
                        }
                        None => true,
                    }
                })
        });

        let first = valid.next().map(|(_, entity)| entity);
        if valid.next().is_none() { first } else { None }
    }

    // after we place one tile, we need to recheck it's neighbours
    fn aligable_neighbours_after_change(&self, pos: &Position) -> Vec<Position> {
        let neighbours = vec![
            pos + &UNIT_UP,
            pos + &UNIT_DOWN,
            pos + &UNIT_LEFT,
            pos + &UNIT_RIGHT,
        ];
        neighbours
            .into_iter()
            .filter(|p| {
                self.is_in_bounds(p)
                    && matches!(self.entity_at(p), Some(MapEntity::DamagedTrace(_)))
            })
            .collect()
    }

    fn get_damaged_traces_ref(&self) -> impl Iterator<Item = &MapEntity> {
        self.entities
            .iter()
            .filter(|&e| matches!(e, MapEntity::DamagedTrace { .. }))
            .into_iter()
    }

    // iterate over all DamagedTraces in a queue and finds the ones that have only one possible solution.
    // Can we deduce a unique solution, replace the DamagedTrace with the correct Trace, Add the neighbours that are still DamagedTraces
    // to the back of the queue to check these now potentially solvable postions as well.
    fn deduce_all(&mut self) {
        let mut queue: VecDeque<Position> = self
            .get_damaged_traces_ref()
            .map(|entity| entity.position().clone())
            .collect();
        let mut queued: HashSet<Position> = queue.iter().cloned().collect();

        while let Some(position) = queue.pop_front() {
            queued.remove(&position);
            if let Some(replacement) = self.deduce_solution_at(&position) {
                self.replace_at(&position, replacement);
                for neighbour in self.aligable_neighbours_after_change(&position) {
                    if queued.insert(neighbour.clone()) {
                        queue.push_back(neighbour);
                    }
                }
            }
        }
    }

    fn calculate_cost(&self) -> usize {
        self.entities.clone().into_iter().fold(0, |mut acc, e| {
            acc += e.cost();
            acc
        })
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.y_max {
            for x in 0..self.x_max {
                let pos = Position {
                    x: x as isize,
                    y: y as isize,
                };
                let c = match self.entity_at(&pos) {
                    Some(MapEntity::Obstruction(_)) => '#',
                    Some(MapEntity::DamagedTrace(_)) => '.',
                    Some(MapEntity::VerticalTrace(_)) => '|',
                    Some(MapEntity::HorizontalTrace(_)) => '-',
                    Some(MapEntity::DownRightCornerTrace(_)) => 'F',
                    Some(MapEntity::DownLeftCornerTrace(_)) => '7',
                    Some(MapEntity::UpRightCornerTrace(_)) => 'L',
                    Some(MapEntity::UpLeftCornerTrace(_)) => 'J',
                    None => '.',
                };
                write!(f, "{c}")?;
            }
            if y + 1 < self.y_max {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

fn parse_to_map_entities(input: Vec<String>) -> (HashSet<MapEntity>) {
    let mut entities: HashSet<MapEntity> = HashSet::new();

    for (y, l) in input.iter().enumerate() {
        for (x, c) in l.chars().enumerate() {
            match c {
                '#' => {
                    entities.insert(MapEntity::Obstruction(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '|' => {
                    entities.insert(MapEntity::VerticalTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '-' => {
                    entities.insert(MapEntity::HorizontalTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                'F' => {
                    entities.insert(MapEntity::DownRightCornerTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '7' => {
                    entities.insert(MapEntity::DownLeftCornerTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                'L' => {
                    entities.insert(MapEntity::UpRightCornerTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                'J' => {
                    entities.insert(MapEntity::UpLeftCornerTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '.' => {
                    entities.insert(MapEntity::DamagedTrace(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                unknown => {
                    panic!("this should not happen. Unknown char {}", unknown)
                }
            }
        }
    }

    entities
}

pub struct DayNine {}

fn get_positional_cost(pos: &Position) -> usize {
    1 + pos.y as usize + pos.x as usize * 1000
}

impl day::Day for DayNine {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);

        let mut map = Map::from(input);
        map.deduce_all();
        print!("{}", map);

        map.calculate_cost()
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{Map, MapEntity, get_positional_cost};
    use crate::util::Position;

    #[test]
    fn test_cost_and_positional_factor() {
        let top_left = Position { x: 0, y: 0 };
        assert_eq!(1, get_positional_cost(&top_left));
        assert_eq!(2, MapEntity::VerticalTrace(top_left.clone()).cost());
        assert_eq!(3, MapEntity::HorizontalTrace(top_left.clone()).cost());
        assert_eq!(5, MapEntity::DownRightCornerTrace(top_left.clone()).cost());
        assert_eq!(7, MapEntity::DownLeftCornerTrace(top_left.clone()).cost());
        assert_eq!(11, MapEntity::UpRightCornerTrace(top_left.clone()).cost());
        assert_eq!(13, MapEntity::UpLeftCornerTrace(top_left.clone()).cost());
        assert_eq!(0, MapEntity::Obstruction(top_left.clone()).cost());
        assert_eq!(0, MapEntity::DamagedTrace(top_left).cost());

        let bottom_right = Position { x: 2, y: 25 };
        assert_eq!(2026, get_positional_cost(&bottom_right));
        assert_eq!(26338, MapEntity::UpLeftCornerTrace(bottom_right).cost());
    }

    #[test]
    fn test_deduce_horizontal_solution() {
        let map = Map::from(vec![
            "...".to_string(),
            "-.-".to_string(),
            "...".to_string(),
        ]);
        let pos = Position { x: 1, y: 1 };

        assert_eq!(
            Some(MapEntity::HorizontalTrace(pos.clone())),
            map.deduce_solution_at(&pos),
        );
        assert_eq!(None, map.deduce_solution_at(&Position { x: 0, y: 0 }));
    }

    #[test]
    fn test_map_display() {
        let map = Map::from(vec![
            "F-7".to_string(),
            "|#|".to_string(),
            "L-J".to_string(),
        ]);

        assert_eq!("F-7\n|#|\nL-J", map.to_string());
    }

    #[test]
    fn test_replace_at() {
        let mut map = Map::from(vec![".".to_string(), "#".to_string()]);
        let pos = Position { x: 0, y: 0 };

        map.replace_at(&pos, MapEntity::HorizontalTrace(pos.clone()));

        assert_eq!(
            Some(&MapEntity::HorizontalTrace(pos)),
            map.entity_at(&Position { x: 0, y: 0 })
        );
    }

    #[test]
    fn test_deduce_all_example() {
        let mut map = Map::from(vec![
            "...#..".to_string(),
            "......".to_string(),
            "F...F.".to_string(),
            "L..7..".to_string(),
            "......".to_string(),
            "...#..".to_string(),
        ]);

        map.deduce_all();

        assert_eq!(
            "F-7#F7\n\
             L.....\n\
             F..JF.\n\
             L..7..\n\
             F.....\n\
             L-J#LJ",
            map.to_string(),
        );
    }

        #[test]
    fn test_cost_example() {
        let mut map = Map::from(vec![
            "...#..".to_string(),
            "......".to_string(),
            "F...F.".to_string(),
            "L..7..".to_string(),
            "......".to_string(),
            "...#..".to_string(),
        ]);

        map.deduce_all();
        assert_eq!(290521,  map.calculate_cost())
    }

    #[test]
    fn test_alignable_neighbors_after_change() {
        let map = Map::from(vec![
            "...".to_string(),
            "-.-".to_string(),
            "...".to_string(),
        ]);
        let pos = Position { x: 1, y: 1 };

        assert_eq!(
            vec![Position { x: 1, y: 0 }, Position { x: 1, y: 2 },],
            map.aligable_neighbours_after_change(&pos),
        );
    }
}
