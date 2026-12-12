use adv_code_2026::start_day;
use anyhow::{Context, Error, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");
const MAX_VALUE: usize = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn parse_digit(s: &str) -> Result<usize> {
    match s.as_bytes() {
        [b @ b'0'..=b'9'] => Ok(usize::from(b - b'0')),
        _ => bail!("expected single digit (0..=9), got {s:?}"),
    }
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
            let divisor = rest.parse()?;
            ensure!(divisor != 0, "division by zero in button: {s:?}");
            Ok(Self::Divide(divisor))
        } else if let Some((a, b)) = inner.split_once("->") {
            Ok(Self::Replace(parse_digit(a)?, parse_digit(b)?))
        } else {
            let n = parse_digit(inner).with_context(|| format!("invalid button: {s:?}"))?;
            Ok(Self::Digit(n))
        }
    }
}

impl Button {
    #[must_use]
    fn press(self, n: usize) -> usize {
        match self {
            Self::Digit(a) => n * 10 + a,
            Self::Multiply(a) => n * a,
            Self::Divide(a) => n / a,
            Self::Replace(a, b) => replace_digit(n, a, b),
            Self::Octal => to_octal_digits(n),
            Self::Backspace => n / 10,
        }
    }
}

fn replace_digit(mut n: usize, a: usize, b: usize) -> usize {
    if n == 0 {
        return if a == 0 { b } else { 0 };
    }
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        let d = n % 10;
        let digit = if d == a { b } else { d };
        result += digit * place;
        n /= 10;
        place *= 10;
    }
    result
}

fn to_octal_digits(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        result += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    result
}

fn parse_buttons<R: BufRead>(mut reader: R) -> Result<Vec<Button>> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    line.split_whitespace().map(str::parse).collect()
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let buttons = parse_buttons(reader)?;

    // BFS over reachable values up to 3 button presses starting from 0.
    let mut reachable = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for val in frontier {
            for &button in &buttons {
                let next = button.press(val);
                if reachable.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    Ok(reachable.into_iter().sum())
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let buttons = parse_buttons(reader)?;

    // Traverse all reachable values <= MAX_VALUE starting from 0.
    let mut visited = [false; MAX_VALUE + 1];
    visited[0] = true;
    let mut stack = vec![0];
    let mut sum = 0;

    while let Some(val) = stack.pop() {
        for &button in &buttons {
            let next = button.press(val);
            if next <= MAX_VALUE && !visited[next] {
                visited[next] = true;
                sum += next;
                stack.push(next);
            }
        }
    }

    Ok(sum)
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
        let buttons = parse_buttons(TEST.as_bytes())?;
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

    #[rstest]
    #[case(Button::Digit(3), 0, 3)]
    #[case(Button::Digit(3), 3, 33)]
    #[case(Button::Digit(0), 5, 50)]
    #[case(Button::Digit(0), 0, 0)]
    #[case(Button::Multiply(11), 0, 0)]
    #[case(Button::Multiply(11), 123, 1353)]
    #[case(Button::Multiply(9), 9, 81)]
    #[case(Button::Divide(7), 118, 16)]
    #[case(Button::Divide(7), 16, 2)]
    #[case(Button::Divide(2), 9, 4)]
    #[case(Button::Replace(1, 8), 101, 808)]
    #[case(Button::Replace(0, 8), 0, 8)]
    #[case(Button::Replace(1, 8), 0, 0)]
    #[case(Button::Replace(1, 0), 10, 0)]
    #[case(Button::Octal, 0, 0)]
    #[case(Button::Octal, 123, 173)]
    #[case(Button::Octal, 173, 255)]
    #[case(Button::Octal, 9, 11)]
    #[case(Button::Octal, 11, 13)]
    #[case(Button::Backspace, 26, 2)]
    #[case(Button::Backspace, 2, 0)]
    #[case(Button::Backspace, 0, 0)]
    fn test_press_button(#[case] button: Button, #[case] input: usize, #[case] expected: usize) {
        assert_eq!(expected, button.press(input));
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(4268, part1(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(19_411, part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(35_332_647, part2(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(40_602_650, part2(reader)?);
            Ok(())
        })
    }
}
