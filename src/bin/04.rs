use adv_code_2026::start_day;
use anyhow::Result;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "04";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn distinct_known_count(barcode: &[u8]) -> usize {
    barcode
        .iter()
        .filter(|&&b| b.is_ascii_lowercase())
        .fold(0_u32, |mask, &b| mask | (1 << (b - b'a')))
        .count_ones() as usize
}

fn is_valid_period(barcode: &[u8], period: usize) -> bool {
    (0..period).all(|offset| {
        let mut known = barcode[offset..]
            .iter()
            .step_by(period)
            .copied()
            .filter(|&b| b != b'?');
        known.next().is_none_or(|first| known.all(|b| b == first))
    })
}

fn min_period(barcode: &[u8]) -> usize {
    let n = barcode.len();
    if n == 0 {
        return 0;
    }
    let start = distinct_known_count(barcode).max(1);
    (start..=n)
        .find(|&k| is_valid_period(barcode, k))
        .unwrap_or(n)
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let mut total = 0;
    for line in reader.lines() {
        let line = line?;
        let barcode = line.trim().as_bytes();
        if !barcode.is_empty() {
            total += min_period(barcode);
        }
    }
    Ok(total)
}

fn part2<R: BufRead>(mut reader: R) -> Result<usize> {
    let mut barcode = Vec::new();
    reader.read_to_end(&mut barcode)?;
    barcode.retain(|b| !b.is_ascii_whitespace());
    Ok(min_period(&barcode))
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
    use adv_code_2026::with_input;
    use rstest::rstest;

    const TEST_PART1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_part1_examples(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part1(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(16, part1(BufReader::new(TEST_PART1.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(7897, part1(reader)?);
            Ok(())
        })
    }

    const TEST_PART2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(16, part2(BufReader::new(TEST_PART2.as_bytes()))?);
        Ok(())
    }

    // #[test]
    // fn test_part2_with_input() -> Result<()> {
    //     with_input(INPUT_FILE, |reader| {
    //         assert_eq!(0, part2(reader)?);
    //         Ok(())
    //     })
    // }
}
