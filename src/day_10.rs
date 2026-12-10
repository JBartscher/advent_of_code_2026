use const_format::formatcp;
use pathfinding::prelude::{astar_bag, dijkstra};
use std::{collections::HashSet, fmt::Display, path::MAIN_SEPARATOR, usize};

use crate::{
    day,
    util::{self, Position},
};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_10", MAIN_SEPARATOR);

// --- Day 10: Icy Expanse ---
// The train comes to rest alongside a large frozen lake. The thick layer of ice makes the lakebed an ideal location for harvesting time crystals, which are absolutely critical for...
//  actually, nobody seems to know what they're for. But you apparently need a lot of them.
// The time crystals are harvested by groups of robots; to prevent interference, each group of robots is isolated from the others.
//  Before time crystals can be safely collected from a particular group of robots, all of the robots need to be simultaneously safe in specially-shielded shelters.
// Each robot's area is mildly labyrinthian; after hearing stories of your adventures on Neptune, the Elves have asked if you can help navigate the robots to safety.
// They would like to minimize the amount of time that the delicate harvesting operations are disrupted.
// Fortunately, the Elves already have a complete map of the region managed by each group of robots (your puzzle input).
// Regions are separated by blank lines; each region consists of paths (.), crystals (#), robots (@), and shelters (S).
// (Robots are shown in their starting position; each robot starts on a path tile.)
// For example:
//     ###################
//     #@#...#@....#@....#
//     #.#.#.#.###.#.#####
//     #...#.#.#.#.#.#...#
//     #.#####.#.#.#.#.#.#
//     #....S#...#S#...#S#
//     ###################
//
//     #########################
//     #@..#.#@....#@..#.#@....#
//     #.###.#.#####.#.#.#####.#
//     #.....#.#...#.#.#.#.#...#
//     #####.#.#.###.###.#.#.###
//     #....S#....S#....S#....S#
//     #########################
//
//     #########################
//     #@..#...#@....#.#@......#
//     #.#.#.#.#.#####.#.#.#####
//     #.#...#.#.#.....#.#.....#
//     #.#######.#.###.#.#####.#
//     #...#...#.#...#.#.#...#.#
//     #.#.#.###.###.#.#.###.#.#
//     #.#....S#.....#S#...#..S#
//     #########################
// As many times as you need to, you can send any single robot an instruction to move up, down, left, or right.
// For each region, you need to determine the fewest instructions required to move all robots onto a shelter.
// Robots may only occupy paths or shelters; they will never move onto crystals, as doing so would disrupt them.
// Two robots may not simultaneously occupy the same path or shelter.
// Consider the first region in the above example:
//     ###################
//     #@#...#@....#@....#
//     #.#.#.#.###.#.#####
//     #...#.#.#.#.#.#...#
//     #.#####.#.#.#.#.#.#
//     #....S#...#S#...#S#
//     ###################
// This region contains three robots and three shelters.
// The fewest instructions required to place all three robots in separate shelters is 28; one way to do this is:
//     The leftmost robot can move to a shelter in 8 instructions: DDDDRRRR
//     The middle robot can move to a shelter in 8 instructions: RRRRDDDD
//     The last robot can move to a shelter in 12 instructions: DDDDRRUURRDD
//     The second region contains four robots. The fewest instructions required to place all four robots in shelters is 36.
// The third region contains three robots. The fewest instructions required to place all three robots in shelters is 48.
// Due to issues with signal interference, the Elves need to know what you get if you multiply together the minimum instructions required for each region.
// In this example, this product is 28 * 36 * 48 = 48384.
// For each region, determine the minimum number of instructions required to move every robot in that region into its own shelter.
// What do you get if you multiply these values together?
// Answer:

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum MapEntity {
    Shelter(Position),
    Crystal(Position),
    Robot(Position),
}

