use adv_code_2026::start_day;
use anyhow::{Result, ensure};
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
        if let Ok(id) = line?.trim().parse::<usize>() {
            *counts.entry(id).or_insert(0) += 1;
        }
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
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {result}");
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(186_276, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        if !std::path::Path::new(INPUT_FILE).exists() {
            return Ok(());
        }
        let input_file = BufReader::new(File::open(INPUT_FILE)?);
        assert_eq!(126_865_256, part1(input_file)?);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(193_050, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        if !std::path::Path::new(INPUT_FILE).exists() {
            return Ok(());
        }
        let input_file = BufReader::new(File::open(INPUT_FILE)?);
        assert_eq!(22_929_900, part2(input_file)?);
        Ok(())
    }
}
