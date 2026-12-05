use adv_code_2026::start_day;
use anyhow::{Context, Error, Result};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .with_context(|| format!("expected bracketed button, got {s:?}"))?;

        if inner == "oct" {
            Ok(Self::Octal)
        } else if inner == "bksp" {
            Ok(Self::Backspace)
        } else if let Some(rest) = inner.strip_prefix('*') {
            Ok(Self::Multiply(rest.parse()?))
        } else if let Some(rest) = inner.strip_prefix('/') {
            Ok(Self::Divide(rest.parse()?))
        } else if let Some((a, b)) = inner.split_once("->") {
            Ok(Self::Replace(a.parse()?, b.parse()?))
        } else {
            let n = inner
                .parse()
                .with_context(|| format!("invalid button: {s:?}"))?;
            Ok(Self::Digit(n))
        }
    }
}

fn parse_buttons<R: BufRead>(mut reader: R) -> Result<Vec<Button>> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    line.split_whitespace().map(str::parse).collect()
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let _buttons = parse_buttons(reader)?;
    // TODO: Solve Part 1 of the puzzle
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
    use rstest::rstest;
    // use adv_code_2026::with_input;

    const TEST: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[rstest]
    #[case("[3]", Button::Digit(3))]
    #[case("[9]", Button::Digit(9))]
    #[case("[*9]", Button::Multiply(9))]
    #[case("[*11]", Button::Multiply(11))]
    #[case("[/2]", Button::Divide(2))]
    #[case("[/7]", Button::Divide(7))]
    #[case("[1->8]", Button::Replace(1, 8))]
    #[case("[0->8]", Button::Replace(0, 8))]
    #[case("[1->9]", Button::Replace(1, 9))]
    #[case("[oct]", Button::Octal)]
    #[case("[bksp]", Button::Backspace)]
    fn test_parse_button(#[case] input: &str, #[case] expected: Button) -> Result<()> {
        assert_eq!(expected, input.parse()?);
        Ok(())
    }

    #[test]
    fn test_parse_buttons_example() -> Result<()> {
        let buttons = parse_buttons(BufReader::new(TEST.as_bytes()))?;
        assert_eq!(
            vec![
                Button::Digit(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace,
            ],
            buttons
        );
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        // TODO: Set the expected answer for the test input (4268) once Part 1 is implemented
        assert_eq!(0, part1(BufReader::new(TEST.as_bytes()))?);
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
