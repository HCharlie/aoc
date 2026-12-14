#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

use aoc_core::{solve, Solver};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

/// Returns the solver for a day in this year.
pub fn solver(day: u8) -> Option<Solver> {
    match day {
        1 => Some(|level, input| solve(level, input, day01::p1, day01::p2)),
        2 => Some(|level, input| solve(level, input, day02::p1, day02::p2)),
        3 => Some(|level, input| solve(level, input, day03::p1, day03::p2)),
        4 => Some(|level, input| solve(level, input, day04::p1, day04::p2)),
        5 => Some(|level, input| solve(level, input, day05::p1, day05::p2)),
        6 => Some(|level, input| solve(level, input, day06::p1, day06::p2)),
        7 => Some(|level, input| solve(level, input, day07::p1, day07::p2)),
        8 => Some(|level, input| solve(level, input, day08::p1, day08::p2)),
        9 => Some(|level, input| solve(level, input, day09::p1, day09::p2)),
        10 => Some(|level, input| solve(level, input, day10::p1, day10::p2)),
        11 => Some(|level, input| solve(level, input, day11::p1, day11::p2)),
        12 => Some(|level, input| solve(level, input, day12::p1, day12::p2)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::solver;
    use anyhow::{Context, Result};
    use aoc_core::Level;

    #[test]
    fn registered_solver_uses_supplied_input() -> Result<()> {
        let solve = solver(1).context("Day 1 is not registered")?;
        let input = "2\n2\n2\n3\n3\n5\n5\n7";
        assert_eq!(solve(Level::One, input)?, "30");
        assert_eq!(solve(Level::Two, input)?, "105");
        Ok(())
    }
}
