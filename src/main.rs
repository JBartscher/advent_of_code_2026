pub mod util;
pub mod day;

pub mod day_1;
pub mod day_2;

use crate::day::*;

fn main() {
    println!("Day 1");
    println!("{}", day_1::DayOne::solve_daily_basic_task());
    println!("{}", day_1::DayOne::solve_daily_extended_task());
}
