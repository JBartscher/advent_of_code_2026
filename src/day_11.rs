use const_format::formatcp;
use std::{fmt::Display, path::MAIN_SEPARATOR, usize};

use crate::{day, util};

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_11", MAIN_SEPARATOR);

// --- Day 11: Sprawling Warehouse ---
// The Elves bring the train to a stop at a massive storage facility that seems to go on forever.
// Due to its proximity to the North Pole complex, a vast array of useful things have been staged here. Today, the Elves just need to grab the official North Pole hard copy of pi.
// You all make your way inside and find the on-duty warehouse manager. He explains that the bad weather recently caused a nearby tree to fall and take out the power lines for the facility.
// Although they managed to repair the power lines, the brief power outage had given one of the Elves an opportunity to take a walk, during which she found a particularly cool rock.
// When she brought the rock back, another Elf got a little too excited about it, startling yet another Elf across the warehouse, who spilled his coffee on the only computer old enough to run the warehouse logistics software that tracks where items are located.
// They do have a backup copy of the warehouse logistics software (your puzzle input), but no computer to run it on.
// Fortunately, he does remember that the official North Pole hard copy of pi is item number 2026. You should be able to feed that item number into the software to get the location of pi.
//
// The logistics software runs on a computer that has only a single register called the accumulator, or acc for short. The software is written in a simple but unusual assembly language which only has two instructions:
//
// acc = acc + X takes the current value of the accumulator, adds X to it, and stores the result back into the accumulator.
// acc = X - acc takes the value X, subtracts the value of the accumulator from it, and stores the result into the accumulator.
// So, if the accumulator contains 11, the instruction acc = acc + -3 would change the accumulator to 8. After that, the instruction acc = 93 - acc would change the accumulator to 85.
// Optionally, any instruction can be modified by a single conditional expression which appears after the instruction.
// This condition can be in one of two forms:
//     ... if acc < Y means the instruction is only run if the accumulator's value is less than Y.
//     ... if acc > Y means the instruction is only run if the accumulator's value is greater than Y.
// So, if the accumulator starts with the value 90, running the instruction acc = acc + 10 if acc < 100 would change the accumulator to 100. If the same instruction were run a second time, it would do nothing, leaving 100 in the accumulator.
// For example, suppose you had the following logistics software:
//     acc = acc + 48 if acc < 460
//     acc = 1538 - acc
//     acc = 2109 - acc if acc > 1055
//     acc = acc + 513
//     acc = acc + -8 if acc > 1554
//     acc = 3937 - acc
//     acc = 4773 - acc if acc > 2385
//     acc = acc + 1 if acc > 2380
//     acc = 4765 - acc if acc < 2382
//     acc = acc + -1 if acc < 2384
//     acc = 4769 - acc if acc < 2385
//     acc = acc + -359
// To run the program, initialize the accumulator to the item number of the item you would like to locate,
// 2026. Then, execute each instruction from top to bottom. Afterward, the accumulator will contain the ID of the location where that item is stored.
// In the above example, running the logistics software on item number 2026 produces a location ID of 3545.
// What location ID does the logistics software report for item number 2026?
// Answer: 76525124

pub struct DayEleven {}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    Ge(isize),
    Le(isize),
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    AccPlusNumber(isize),
    NumberPlusAcc(isize),
    AccMinusNumber(isize),
    NumberMinusAcc(isize),
}

fn solve_term(acc: isize, term: &str) -> isize {
    // if cond is present, only solve term if the condition is true
    if let Some(cond) = parse_condition(term) {
        match cond {
            Condition::Ge(v) => {
                if acc <= v {
                    return acc;
                }
            }
            Condition::Le(v) => {
                if acc >= v {
                    return acc;
                }
            }
        }
    }

    if let Some(instr) = parse_instruction(term) {
        match instr {
            Instruction::AccPlusNumber(v) => {
                return acc + v;
            }
            Instruction::NumberPlusAcc(v) => {
                return v + acc;
            }
            Instruction::AccMinusNumber(v) => {
                return acc - v;
            }
            Instruction::NumberMinusAcc(v) => {
                return v - acc;
            }
        }
    }

    0
}

fn solve_for_index(index: isize, input: Vec<String>) -> isize {
    input.iter().fold(index, |acc, term| solve_term(acc, term))
}

