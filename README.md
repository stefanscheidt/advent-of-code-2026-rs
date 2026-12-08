# Advent of Code 2026 in Rust

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust (2024 edition), based on the [JetBrains RustRover AoC template](https://blog.jetbrains.com/rust/2024/11/29/advent-of-code-in-rust-for-the-rest-of-us/).

## Prerequisites

- [Rust](https://www.rust-lang.org/) toolchain
- [just](https://just.systems/) command runner
- `AOC_SESSION` environment variable set to your Advent of Code session cookie (required for downloading puzzle inputs)

## Workflow

Run `just` to list all available recipes.

1. **Initialize a new day:**
   ```sh
   just init-day 1
   ```
   This downloads `input/01.txt`, creates `src/bin/01.rs` from `src/bin/NN.rs` with `DAY` set to `"01"`, and opens the puzzle in your browser.

2. **Solve Part 1:**
   - Paste the example input into `TEST` and set the expected answer in `test_part1` inside `src/bin/01.rs`.
   - Implement `part1` and run the sample test:
     ```sh
     just test 1
     ```
   - Run against your puzzle input (in release mode):
     ```sh
     just run 1
     ```

3. **Solve Part 2:**
   - Uncomment `part2`, the Part 2 block in `main()`, and `test_part2`.
   - Update `test_part2` with the example's expected answer, implement `part2`, and verify with `just test 1` and `just run 1`.

## Useful Commands

- `just test` — run all tests (`just test <day>` for a single day)
- `just run <day>` — run a day's binary in `--release` mode
- `just get-input <day>` — download `input/XX.txt` only
- `just open-day <day>` — open the puzzle page in the browser
- `just format` — run `cargo fmt`
- `just check` — run `cargo clippy --all-targets`

## Project Layout

- `src/bin/NN.rs` — template used by `scripts/init-day.sh`
- `src/bin/XX.rs` — daily solutions and unit tests
- `src/lib.rs` — shared helpers across days
- `input/XX.txt` — puzzle inputs (gitignored)
- `notes/` — HTML notes documenting solution approaches and underlying math
