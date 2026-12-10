use const_format::formatcp;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    path::MAIN_SEPARATOR,
};

use crate::{day, util};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_6", MAIN_SEPARATOR);

// --- Day 6: Obscured Airfield ---
// Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it.
// Although there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in.
// Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.
// Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system.
// The lighting system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.
// There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it.
// Fortunately, it comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.
// For example, suppose you had the following instruction manual:
// 7-8
// 6-9,8
// 1-4,6
// 5-7,6,2
// 9-2,4
// 3-1
// 8-3
// Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to.
// So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2" (but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing as 2-1.
// Visually, the above example unfolds into the following shape:
// 4--9--2
// |  |  |
// 1--6--5
// |  |  |
// 3--8--7
// To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid.
// In the above example, the ID of the light in the middle of the grid is 6.
// Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?
// Answer: 1079
// --- Part Two ---
// Based on your analysis, the Elves start to untangle the giant grid of lights and wires.
// Directly connected lights are all the same distance apart, and the wires neatly form squares with lights at the corners.
// However, they quickly realize a new problem: they don't know the correct orientation for the grid!
// Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting the lights with IDs 1, 2, and 3 at specific coordinates:
// The light with ID 1 goes at coordinates 47,30.
// The light with ID 2 goes at coordinates 29,59.
// The light with ID 3 goes at coordinates 56,35.
// After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly oriented.
// In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID 3 at 12,20, then the light with ID 7 would end up at coordinates 12,22.
// (This example uses much smaller coordinates for light IDs 1, 2, and 3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list above.)
// Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?
// Answer:

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

fn parse_line(mut s: String) -> (usize, Vec<usize>) {
    let dash_at = s.find('-').unwrap();

    let rest = s.split_off(dash_at + 1);
    let connections: Vec<usize> = rest
        .split(',')
        .map(|c| {
            //dbg!(c);
            c.parse::<usize>().unwrap()
        })
        .collect();

    //dbg!(&s);
    let mut chars = s.chars();
    chars.next_back(); // remove -
    let id = chars.as_str().parse::<usize>().unwrap();
    (id, connections)
}

fn conncetions_from(lamps: HashMap<usize, HashSet<usize>>) -> HashMap<usize, HashSet<usize>> {
    let mut lamps_with_all_connections = lamps;

    let lamps_with_connections: Vec<(usize, HashSet<usize>)> = lamps_with_all_connections
        .iter()
        .map(|(&id, connections)| (id, connections.clone()))
        .collect();

    for (id, connections) in lamps_with_connections {
        for &connected_id in &connections {
            lamps_with_all_connections
                .entry(connected_id)
                .or_default()
                .insert(id);
        }
    }

    lamps_with_all_connections
}

fn find_center_conncetions_lamp(lamps: &HashMap<usize, HashSet<usize>>) -> usize {
    lamps
        .keys()
        .filter_map(|&start| {
            let mut distances = HashMap::new();
            let mut queue = VecDeque::new();
            distances.insert(start, 0);
            queue.push_back(start);

            while let Some(current) = queue.pop_front() {
                let distance = distances[&current];

                if let Some(connections) = lamps.get(&current) {
                    for &connected in connections {
                        if !distances.contains_key(&connected) {
                            distances.insert(connected, distance + 1);
                            queue.push_back(connected);
                        }
                    }
                }
            }

            distances
                .values()
                .copied()
                .max()
                .map(|eccentricity| (eccentricity, start))
        })
        .min()
        .map(|(_, start)| start)
        .unwrap_or(0)
}

fn bfs_distances(lamps: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();
    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        if let Some(connections) = lamps.get(&current) {
            for &connected in connections {
                if !distances.contains_key(&connected) {
                    distances.insert(connected, distance + 1);
                    queue.push_back(connected);
                }
            }
        }
    }

    distances
}
// calculate distance along grid instead of vector from path to path
// see: https://www.geeksforgeeks.org/data-science/manhattan-distance/
fn calc_manhattan_distance(a: Position, b: Position) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

fn calculate_grid_axis_unit_vectors(
    lamp_positions: &HashMap<usize, Position>,
    lamps: &HashMap<usize, HashSet<usize>>,
    lamp_1: usize,
) -> Option<(Position, Position)> {
    let origin = lamp_positions.get(&lamp_1)?;
    let mut directions = Vec::new();

    for &connected in lamps.get(&lamp_1)? {
        let Some(position) = lamp_positions.get(&connected) else {
            continue;
        };
        let direction = Position {
            x: position.x - origin.x,
            y: position.y - origin.y,
        };

        if calc_manhattan_distance(Position { x: 0, y: 0 }, direction) == 1
            && !directions.contains(&direction)
        {
            directions.push(direction);
        }
    }

    directions.sort_by_key(|direction| (direction.x, direction.y));

    for first in &directions {
        for second in &directions {
            if first.x * second.x + first.y * second.y == 0 {
                return Some((*first, *second));
            }
        }
    }

    None
}

