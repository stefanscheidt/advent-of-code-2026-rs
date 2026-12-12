use adv_code_2026::start_day;
use anyhow::{Context, Result};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "NN"; // TODO: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    // TODO: Solve Part 1 of the puzzle
    for line in reader.lines() {
        let _line = line?;
    }
    Ok(0)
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
    let input_file = BufReader::new(
        File::open(INPUT_FILE).with_context(|| format!("failed to open {INPUT_FILE}"))?,
    );
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {result}");
    //endregion

    //region Part 2
    // println!("\n=== Part 2 ===");
    // let input_file = BufReader::new(
    //     File::open(INPUT_FILE).with_context(|| format!("failed to open {INPUT_FILE}"))?,
    // );
    // let result = time_snippet!(part2(input_file)?);
    // println!("Result = {result}");
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    // use adv_code_2026::with_input;

    const TEST: &str = "\
<TEST-INPUT>
"; // TODO: Add the test input

    #[test]
    fn test_part1() -> Result<()> {
        // TODO: Set the expected answer for the test input
        assert_eq!(0, part1(TEST.as_bytes())?);
        Ok(())
    }

    // #[test]
    // fn test_part1_with_input() -> Result<()> {
    //     with_input(INPUT_FILE, |reader| {
    //         assert_eq!(0, part1(reader)?);
    //         Ok(())
    //     })
    // }

    // #[test]
    // fn test_part2() -> Result<()> {
    //     // TODO: Set the expected answer for the test input
    //     assert_eq!(0, part2(TEST.as_bytes())?);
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
