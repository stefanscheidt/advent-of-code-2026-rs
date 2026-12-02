use anyhow::Result;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

pub fn start_day(day: &str) {
    println!("Advent of Code 2026 - Day {day:0>2}");
}

/// Runs `check` with a [`BufReader`] for `input_file` if it exists.
///
/// # Errors
/// Returns an error if opening `input_file` fails or if `check` returns an error.
pub fn with_input<F>(input_file: &str, check: F) -> Result<()>
where
    F: FnOnce(BufReader<File>) -> Result<()>,
{
    if !Path::new(input_file).exists() {
        return Ok(());
    }
    let reader = BufReader::new(File::open(input_file)?);
    check(reader)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        start_day("00");
    }
}
