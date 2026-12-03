pub mod day;
pub mod util;

pub mod day_1;
pub mod day_2;
pub mod day_3;

use crate::day::*;

fn main() {
    println!("Day 1");
    println!("{}", day_1::DayOne::solve_daily_basic_task());
    println!("{}", day_1::DayOne::solve_daily_extended_task());

    println!("Day 2");
    println!("{}", day_2::DayTwo::solve_daily_basic_task());
    println!("{}", day_2::DayTwo::solve_daily_extended_task());

    println!("Day 3");
    println!("{}", day_3::DayThree::solve_daily_basic_task());
    println!("{}", day_3::DayThree::solve_daily_extended_task());
}
