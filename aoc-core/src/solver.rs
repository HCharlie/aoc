use crate::Level;
use anyhow::Result;
use std::fmt::Display;

/// A day's solver accepts a part and the already-loaded puzzle input.
pub type Solver = fn(Level, &str) -> Result<String>;

/// Runs the requested part and formats its answer for display or submission.
pub fn solve<T: Display>(
    level: Level,
    input: &str,
    p1: fn(&str) -> Result<T>,
    p2: fn(&str) -> Result<T>,
) -> Result<String> {
    let part = match level {
        Level::One => p1,
        Level::Two => p2,
    };

    Ok(part(input)?.to_string())
}
