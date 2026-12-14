use anyhow::{Context, Result};
use aoc_core::{get_input_content, submit_check_answer, Level};
use clap::Parser;
use std::str::FromStr;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(name = "aoc")]
#[command(about = "Advent of Code Solutions Runner", long_about = None)]
#[command(version)]
struct Args {
    /// Year (2015-2026)
    year: u16,

    /// Day (1-25)
    day: u8,

    /// Level: 1 or 2
    level: String,

    /// Submit the answer to Advent of Code
    #[arg(short, long)]
    submit: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Validate year
    if args.year < 2015 || args.year > 2026 {
        anyhow::bail!("Year {} is out of range (2015-2026)", args.year);
    }

    // Validate day
    if args.day < 1 || args.day > 25 {
        anyhow::bail!("Day {} is out of range (1-25)", args.day);
    }

    // Parse level
    let level = Level::from_str(&args.level).context("Invalid level specified (use '1' or '2')")?;

    let solver = match args.year {
        2024 => aoc2024::solver(args.day),
        2025 => aoc2025::solver(args.day),
        2026 => aoc2026::solver(args.day),
        _ => anyhow::bail!("Year {} is not implemented yet", args.year),
    }
    .with_context(|| format!("Invalid day specified: {}", args.day))?;

    let start = Instant::now();
    let input = get_input_content(args.year, args.day).with_context(|| {
        format!(
            "Failed to get input for year {} day {}",
            args.year, args.day
        )
    })?;
    let answer = solver(level, &input).context("Failed to solve puzzle")?;

    let duration = start.elapsed();
    println!("Total execution time: {:?}", duration);
    println!("Answer: {}", answer);

    if args.submit {
        let is_correct = submit_check_answer(args.year, args.day, level as u8, &answer)
            .context("Failed to submit answer")?;

        println!(
            "Submission result: {}",
            if is_correct { "correct" } else { "wrong" }
        );
    }

    Ok(())
}
