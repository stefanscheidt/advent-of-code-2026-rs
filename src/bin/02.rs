use adv_code_2026::start_day;
use anyhow::Result;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn color_index(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn total_distance<I: IntoIterator<Item = usize>>(indices: I) -> usize {
    let (distance, _) = indices
        .into_iter()
        .fold((0, 0), |(distance, current), target| {
            let step = (target + 5 - current) % 6 + 1;
            (distance + step, target)
        });
    distance
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let input = std::io::read_to_string(reader)?;
    Ok(total_distance(input.chars().filter_map(color_index)))
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let input = std::io::read_to_string(reader)?;
    let mut indices: Vec<usize> = input.chars().filter_map(color_index).collect();
    indices.sort_unstable_by_key(|&idx| Reverse(if idx == 0 { 6 } else { idx }));
    Ok(total_distance(indices))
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
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part1(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        if !std::path::Path::new(INPUT_FILE).exists() {
            return Ok(());
        }
        let input_file = BufReader::new(File::open(INPUT_FILE)?);
        assert_eq!(3315, part1(input_file)?);
        Ok(())
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part2(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        if !std::path::Path::new(INPUT_FILE).exists() {
            return Ok(());
        }
        let input_file = BufReader::new(File::open(INPUT_FILE)?);
        assert_eq!(5407, part2(input_file)?);
        Ok(())
    }
}
