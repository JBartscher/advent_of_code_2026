use const_format::formatcp;
use std::cmp::max;
use std::collections::HashSet;
use std::{fmt::Display, path::MAIN_SEPARATOR};

use crate::day;
use crate::util;

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_2", MAIN_SEPARATOR);
const TRACK: &str = "roygbv";

// --- Day 2: Fulminating Farmland ---
// You ride the train to its first stop: a large farm surrounded by fields.
// The Elves explain that you're not actually here for anything the farm grows; apparently, this farm also collects thunder from passing storms.
// This explains the surprisingly rumbly crates being loaded onto the train.
// In an attempt to distance yourself from the noise, you take a walk and explore some of the farm.
// After a few minutes, you come across some Elves tinkering with an interesting-looking robot.
// From a brief conversation, you learn that the robot's job is to follow a long series of colorful waypoints, automatically watering, fertilizing, and weeding as it travels.
// The Elves are trying to figure out how far the robot's current program will take it.
// The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
//  The robot starts at a red waypoint. So, the first few waypoints look like this:
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
// The robot has a program (your puzzle input) which tells it which color of waypoint to go to next.
// The robot always goes to the very next waypoint of the indicated color.
// So, if the robot were at a red waypoint, an instruction of o would cause it to travel a distance of 1 (to the waypoint directly in front of it),
// while an instruction of r would cause it to travel a distance of 6 before it found the next red waypoint.

// For example, using ^ to mark the robot's current position, suppose the robot had a program of obbvb:
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
// ^ initial robot position
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//  ^ robot travels distance 1 to next orange waypoint
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//     ^ robot travels distance 3 to next blue waypoint
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//           ^ robot travels distance 6 to next blue waypoint
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//            ^ robot travels distance 1 to next violet waypoint
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//                 ^ robot travels distance 5 to next blue waypoint
// After these instructions, the robot has traveled a total distance of 16.

// Here are a few more examples:
// A robot with program roygbv would travel a total distance of 11.
// A robot with program vbgyor would travel a total distance of 30.
// A robot with program vvvvvv would travel a total distance of 35.
// However, the robot's actual program is much longer. Starting at a red waypoint, what distance would the program cause the robot to travel?
// Anser: 3548

// --- Part Two ---
// Unfortunately, you've confirmed the Elves' suspicions: this program simply won't take the robot far enough.
// The Elves would just give the robot a longer program, but some of the keys on their keyboard are broken, so they can't type the letters they need. The only thing they can do is rearrange the colors in the existing program.
// However, they do know a trick for making the robot travel long distances. Whenever the robot is about to move, it should always get the instruction that would cause it to move the furthest. So, if the robot is at an orange waypoint, it would be best if the robot's next instruction were o (for distance 6); if there aren't any o instructions left, the next-best instruction would be r (for distance 5), and so on.
// So, your job is to rearrange the colors in the robot's program so that each color causes the robot to move as far as possible. For example, suppose the robot had an initial program of rybryb:

// The robot starts at a red waypoint.
// The first instruction in the rearranged program could be r (distance 6), y (distance 2), or b (distance 4), so the first instruction should be r.
// The next instruction could again be r (distance 6), y (distance 2), or b (distance 4), so the next instruction should be r.
// Next, there are no more r instructions left to use; the options are y (distance 2) or b (distance 4). So, the next instruction should be b.
// Now, the options are b (distance 6) or y (distance 4), so the next instruction should again be b.
// Finally, the only instructions left are all y, so the last two instructions will both be y (distance 4, then distance 6).
// So, the program rybryb could be rearranged into rrbbyy, giving a total distance of 32.

// Here are a few more examples:

// The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
// The program groovyyoyo could be rearranged for a total distance of 55.
// The program roygbvroygbvroygbv could be rearranged for a total distance of 103.
// Use the Elves' trick to rearrange the instructions in the program. Starting at a red waypoint, what distance would the rearranged program cause the robot to travel?
// Anser: 

pub struct DayTwo {}
pub struct TrainRide {
    programm: String,
}

impl TrainRide {
    fn distance_to_way_point(&self, start: usize, waypoint: char) -> usize {
        let target = TRACK
            .find(waypoint)
            .unwrap_or_else(|| panic!("Invalid waypoint: {waypoint:?}"));

        let distance = (target + TRACK.len() - start % TRACK.len()) % TRACK.len();
        if distance == 0 { TRACK.len() } else { distance }
    }

    fn calculate_traveled_distance(&self) -> usize {
        let mut distance: usize = 0;
        for c in self.programm.chars() {
            distance += self.distance_to_way_point(distance, c);
        }
        distance
    }

