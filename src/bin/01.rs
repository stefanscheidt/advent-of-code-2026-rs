use adv_code_2026::start_day;
use anyhow::{Context, Result, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn count_ids<R: BufRead>(reader: R) -> Result<HashMap<usize, usize>> {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = trimmed
            .parse::<usize>()
            .with_context(|| format!("invalid ID: {trimmed:?}"))?;
        *counts.entry(id).or_insert(0) += 1;
    }

    Ok(counts)
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let top3: Vec<_> = count_ids(reader)?
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .collect();

    ensure!(top3.len() == 3, "expected at least 3 distinct IDs");

    Ok(top3.into_iter().map(|(id, _)| id).product())
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let bottom3: Vec<_> = count_ids(reader)?
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .collect();

    ensure!(bottom3.len() == 3, "expected at least 3 distinct IDs");

    Ok(bottom3.into_iter().map(|(id, _)| id).product())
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

    const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(186_276, part1(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(126_865_256, part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(193_050, part2(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(22_929_900, part2(reader)?);
            Ok(())
        })
    }
}