fn orient_lamps(
    lamps: &HashMap<usize, HashSet<usize>>,
    lamp_1_position: Position,
    lamp_2_position: Position,
    lamp_3_position: Position,
) -> HashMap<usize, Position> {
    let lamp_count = lamps.len();
    let grid_size = (lamp_count as f64).sqrt() as i32;
    if grid_size * grid_size != lamp_count as i32 {
        return HashMap::new();
    }

    let corners: Vec<usize> = lamps
        .iter()
        .filter_map(|(&lamp, connections)| {
            if connections.len() == 2 {
                Some(lamp)
            } else {
                None
            }
        })
        .collect();

    if corners.len() != 4 {
        return HashMap::new();
    }

    let side = grid_size - 1;

    for &corner_a in &corners {
        for &corner_b in &corners {
            if corner_b == corner_a {
                continue;
            }
            for &corner_c in &corners {
                if corner_c == corner_a || corner_c == corner_b {
                    continue;
                }
                let Some(&corner_d) = corners.iter().find(|&&corner| {
                    corner != corner_a && corner != corner_b && corner != corner_c
                }) else {
                    continue;
                };

                let distance_a = bfs_distances(lamps, corner_a);
                let distance_b = bfs_distances(lamps, corner_b);
                let distance_c = bfs_distances(lamps, corner_c);
                let mut standard_positions = HashMap::new();
                let mut valid = true;

                for &lamp in lamps.keys() {
                    let numerator_x = distance_a[&lamp] as i32 - distance_b[&lamp] as i32 + side;
                    let numerator_y = distance_a[&lamp] as i32 - distance_c[&lamp] as i32 + side;

                    if numerator_x % 2 != 0 || numerator_y % 2 != 0 {
                        valid = false;
                        break;
                    }

                    let position = Position {
                        x: numerator_x / 2,
                        y: numerator_y / 2,
                    };

                    if position.x < 0 || position.x > side || position.y < 0 || position.y > side {
                        valid = false;
                        break;
                    }

                    standard_positions.insert(lamp, position);
                }

                if !valid
                    || standard_positions.len() != lamps.len()
                    || standard_positions.values().collect::<HashSet<_>>().len() != lamps.len()
                    || standard_positions[&corner_a] != (Position { x: 0, y: 0 })
                    || standard_positions[&corner_b] != (Position { x: side, y: 0 })
                    || standard_positions[&corner_c] != (Position { x: 0, y: side })
                    || standard_positions[&corner_d] != (Position { x: side, y: side })
                {
                    continue;
                }

                let adjacency_valid = lamps.iter().all(|(&lamp, connections)| {
                    let position = standard_positions[&lamp];
                    connections.iter().all(|&connected| {
                        let connected_position = standard_positions[&connected];
                        calc_manhattan_distance(position, connected_position) == 1
                    })
                });

                if !adjacency_valid {
                    continue;
                }

                let Some(&lamp_1) = standard_positions.get(&1) else {
                    continue;
                };
                let Some(&lamp_2) = standard_positions.get(&2) else {
                    continue;
                };
                let Some(&lamp_3) = standard_positions.get(&3) else {
                    continue;
                };

                let transforms = [
                    |position: Position| Position {
                        x: position.x,
                        y: position.y,
                    },
                    |position: Position| Position {
                        x: position.y,
                        y: position.x,
                    },
                    |position: Position| Position {
                        x: -position.x,
                        y: position.y,
                    },
                    |position: Position| Position {
                        x: position.x,
                        y: -position.y,
                    },
                    |position: Position| Position {
                        x: -position.x,
                        y: -position.y,
                    },
                    |position: Position| Position {
                        x: -position.y,
                        y: position.x,
                    },
                    |position: Position| Position {
                        x: position.y,
                        y: -position.x,
                    },
                    |position: Position| Position {
                        x: -position.y,
                        y: -position.x,
                    },
                ];

                for transform in transforms {
                    let relative_2 = Position {
                        x: lamp_2.x - lamp_1.x,
                        y: lamp_2.y - lamp_1.y,
                    };
                    let relative_3 = Position {
                        x: lamp_3.x - lamp_1.x,
                        y: lamp_3.y - lamp_1.y,
                    };
                    let target_2 = transform(relative_2);
                    let target_3 = transform(relative_3);

                    if lamp_1_position.x + target_2.x != lamp_2_position.x
                        || lamp_1_position.y + target_2.y != lamp_2_position.y
                        || lamp_1_position.x + target_3.x != lamp_3_position.x
                        || lamp_1_position.y + target_3.y != lamp_3_position.y
                    {
                        continue;
                    }

                    let mut lamp_positions = HashMap::new();
                    for (&lamp, &position) in &standard_positions {
                        let relative = Position {
                            x: position.x - lamp_1.x,
                            y: position.y - lamp_1.y,
                        };
                        let target = transform(relative);
                        lamp_positions.insert(
                            lamp,
                            Position {
                                x: lamp_1_position.x + target.x,
                                y: lamp_1_position.y + target.y,
                            },
                        );
                    }

                    return lamp_positions;
                }
            }
        }
    }

    HashMap::new()
}

