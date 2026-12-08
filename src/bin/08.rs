use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Debug, PartialEq, Eq)]
struct Params {
    seed: String,
    password_start: usize,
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

fn extend_seed(seed: &str, min_len: usize) -> Result<String> {
    let mut chars: Vec<char> = seed.chars().collect();
    let mut step = 1;

    while chars.len() < min_len {
        let start = step - 1;
        let end = start + step;
        ensure!(
            end <= chars.len(),
            "string length {} too short for step {step} (need {end})",
            chars.len()
        );
        chars.reserve(step);
        for i in (start..end).rev() {
            let ch = chars[i];
            chars.push(ch);
        }
        step += 1;
    }

    Ok(chars.into_iter().collect())
}

fn part1<R: BufRead>(reader: R) -> Result<String> {
    let params = parse_input(reader)?;
    let start = params.password_start - 1;
    let required_len = start
        .checked_add(params.password_length)
        .context("password bounds overflow")?;
    let extended = extend_seed(&params.seed, required_len)?;

    Ok(extended
        .chars()
        .skip(start)
        .take(params.password_length)
        .collect())
}

// fn part2<R: BufRead>(reader: R) -> Result<usize> {
//     // TODO: Solve Part 2 of the puzzle
//     for line in reader.lines() {
//         let _line = line?;
//     }
//     Ok(0)
// }

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    // println!("\n=== Part 2 ===");
    // let input_file = BufReader::new(File::open(INPUT_FILE)?);
    // let result = time_snippet!(part2(input_file)?);
    // println!("Result = {result}");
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
        let params = parse_input(BufReader::new(TEST.as_bytes()))?;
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
    #[case("abcde", 5, "abcde")]
    #[case("abcde", 6, "abcdea")]
    #[case("abcde", 8, "abcdeacb")]
    #[case("abcde", 11, "abcdeacbedc")]
    #[case("abcde", 15, "abcdeacbedccaed")]
    #[case("abcde", 20, "abcdeacbedccaedebcae")]
    #[case("abcde", 26, "abcdeacbedccaedebcaecdebca")]
    fn test_extend_seed(
        #[case] seed: &str,
        #[case] min_len: usize,
        #[case] expected: &str,
    ) -> Result<()> {
        assert_eq!(expected, extend_seed(seed, min_len)?);
        Ok(())
    }

    #[test]
    fn test_extend_seed_short_error() {
        assert!(extend_seed("a", 3).is_err());
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!("dceacbed", part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("qrchgnvjnqjhgnqr", part1(reader)?);
            Ok(())
        })
    }

    // #[test]
    // fn test_part2() -> Result<()> {
    //     // TODO: Set the expected answer for the test input
    //     assert_eq!(0, part2(BufReader::new(TEST.as_bytes()))?);
    //     Ok(())
    // }

    // #[test]
    // fn test_part2_with_input() -> Result<()> {
    //     with_input(INPUT_FILE, |reader| {
    //         assert_eq!(0, part2(reader)?);
    //         Ok(())
    //     })
    // }
}