impl MapEntity {
    fn position(&self) -> &Position {
        match self {
            MapEntity::Shelter(position)
            | MapEntity::Crystal(position)
            | MapEntity::Robot(position) => position,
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
    fn get_robots_ref(&self) -> impl Iterator<Item = &MapEntity> {
        self.entities
            .iter()
            .filter(|&e| matches!(e, MapEntity::Robot { .. }))
            .into_iter()
    }
    fn get_shelters_ref(&self) -> impl Iterator<Item = &MapEntity> {
        self.entities
            .iter()
            .filter(|&e| matches!(e, MapEntity::Shelter { .. }))
            .into_iter()
    }

    // return robot, shelter and length of shortest current path
    fn shortest_current_path(&self) -> Option<(MapEntity, MapEntity, usize)> {
        let mut shortest_path = None;

        for robot in self.get_robots_ref() {
            for shelter in self.get_shelters_ref() {
                if let Some((_, path_len)) = dijkstra(
                    robot.position(),
                    |position| next_possitions(position, self),
                    |position| position == shelter.position(),
                ) {
                    if shortest_path
                        .as_ref()
                        .map_or(true, |(_, _, shortest_len)| path_len < *shortest_len)
                    {
                        shortest_path = Some((robot.clone(), shelter.clone(), path_len));
                    }
                }
            }
        }

        shortest_path
    }

    fn remove_entity(&mut self, entity: &MapEntity) -> bool {
        self.entities.remove(entity)
    }

    fn remove_entity_at(&mut self, pos: &Position) {
        self.entities.retain(|entity| match entity {
            MapEntity::Shelter(entity_pos)
            | MapEntity::Crystal(entity_pos)
            | MapEntity::Robot(entity_pos) => entity_pos != pos,
        });
    }

    fn entity_at(&self, pos: &Position) -> Option<MapEntity> {
        self.entities
            .iter()
            .find(|entity| match entity {
                MapEntity::Shelter(entity_pos)
                | MapEntity::Crystal(entity_pos)
                | MapEntity::Robot(entity_pos) => entity_pos == pos,
            })
            .cloned()
    }

    fn calculate_travel_distance(&mut self) -> usize {
        let mut distance = 0;
        while true {
            if let Some((r, s, d)) = self.shortest_current_path() {
                dbg!(&r);
                dbg!(&s);
                dbg!(&d);
                distance += d;
                self.remove_entity(&r);
                self.remove_entity(&s);
            } else {
                break;
            }
        }
        distance
    }
}

fn parse_to_map_entities(input: Vec<String>) -> (HashSet<MapEntity>) {
    let mut entities: HashSet<MapEntity> = HashSet::new();

    for (y, l) in input.iter().enumerate() {
        for (x, c) in l.chars().enumerate() {
            match c {
                '#' => {
                    entities.insert(MapEntity::Crystal(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                'S' => {
                    entities.insert(MapEntity::Shelter(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '@' => {
                    entities.insert(MapEntity::Robot(Position {
                        x: x as isize,
                        y: y as isize,
                    }));
                }
                '.' => {
                    // empty field do nothing
                }
                unknown => {
                    panic!("this should not happen. Unknown char {}", unknown)
                }
            }
        }
    }

    entities
}

fn next_possitions(pos: &Position, map: &Map) -> Vec<(Position, usize)> {
    let possible_positions: Vec<Position> = vec![
        pos.add(&Position { x: 1, y: 0 }),
        pos.add(&Position { x: -1, y: 0 }),
        pos.add(&Position { x: 0, y: 1 }),
        pos.add(&Position { x: 0, y: -1 }),
    ];

    possible_positions
        .into_iter()
        // filter out of bounds
        .filter(|p| (p.x > 0 && p.x < map.x_max as isize) && (p.y > 0 && p.y < map.y_max as isize))
        // filter out already occupied postions, only shelters are still valid
        .filter(|p| {
            if let Some(e) = map.entity_at(p) {
                matches!(e, MapEntity::Shelter { .. })
            } else {
                true
            }
        })
        .map(|position| (position, 1))
        .collect()
}

// fn success_fn = |p| *p == GOAL;

pub struct DayTen {}

impl day::Day for DayTen {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        let regions = input
            .split(|line| line.trim().is_empty())
            .filter(|region| !region.is_empty());

        regions
            .map(|region| {
                let mut map = Map::from(region.to_vec());
                map.calculate_travel_distance()
            })
            .product::<usize>()
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        0
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::{
        day_10::{Map, MapEntity, next_possitions, parse_to_map_entities},
        util::Position,
    };

    #[test]
    fn test_calculate_travel_distance() {
        let input = vec![
            "###################".to_string(),
            "#@#...#@....#@....#".to_string(),
            "#.#.#.#.###.#.#####".to_string(),
            "#...#.#.#.#.#.#...#".to_string(),
            "#.#####.#.#.#.#.#.#".to_string(),
            "#....S#...#S#...#S#".to_string(),
            "###################".to_string(),
        ];

        let mut test_map = Map::from(input);
        assert_eq!(28, test_map.calculate_travel_distance())
    }

    #[test]
    fn test_build_maze() {
        let input = vec![
            "########".to_string(),
            "#@#....#".to_string(),
            "#.#....#".to_string(),
            "#....#S#".to_string(),
            "########".to_string(),
        ];

        let mut expected_result = HashSet::new();
        // Crystal L wall
        expected_result.insert(MapEntity::Crystal(Position { x: 0, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 0, y: 1 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 0, y: 2 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 0, y: 3 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 0, y: 4 }));
        // Crystal R wall
        expected_result.insert(MapEntity::Crystal(Position { x: 7, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 7, y: 1 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 7, y: 2 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 7, y: 3 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 7, y: 4 }));
        // Crystal T wall
        expected_result.insert(MapEntity::Crystal(Position { x: 1, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 2, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 3, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 4, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 5, y: 0 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 6, y: 0 }));
        // Crystal B wall
        expected_result.insert(MapEntity::Crystal(Position { x: 1, y: 4 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 2, y: 4 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 3, y: 4 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 4, y: 4 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 5, y: 4 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 6, y: 4 }));
        // Crystal in field
        expected_result.insert(MapEntity::Crystal(Position { x: 2, y: 1 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 2, y: 2 }));
        expected_result.insert(MapEntity::Crystal(Position { x: 5, y: 3 }));
        // Robot
        expected_result.insert(MapEntity::Robot(Position { x: 1, y: 1 }));
        // Shelter
        expected_result.insert(MapEntity::Shelter(Position { x: 6, y: 3 }));

        let actual_result = parse_to_map_entities(input);
        assert_eq!(expected_result, actual_result);
    }

    #[test]
    fn test_entity_at() {
        let map = Map {
            entities: parse_to_map_entities(vec!["#@.".to_string(), "S.#".to_string()]),
            x_max: 3,
            y_max: 2,
        };

        assert_eq!(
            map.entity_at(&Position { x: 1, y: 0 }),
            Some(MapEntity::Robot(Position { x: 1, y: 0 })),
        );
        assert_eq!(
            map.entity_at(&Position { x: 0, y: 1 }),
            Some(MapEntity::Shelter(Position { x: 0, y: 1 })),
        );
        assert_eq!(map.entity_at(&Position { x: 2, y: 0 }), None);
    }

    #[test]
    fn test_remove_entity_at() {
        let mut map = Map {
            entities: parse_to_map_entities(vec!["#@.".to_string(), "S.#".to_string()]),
            x_max: 3,
            y_max: 2,
        };

        map.remove_entity_at(&Position { x: 1, y: 0 });
        assert_eq!(map.entity_at(&Position { x: 1, y: 0 }), None);

        map.remove_entity_at(&Position { x: 2, y: 0 });
        assert_eq!(
            map.entity_at(&Position { x: 0, y: 1 }),
            Some(MapEntity::Shelter(Position { x: 0, y: 1 })),
        );
    }

    #[test]
    fn test_remove_entity() {
        let position = Position { x: 1, y: 1 };
        let robot = MapEntity::Robot(position.clone());
        let shelter = MapEntity::Shelter(position);
        let mut map = Map {
            entities: HashSet::from([robot.clone(), shelter.clone()]),
            x_max: 3,
            y_max: 3,
        };

        assert!(map.remove_entity(&robot));
        assert!(!map.entities.contains(&robot));
        assert!(map.entities.contains(&shelter));
        assert!(!map.remove_entity(&robot));
    }

    #[test]
    fn test_shortest_current_path() {
        let map = Map {
            entities: parse_to_map_entities(vec![
                "########".to_string(),
                "#@#....#".to_string(),
                "#.#....#".to_string(),
                "#....#S#".to_string(),
                "########".to_string(),
            ]),
            x_max: 8,
            y_max: 5,
        };

        assert_eq!(
            map.shortest_current_path(),
            Some((
                MapEntity::Robot(Position { x: 1, y: 1 }),
                MapEntity::Shelter(Position { x: 6, y: 3 }),
                9,
            )),
        );
    }

    #[test]
    fn test_shortest_current_path_selects_cheapest_reachable_pair() {
        let map = Map {
            entities: parse_to_map_entities(vec![
                "############".to_string(),
                "#@...S#@..S#".to_string(),
                "############".to_string(),
            ]),
            x_max: 11,
            y_max: 2,
        };

        assert_eq!(
            map.shortest_current_path(),
            Some((
                MapEntity::Robot(Position { x: 7, y: 1 }),
                MapEntity::Shelter(Position { x: 10, y: 1 }),
                3,
            )),
        );
    }

    #[test]
    fn test_shortest_current_path_returns_none_when_unreachable() {
        let map = Map {
            entities: parse_to_map_entities(vec![
                "#####".to_string(),
                "#@#S#".to_string(),
                "#####".to_string(),
            ]),
            x_max: 5,
            y_max: 3,
        };

        assert_eq!(map.shortest_current_path(), None);
    }

    #[test]
    fn test_next_possitions() {
        let input = vec![
            "########".to_string(),
            "#@#....#".to_string(),
            "#.#....#".to_string(),
            "#....#S#".to_string(),
            "########".to_string(),
        ];

        let map = Map {
            entities: parse_to_map_entities(input),
            x_max: 7,
            y_max: 4,
        };

        assert_eq!(
            vec![(Position { x: 1, y: 2 }, 1)],
            next_possitions(&Position { x: 1, y: 1 }, &map),
        );
        assert_eq!(
            vec![
                (Position { x: 5, y: 2 }, 1),
                (Position { x: 6, y: 3 }, 1),
                (Position { x: 6, y: 1 }, 1),
            ],
            next_possitions(&Position { x: 6, y: 2 }, &map),
        );
    }
}