pub struct DaySix {}

impl day::Day for DaySix {
    fn solve_daily_basic_task() -> impl Display {
        let mut lamps: HashMap<usize, HashSet<usize>> = HashMap::new();

        let input = util::read_input_into_string_vec(INPUT_PATH);
        for ele in input.into_iter() {
            let r = parse_line(ele);
            let (id, connections) = r;

            let adjacent = lamps.entry(id).or_default();
            adjacent.extend(connections.iter().copied());

            for connected_id in connections {
                lamps.entry(connected_id).or_default().insert(id);
            }
        }

        let lamps = conncetions_from(lamps);
        find_center_conncetions_lamp(&lamps)
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        let mut lamps: HashMap<usize, HashSet<usize>> = HashMap::new();

        for line in input {
            let (id, connections) = parse_line(line);
            lamps
                .entry(id)
                .or_default()
                .extend(connections.iter().copied());

            for connected_id in connections {
                lamps.entry(connected_id).or_default().insert(id);
            }
        }

        let lamps = conncetions_from(lamps);
        let lamp_positions = orient_lamps(
            &lamps,
            Position { x: 47, y: 30 },
            Position { x: 29, y: 59 },
            Position { x: 56, y: 35 },
        );

        match lamp_positions.get(&2026) {
            Some(position) => format!("{},{}", position.x, position.y),
            None => "Lamp 2026 was not positioned".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use crate::day_6::{
        Position, conncetions_from, find_center_conncetions_lamp, orient_lamps, parse_line,
    };

    #[test]
    fn test_solve_day_basic_task() {
        let input: Vec<String> = vec![
            "7-8".to_string(),
            "6-9,8".to_string(),
            "1-4,6".to_string(),
            "5-7,6,2".to_string(),
            "9-2,4".to_string(),
            "3-1".to_string(),
            "8-3".to_string(),
        ];

        let mut lamps: HashMap<usize, HashSet<usize>> = HashMap::new();

        for ele in input.into_iter() {
            let r = parse_line(ele);
            let (id, connections) = r;

            let adjacent = lamps.entry(id).or_default();
            adjacent.extend(connections.iter().copied());

            for connected_id in connections {
                lamps.entry(connected_id).or_default().insert(id);
            }
        }

        let lamps = conncetions_from(lamps);

        assert_eq!(6, find_center_conncetions_lamp(&lamps));
    }

    #[test]
    fn test_solve_day_extended_task() {
        let input: Vec<String> = vec![
            "7-8".to_string(),
            "6-9,8".to_string(),
            "1-4,6".to_string(),
            "5-7,6,2".to_string(),
            "9-2,4".to_string(),
            "3-1".to_string(),
            "8-3".to_string(),
        ];

        let mut lamps: HashMap<usize, HashSet<usize>> = HashMap::new();

        for line in input {
            let (id, connections) = parse_line(line);
            lamps
                .entry(id)
                .or_default()
                .extend(connections.iter().copied());

            for connected_id in connections {
                lamps.entry(connected_id).or_default().insert(id);
            }
        }

        // ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID 3 at 12,20, then the light with ID 7 would end up at coordinates 12,22.
        let lamps = conncetions_from(lamps);
        let lamp_positions = orient_lamps(
            &lamps,
            Position { x: 11, y: 20 },
            Position { x: 10, y: 22 },
            Position { x: 12, y: 20 },
        );

        let result = lamp_positions.get(&7).unwrap();
        assert_eq!(&Position { x: 12, y: 22 }, result);
    }

    #[test]
    fn test_conncetions_from_adds_reverse_connections() {
        let mut lamps = HashMap::new();
        lamps.insert(7, HashSet::from([8]));
        lamps.insert(6, HashSet::from([9, 8]));
        lamps.insert(8, HashSet::new());

        let lamps = conncetions_from(lamps);

        assert_eq!(lamps[&8], HashSet::from([7, 6]));
        assert_eq!(lamps[&7], HashSet::from([8]));
        assert_eq!(lamps[&6], HashSet::from([9, 8]));
    }

    #[test]
    fn test_find_center_conncetions_lamp() {
        let mut lamps = HashMap::new();
        lamps.insert(1, HashSet::from([2, 3]));
        lamps.insert(2, HashSet::from([1, 3, 4]));
        lamps.insert(3, HashSet::from([1, 2]));

        assert_eq!(find_center_conncetions_lamp(&lamps), 2);
    }
}
