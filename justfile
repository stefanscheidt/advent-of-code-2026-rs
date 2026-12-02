#!/usr/bin/env just --justfile

_default:
  @just --list

# Opens puzzle of the given day in your browser.
open-day day year="2026":
  open "https://adventofcode.com/{{year}}/day/$((10#{{day}}))"

# Downloads puzzle input into input/XX.txt. Needs env var AOC_SESSION to be set.
get-input day year="2026":
  ./scripts/get-input.sh {{day}} {{year}}

# Downloads input, creates src/bin/XX.rs from NN.rs, and opens the puzzle. Needs AOC_SESSION.
init-day day year="2026": (get-input day year)
  ./scripts/init-day.sh {{day}}
  open "https://adventofcode.com/{{year}}/day/$((10#{{day}}))"

# Runs a day's solution in release mode.
run day:
  cargo run --release --bin "$(printf '%02d' $((10#{{day}})))"

# Runs tests (all tests, or a single day if specified).
test day="":
  #!/usr/bin/env bash
  set -euo pipefail
  if [[ -n "{{day}}" ]]; then
    cargo test --bin "$(printf '%02d' $((10#{{day}})))"
  else
    cargo test
  fi

format:
  cargo fmt

check:
  cargo clippy --all-targets -- -W clippy::pedantic