        fn calculate_traveled_optimized(&mut self) -> usize {
        let mut distance: usize = 0;

        while self.programm.len() > 0 {
            let suggestion =
                self.suggest_longest_distance_signal(distance, self.programm.chars().collect());

            let idx = self.programm.find(suggestion.0).unwrap();
            self.programm.remove(idx);

            distance += suggestion.1;
        }

        distance
    }

    fn suggest_longest_distance_signal(&self, start: usize, pool: Vec<char>) -> (char, usize) {
        let unique_signals: HashSet<char> = HashSet::from_iter(pool.iter().cloned());

        let mut char_distance: usize = 0;
        let mut selected_char: char = ' ';

        for c in unique_signals {
            let d = self.distance_to_way_point(start, c);
            if (d > char_distance) {
                char_distance = d;
                selected_char = c;
            }
        }
        (selected_char, char_distance)
    }
}

impl day::Day for DayTwo {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_complete_input(INPUT_PATH).unwrap();
        let ride = TrainRide {
            programm: input.trim_end_matches(['\r', '\n']).to_string(),
        };

        ride.calculate_traveled_distance()
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_complete_input(INPUT_PATH).unwrap();
        let mut ride = TrainRide {
            programm: input.trim_end_matches(['\r', '\n']).to_string(),
        };
        ride.calculate_traveled_optimized()
    }
}

#[cfg(test)]
mod tests {
    use crate::day_2::TrainRide;

    #[test]
    fn test_distance_to() {
        let t = TrainRide {
            programm: "obbvb".to_string(),
        };
        // ro from index 0
        assert_eq!(1, t.distance_to_way_point(0, 'o'));
        // r to r from index 0
        assert_eq!(6, t.distance_to_way_point(0, 'r'));
        // oygbvr from index 1
        assert_eq!(5, t.distance_to_way_point(1, 'r'));
        // roy from index 1
        assert_eq!(2, t.distance_to_way_point(0, 'y'));
        // vroygb from index 1
        assert_eq!(5, t.distance_to_way_point(5, 'b'));
        assert_eq!(5, t.distance_to_way_point(53, 'b'));
    }

    #[test]
    fn test_calculate_traveled_distance() {
        // r->o = 1
        let t1 = TrainRide {
            programm: "o".to_string(),
        };
        assert_eq!(1, t1.calculate_traveled_distance());

        // r->o->b = 1+3
        let t2 = TrainRide {
            programm: "ob".to_string(),
        };
        assert_eq!(4, t2.calculate_traveled_distance());

        // r->o->b->b = 1+3+6
        let t3 = TrainRide {
            programm: "obb".to_string(),
        };
        assert_eq!(10, t3.calculate_traveled_distance());

        // r->o->b->b->v = 1+3+6+1
        let t4 = TrainRide {
            programm: "obbv".to_string(),
        };
        assert_eq!(11, t4.calculate_traveled_distance());

        // r->o->b->b->v->b = 1+3+6+1+5
        let t5 = TrainRide {
            programm: "obbvb".to_string(),
        };
        assert_eq!(16, t5.calculate_traveled_distance());

        let t_p2 = TrainRide {
            programm: "roygbv".to_string(),
        };
        assert_eq!(11, t_p2.calculate_traveled_distance());

        let t_p3 = TrainRide {
            programm: "vbgyor".to_string(),
        };
        assert_eq!(30, t_p3.calculate_traveled_distance());

        let t_p4 = TrainRide {
            programm: "vvvvvv".to_string(),
        };
        assert_eq!(35, t_p4.calculate_traveled_distance());

        let long_ride = TrainRide {
            programm: "r".repeat(100),
        };
        assert_eq!(600, long_ride.calculate_traveled_distance());
    }

        #[test]
    fn test_calculate_traveled_distance_optimized() {
        let mut t1 = TrainRide {
            programm: "rybryb".to_string(),
        };
        assert_eq!(32, t1.calculate_traveled_optimized());

        let mut t2 = TrainRide {
            programm: "vrvbvg".to_string(),
        };
        assert_eq!(33, t2.calculate_traveled_optimized());

        let mut t3 = TrainRide {
            programm: "groovyyoyo".to_string(),
        };
        assert_eq!(55, t3.calculate_traveled_optimized());

        let mut t4 = TrainRide {
            programm: "roygbvroygbvroygbv".to_string(),
        };
        assert_eq!(103, t4.calculate_traveled_optimized());
    }
}