fn parse_instruction(instruction: &str) -> Option<Instruction> {
    let front = instruction
        .split_once(" if ")
        .map_or(instruction, |(front, _)| front);
    let expression = front.strip_prefix("acc = ")?;
    let parts: Vec<&str> = expression.split_whitespace().collect();

    match parts.as_slice() {
        ["acc", "+", number] => Some(Instruction::AccPlusNumber(number.parse().ok()?)),
        [number, "+", "acc"] => Some(Instruction::NumberPlusAcc(number.parse().ok()?)),
        ["acc", "-", number] => Some(Instruction::AccMinusNumber(number.parse().ok()?)),
        [number, "-", "acc"] => Some(Instruction::NumberMinusAcc(number.parse().ok()?)),
        _ => None,
    }
}

fn parse_condition(instruction: &str) -> Option<Condition> {
    let (_, condition) = instruction.split_once(" if ")?;
    let mut parts = condition.split_whitespace();

    if parts.next()? != "acc" {
        return None;
    }

    let condition = match parts.next()? {
        ">" => Condition::Ge,
        "<" => Condition::Le,
        _ => return None,
    };
    let number = parts.next()?.parse::<isize>().ok()?;

    Some(condition(number))
}

impl day::Day for DayEleven {
    fn solve_daily_basic_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        solve_for_index(2026, input)
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);
        0
    }
}

#[cfg(test)]
mod tests {
    use crate::day_11::{solve_for_index, solve_term};

    use super::{Condition, Instruction, parse_condition, parse_instruction};

    #[test]
    fn test_solve_for_id() {
        let input = vec![
            "acc = acc + 48 if acc < 460".to_string(),
            "acc = 1538 - acc".to_string(),
            "acc = 2109 - acc if acc > 1055".to_string(),
            "acc = acc + 513".to_string(),
            "acc = acc + -8 if acc > 1554".to_string(),
            "acc = 3937 - acc".to_string(),
            "acc = 4773 - acc if acc > 2385".to_string(),
            "acc = acc + 1 if acc > 2380".to_string(),
            "acc = 4765 - acc if acc < 2382".to_string(),
            "acc = acc + -1 if acc < 2384".to_string(),
            "acc = 4769 - acc if acc < 2385".to_string(),
            "acc = acc + -359".to_string(),
        ];

        assert_eq!(3545, solve_for_index(2026, input))
    }

    #[test]
    fn test_solve_term() {
        // cond not met
        assert_eq!(1000, solve_term(1000, "acc = acc + 48 if acc < 460"));
        assert_eq!(1000, solve_term(1000, "acc = 2109 - acc if acc > 1055"));

        // cond met
        assert_eq!(448, solve_term(400, "acc = acc + 48 if acc < 460"));
        assert_eq!(109, solve_term(2000, "acc = 2109 - acc if acc > 1055"));
    }

    #[test]
    fn parses_acc_plus_number() {
        assert_eq!(
            parse_instruction("acc = acc + -359"),
            Some(Instruction::AccPlusNumber(-359)),
        );
        assert_eq!(
            parse_instruction("acc = acc + 48 if acc < 460"),
            Some(Instruction::AccPlusNumber(48)),
        );
    }

    #[test]
    fn parses_number_minus_acc() {
        assert_eq!(
            parse_instruction("acc = 4769 - acc if acc < 2385"),
            Some(Instruction::NumberMinusAcc(4769)),
        );
    }

    #[test]
    fn parses_operand_order_variants() {
        assert_eq!(
            parse_instruction("acc = 48 + acc"),
            Some(Instruction::NumberPlusAcc(48)),
        );
        assert_eq!(
            parse_instruction("acc = acc - 48"),
            Some(Instruction::AccMinusNumber(48)),
        );
    }

    #[test]
    fn parses_greater_than_condition() {
        assert_eq!(
            parse_condition("acc = 4773 - acc if acc > 2385"),
            Some(Condition::Ge(2385)),
        );
    }

    #[test]
    fn parses_less_than_condition() {
        assert_eq!(
            parse_condition("acc = acc + 48 if acc < 460"),
            Some(Condition::Le(460)),
        );
    }

    #[test]
    fn returns_none_without_condition() {
        assert_eq!(parse_condition("acc = 1538 - acc"), None);
    }
}
