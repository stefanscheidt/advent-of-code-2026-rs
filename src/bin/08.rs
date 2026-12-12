use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const PART2_OFFSET: u64 = 100_000_000_000_000;

#[derive(Debug, PartialEq, Eq)]
struct Params {
    seed: String,
    password_start: u64,
    password_length: usize,
}

fn parse_input<R: BufRead>(reader: R) -> Result<Params> {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (key, value) = trimmed
            .split_once(':')
            .with_context(|| format!("expected `Key: Value` line, got {trimmed:?}"))?;
        let value = value.trim();
        match key.trim() {
            "Seed" => seed = Some(value.to_owned()),
            "Password start" => {
                password_start = Some(
                    value
                        .parse()
                        .with_context(|| format!("invalid Password start: {value:?}"))?,
                );
            }
            "Password length" => {
                password_length = Some(
                    value
                        .parse()
                        .with_context(|| format!("invalid Password length: {value:?}"))?,
                );
            }
            other => bail!("unexpected parameter key: {other:?}"),
        }
    }

    let seed = seed.context("missing `Seed` parameter")?;
    let password_start = password_start.context("missing `Password start` parameter")?;
    let password_length = password_length.context("missing `Password length` parameter")?;
    ensure!(
        password_start >= 1,
        "Password start must be >= 1, got {password_start}"
    );

    Ok(Params {
        seed,
        password_start,
        password_length,
    })
}

/// Resolves the character at 0-based index `idx` by backtracking through extension steps
/// until landing inside `seed`.
fn letter(seed: &[char], mut idx: u64) -> Result<char> {
    let size = u64::try_from(seed.len())?;
    if idx >= size {
        ensure!(size >= 2, "seed must have at least 2 chars to extend");
    }

    while idx >= size {
        // Offset past the initial seed; step `n` writes `n` chars after `n*(n-1)/2` chars.
        idx -= size;

        // Largest `n >= 1` with `n*(n-1)/2 <= idx`, i.e. the step that wrote index `idx`.
        let n = u64::try_from((1 + 8 * u128::from(idx)).isqrt().div_ceil(2))?;
        let block_start = u64::try_from(u128::from(n) * u128::from(n - 1) / 2)?;

        // Step `n` reversed `[n-1 .. 2*n-1]`, so offset `idx - block_start` maps back to `2*(n-1) - (idx - block_start)`.
        idx = 2 * (n - 1) - (idx - block_start);
    }

    Ok(seed[usize::try_from(idx)?])
}

fn password<R: BufRead>(reader: R, offset: u64) -> Result<String> {
    let params = parse_input(reader)?;
    let seed: Vec<char> = params.seed.chars().collect();
    let from = (params.password_start - 1)
        .checked_add(offset)
        .context("password start overflow")?;
    let len = u64::try_from(params.password_length).context("password length overflow")?;
    let to = from.checked_add(len).context("password end overflow")?;

    (from..to).map(|i| letter(&seed, i)).collect()
}

fn part1<R: BufRead>(reader: R) -> Result<String> {
    password(reader, 0)
}

fn part2<R: BufRead>(reader: R) -> Result<String> {
    password(reader, PART2_OFFSET)
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");
    let input_file = BufReader::new(
        File::open(INPUT_FILE).with_context(|| format!("failed to open {INPUT_FILE}"))?,
    );
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    let input_file = BufReader::new(
        File::open(INPUT_FILE).with_context(|| format!("failed to open {INPUT_FILE}"))?,
    );
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use adv_code_2026::with_input;
    use rstest::rstest;

    const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_parse_input() -> Result<()> {
        let params = parse_input(TEST.as_bytes())?;
        assert_eq!(
            Params {
                seed: "abcde".to_owned(),
                password_start: 60,
                password_length: 8,
            },
            params
        );
        Ok(())
    }

    #[rstest]
    #[case(0, 'a')]
    #[case(4, 'e')]
    #[case(5, 'a')]
    #[case(6, 'c')]
    #[case(7, 'b')]
    #[case(8, 'e')]
    #[case(59, 'd')]
    #[case(60, 'c')]
    #[case(100_000_000_000_059, 'e')]
    fn test_letter(#[case] idx: u64, #[case] expected: char) -> Result<()> {
        let seed: Vec<char> = "abcde".chars().collect();
        assert_eq!(expected, letter(&seed, idx)?);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!("dceacbed", part1(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("qrchgnvjnqjhgnqr", part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!("edebcaac", part2(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("hgqnvjrchhjqrchg", part2(reader)?);
            Ok(())
        })
    }
}
