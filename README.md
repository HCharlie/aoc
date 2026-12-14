# Advent of Code in Rust

## Repository layout

- `aoc/` owns the command line, chooses a solver, loads the input, and prints or submits the answer.
- `aoc-YYYY/src/lib.rs` maps day numbers to solvers. Each `dayDD.rs` contains both puzzle parts and their tests.
- `aoc-core/` provides the shared solver types and the CLI's optional Advent of Code client. Year crates receive the puzzle input as text.

## Run a puzzle

Install [Z3](#z3) before building the CLI. Run these commands from the workspace root.

```sh
cargo run -- 2026 1 1
cargo run -- 2026 1 1 --submit
```

The CLI reads cached input from `aoc-YYYY/data/dayDD.txt`. For downloads and submissions, put `session=<token>` in `.aoc_token` at the workspace root.

## Check solutions

```sh
./scripts/check.sh
cargo test --locked --package aoc-2026 day07
```

The workspace checks use local test fixtures and require no Advent of Code credentials.

## Z3

The 2025 Day 10 and 2026 Day 7 solvers use the native Z3 library. Install it for the CLI and workspace tests.

```sh
brew install z3                  # macOS with Homebrew
sudo apt-get install libz3-dev    # Debian or Ubuntu
sudo pacman -S z3                # Arch Linux
```

[Cargo configuration](.cargo/config.toml) sets the linker search paths for Apple Silicon and Linux. For a different installation, set `Z3_LIBRARY_PATH_OVERRIDE` to the directory containing the Z3 library.
