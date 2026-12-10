use const_format::formatcp;
use std::{fmt::Display, path::MAIN_SEPARATOR};

use crate::day;

const INPUT_PATH: &str = formatcp!(".{0}input{0}day_8", MAIN_SEPARATOR);

// --- Day 8: Word Pass ---
// This mountain pass is the only entrance to a large underground neutrino collector, and so the Elves made sure to put a dedicated train station here for easy neutrino transportation.
// To access the facility, you need to know a special word which acts as the password for the pass.
// The pass password word used to be too easy to guess, so now the Elves instead generate it anticryptographically from a seed and some parameters (your puzzle input).
// Once generated, you can pass the pass password word challenge by passing the pass password word to the pass facility warden.
// The seed is a small string of letters that act as the starting point for the string extension algorithm.
// The algorithm lets you generate a much longer string of letters from the seed. The parameters tell you which letters in the much longer string are the actual password.
// The algorithm extends the seed into a much longer string over a series of steps.
// Each step takes the string from the previous step as input and produces a new, longer string.
// (On step 1, there is no previous step, and so its input is the seed.)
// On each step N (starting with N=1), find the N letters that start from the Nth letter in the string, and copy those letters in the reverse order to the end of the string.
// So, step 1 would use just the first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in the string, step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.
// For example, suppose you had the following situation:
// 
// Seed: abcde
// Password start: 60
// Password length: 8
// First, use the algorithm to extend the seed until it is long enough to contain the password. In this diagram, ^ points at the letters that are about to be copied, and v points at where those letters ended up (in reverse order) after that step completed:
// 
// Step 1:
// abcde
// ^    v
// abcdea
// Step 2:
// abcdea
//  ^^   vv
// abcdeacb
// Step 3:
// abcdeacb
//   ^^^   vvv
// abcdeacbedc
// Step 4:
// abcdeacbedc
//    ^^^^    vvvv
// abcdeacbedccaed
// Step 5:
// abcdeacbedccaed
//     ^^^^^      vvvvv
// abcdeacbedccaedebcae
// Step 6:
// abcdeacbedccaedebcae
//      ^^^^^^         vvvvvv
// abcdeacbedccaedebcaecdebca
// Step 7:
// abcdeacbedccaedebcaecdebca
//       ^^^^^^^             vvvvvvv
// abcdeacbedccaedebcaecdebcaaccdebc
// Step 8:
// abcdeacbedccaedebcaecdebcaaccdebc
//        ^^^^^^^^                  vvvvvvvv
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
// Step 9:
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
//         ^^^^^^^^^                        vvvvvvvvv
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
// Step 10:
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
//          ^^^^^^^^^^                               vvvvvvvvvv
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
// Step 11:
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
//           ^^^^^^^^^^^                                       vvvvvvvvvvv
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
// Once the string is long enough to contain the password, it can be read from the string based on the "Password start" and "Password length" parameters:
// Password starting at 60th letter, 8 letters long:
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
//                                                            ^^^^^^^^
// So, in this example, the password is dceacbed.
// Using the seed, password start, and password length given to you by the Elves, what is the password? fqphvmkbmfbhvmfq

// --- Part Two ---
// The pass facility warden says the pass password word does not pass. The Elves look worried for a moment, but then realize they forgot to tell you about a recent change to the security protocol:
// You need to add 100000000000000 to the "Password start" value.
// So, using the same example as before:
// Seed: abcde
// Password start: 60
// Password length: 8
// The actual password start value you would need to use in this example is 100000000000060. After running the string extension algorithm a bit longer, you can find the correct password in the extended string by looking at the 8 letters starting with the 100000000000060th letter: edebcaac.
// Add 100000000000000 to your password start. What is the new password? mkbqphhbfmkbqpmv

pub struct PasswordGenerator {
    seed: String,
    start: usize,
    length: usize,
}

impl Default for PasswordGenerator {
    fn default() -> Self {
        Self {
            seed: "qkbfmvhp".to_string(),
            start: 1453,
            length: 16,
        }
    }
}

impl PasswordGenerator {
    fn generate_password(&self) -> String {
        let mut password = String::with_capacity(self.length);
        let seed_chars: Vec<char> = self.seed.chars().collect();
        let start = self.start.saturating_sub(1);

        for offset in 0..self.length {
            if let Some(ch) = char_at(&seed_chars, start + offset) {
                password.push(ch);
            }
        }

        password
    }
}

pub struct DayEight {}

impl day::Day for DayEight {
    fn solve_daily_basic_task() -> impl Display {
        let p = PasswordGenerator::default();
        p.generate_password()
    }

    fn solve_daily_extended_task() -> impl Display {
        let mut p = PasswordGenerator::default();
        p.start += 100000000000000;
        p.generate_password()
    }
}

fn step(mut s: String, idx: usize, step_length: usize) -> String {
    let mut reversed_chars: Vec<char> = Vec::with_capacity(step_length);
    s.chars().skip(idx).take(step_length).for_each(|c| {
        reversed_chars.push(c);
    });
    reversed_chars.reverse();
    s.extend(reversed_chars);
    s
}

fn total_length(seed_len: usize, step: u128) -> u128 {
    seed_len as u128 + step * (step + 1) / 2
}

fn find_step(seed_len: usize, index: usize) -> u128 {
    let index = index as u128;
    let mut low = 1u128;
    let mut high = index + seed_len as u128 + 2;

    while low < high {
        let mid = low + (high - low) / 2;
        if total_length(seed_len, mid) > index {
            high = mid;
        } else {
            low = mid + 1;
        }
    }

    low
}

fn char_at(seed_chars: &[char], index: usize) -> Option<char> {
    if index < seed_chars.len() {
        return seed_chars.get(index).copied();
    }

    let step = find_step(seed_chars.len(), index);
    let previous_length = total_length(seed_chars.len(), step - 1);
    let offset = index as u128 - previous_length;
    let source_index = 2 * step - 2 - offset;

    char_at(seed_chars, usize::try_from(source_index).ok()?)
}

#[cfg(test)]
mod tests {
    use crate::day_8::{PasswordGenerator, step};

    #[test]
    fn test_generate_password() {
        let pw_g = PasswordGenerator {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };

        assert_eq!("dceacbed".to_string(), pw_g.generate_password())
    }

    #[test]
    fn test_large_offset_password() {
        let pw_g = PasswordGenerator {
            seed: "abcde".to_string(),
            start: 100000000000060,
            length: 8,
        };

        assert_eq!("edebcaac".to_string(), pw_g.generate_password())
    }

    #[test]
    fn test_step() {
        assert_eq!("abcdefga".to_string(), step("abcdefg".to_string(), 0, 1));
        assert_eq!("abcdefgcba".to_string(), step("abcdefg".to_string(), 0, 3));
        assert_eq!("abcdefgfed".to_string(), step("abcdefg".to_string(), 3, 3));
    }
}
