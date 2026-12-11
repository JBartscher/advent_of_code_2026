use const_format::formatcp;
use std::{fmt::Display, path::MAIN_SEPARATOR};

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
//
// --- Part Two ---
// You and the other Elves head over to the location you identified. However, instead of finding the official North Pole hard copy of pi, you only find a book titled "Warehouse Logistics Software Operation Manual".
// According to the manual, someone misremembered what the logistics software actually does.
// Rather than taking an item number and returning its location ID, the logistics software actually takes a location ID and returns the item number of the item stored there.
// Location IDs are integers, but are otherwise unconstrained; they can even be negative!
// The Elves need the complete hard copy of pi and can't afford to miss any pieces, so you need to figure out every location ID which produces the item number of the hard copy, 2026.
//
// In the above example, there are exactly 40 location IDs which produce item number 2026:
//     412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
//     448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
//     478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507
// How many location IDs produce item number 2026?
// Answer: 141103541598548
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

fn condition_met(acc: isize, cond: &Condition) -> bool {
    match cond {
        Condition::Ge(v) => acc > *v,
        Condition::Le(v) => acc < *v,
    }
}

fn solve_term(acc: isize, term: &str) -> isize {
    if let Some(cond) = parse_condition(term) {
        if !condition_met(acc, &cond) {
            return acc;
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

fn solve_for_index(index: isize, input: &[String]) -> isize {
    input.iter().fold(index, |acc, term| solve_term(acc, term))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SolutionRange {
    start: isize,
    end: isize,
}

fn intersect(range: SolutionRange, start: isize, end: isize) -> Option<SolutionRange> {
    let start = range.start.max(start);
    let end = range.end.min(end);
    (start <= end).then_some(SolutionRange { start, end })
}
// once we calculated the possible range in inverse_range we can merge overlapping range sections so that we limit the calculations as much as possible
fn merge_ranges(mut ranges: Vec<SolutionRange>) -> Vec<SolutionRange> {
    ranges.sort_unstable_by_key(|range| (range.start, range.end));

    let mut merged: Vec<SolutionRange> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut()
            && range.start <= last.end.saturating_add(1)
        {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

// we use a range instead of individual values as individual values use up exponential amount of space
fn inverse_range(output: SolutionRange, term: &str) -> Vec<SolutionRange> {
    let Some(instruction) = parse_instruction(term) else {
        return Vec::new();
    };
    // inverse term
    let inverse = match instruction {
        Instruction::AccPlusNumber(v) => SolutionRange {
            start: output.start - v,
            end: output.end - v,
        },
        Instruction::NumberPlusAcc(v) => SolutionRange {
            start: output.start - v,
            end: output.end - v,
        },
        Instruction::AccMinusNumber(v) => SolutionRange {
            start: output.start + v,
            end: output.end + v,
        },
        Instruction::NumberMinusAcc(v) => SolutionRange {
            start: v - output.end,
            end: v - output.start,
        },
    };

    let mut candidates = Vec::new();
    if let Some(condition) = parse_condition(term) {
        // filter out all number outside the condition to drastically limit amount of indexes to check
        let skipped = match condition {
            Condition::Ge(v) => intersect(output, isize::MIN, v),
            Condition::Le(v) => intersect(output, v, isize::MAX),
        };
        if let Some(skipped) = skipped {
            candidates.push(skipped);
        }
        // for the rest, execute the condition
        let executed = match condition {
            Condition::Ge(v) => intersect(inverse, v.saturating_add(1), isize::MAX),
            Condition::Le(v) => intersect(inverse, isize::MIN, v.saturating_sub(1)),
        };
        if let Some(executed) = executed {
            candidates.push(executed);
        }
    } else {
        candidates.push(inverse);
    }

    candidates
}

fn solve_backwards_ranges(target: isize, input: &[String]) -> Vec<SolutionRange> {
    let mut ranges = vec![SolutionRange {
        start: target,
        end: target,
    }];

    for term in input.iter().rev() {
        let mut next = Vec::new();
        for output in ranges {
            next.extend(inverse_range(output, term));
        }
        ranges = merge_ranges(next);
        if ranges.is_empty() {
            break;
        }
    }

    ranges
}

fn solve_backwards_count(target: isize, input: &[String]) -> u128 {
    solve_backwards_ranges(target, input)
        .into_iter()
        .map(|range| (range.end as i128 - range.start as i128 + 1) as u128)
        .sum()
}

fn solve_backwards(target: isize, input: &[String]) -> Vec<isize> {
    solve_backwards_ranges(target, input)
        .into_iter()
        .flat_map(|range| range.start..=range.end)
        .filter(|&index| solve_for_index(index, input) == target)
        .collect()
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
        solve_for_index(2026, &input)
    }

    fn solve_daily_extended_task() -> impl Display {
        let input = util::read_input_into_string_vec(INPUT_PATH);

        use std::time::Instant;
        let now = Instant::now();
        let idx_that_solve_to_2026 = solve_backwards_count(2026, &input);
        let elapsed = now.elapsed();
        println!("Elapsed: {:.2?}", elapsed);
        dbg!(&idx_that_solve_to_2026);
        idx_that_solve_to_2026
    }
}

#[cfg(test)]
mod tests {
    use crate::day_11::{
        SolutionRange, inverse_range, solve_backwards, solve_backwards_count,
        solve_for_index, solve_term,
    };

    use super::{Condition, Instruction, parse_condition, parse_instruction};

    #[test]
    fn test_solve_for_input_matching_id() {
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
        let result_idx_that_solve_to_2026 = solve_backwards(2026, &input);
        assert_eq!(
            vec![
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507
            ],
            result_idx_that_solve_to_2026
        )
    }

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

        assert_eq!(3545, solve_for_index(2026, &input))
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
    fn test_inverse_range() {
        let result_conditional = inverse_range(
            SolutionRange {
                start: 400,
                end: 500,
            },
            "acc = acc + 48 if acc < 460",
        );
        assert_eq!(
            vec![
                SolutionRange {
                    start: 460,
                    end: 500,
                },
                SolutionRange {
                    start: 352,
                    end: 452,
                },
            ],
            result_conditional,
        );

        let result_unconditional = inverse_range(
            SolutionRange {
                start: 100,
                end: 200,
            },
            "acc = 2109 - acc",
        );
        assert_eq!(
            vec![SolutionRange {
                start: 1909,
                end: 2009,
            }],
            result_unconditional,
        );
    }

    #[test]
    fn test_solve_backwards_example() {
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

        assert_eq!(40, solve_backwards(2026, &input).len());
        assert_eq!(40u128, solve_backwards_count(2026, &input));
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
