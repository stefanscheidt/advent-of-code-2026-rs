use adv_code_2026::start_day;
use anyhow::{Context, Result, bail};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn color_index(c: char) -> Result<usize> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => bail!("invalid color: {c:?}"),
    }
}

fn parse_colors<R: BufRead>(reader: R) -> Result<Vec<usize>> {
    let input = std::io::read_to_string(reader)?;
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(color_index)
        .collect()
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
    Ok(total_distance(parse_colors(reader)?))
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let mut indices = parse_colors(reader)?;
    indices.sort_unstable_by_key(|&idx| Reverse(if idx == 0 { 6 } else { idx }));
    Ok(total_distance(indices))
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

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part1(input.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(3315, part1(reader)?);
            Ok(())
        })
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part2(input.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(5407, part2(reader)?);
            Ok(())
        })
    }
}
