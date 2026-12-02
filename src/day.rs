use std::fmt::Display;



pub trait Day {
    fn solve_daily_basic_task() -> impl Display;
    fn solve_daily_extended_task() -> impl Display;   
}