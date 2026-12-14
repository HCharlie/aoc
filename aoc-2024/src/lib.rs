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
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;
mod day18;
mod day19;
mod day20;
mod day21;
mod day22;
mod day23;
mod day24;
mod day25;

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
        13 => Some(|level, input| solve(level, input, day13::p1, day13::p2)),
        14 => Some(|level, input| solve(level, input, day14::p1, day14::p2)),
        15 => Some(|level, input| solve(level, input, day15::p1, day15::p2)),
        16 => Some(|level, input| solve(level, input, day16::p1, day16::p2)),
        17 => Some(|level, input| solve(level, input, day17::p1, day17::p2)),
        18 => Some(|level, input| solve(level, input, day18::p1, day18::p2)),
        19 => Some(|level, input| solve(level, input, day19::p1, day19::p2)),
        20 => Some(|level, input| solve(level, input, day20::p1, day20::p2)),
        21 => Some(|level, input| solve(level, input, day21::p1, day21::p2)),
        22 => Some(|level, input| solve(level, input, day22::p1, day22::p2)),
        23 => Some(|level, input| solve(level, input, day23::p1, day23::p2)),
        24 => Some(|level, input| solve(level, input, day24::p1, day24::p2)),
        25 => Some(|level, input| solve(level, input, day25::p1, day25::p2)),
        _ => None,
    }
}
