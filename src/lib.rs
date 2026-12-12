use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufReader, ErrorKind};
use std::path::Path;

pub fn start_day(day: &str) {
    println!("Advent of Code 2026 - Day {day:0>2}");
}

/// Runs `check` with a [`BufReader`] for `input_file` if it exists.
///
/// # Errors
/// Returns an error if opening `input_file` fails or if `check` returns an error.
pub fn with_input<P, F>(input_file: P, check: F) -> Result<()>
where
    P: AsRef<Path>,
    F: FnOnce(BufReader<File>) -> Result<()>,
{
    let path = input_file.as_ref();
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => {
            return Err(err).with_context(|| format!("failed to open {}", path.display()));
        }
    };
    check(BufReader::new(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        start_day("00");
    }
}
