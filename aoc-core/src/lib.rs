#[cfg(feature = "client")]
mod aoc_client;
mod solver;
mod types;

#[cfg(feature = "client")]
pub use aoc_client::{get_input_content, submit_check_answer};
pub use solver::{solve, Solver};
pub use types::Level;
