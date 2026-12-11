use adv_code_2026::start_day;
use anyhow::{Context, Error, Result, bail};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");
const INITIAL_ACC: i64 = 2026;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

impl Op {
    const fn apply(self, n: i64) -> i64 {
        match self {
            Self::Add(x) => n + x,
            Self::SubFrom(x) => x - n,
        }
    }
}

impl FromStr for Op {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        if let Some(x) = s.strip_prefix("acc = acc + ") {
            Ok(Self::Add(
                x.parse()
                    .with_context(|| format!("invalid operand: {x:?}"))?,
            ))
        } else if let Some(x) = s
            .strip_prefix("acc = ")
            .and_then(|rest| rest.strip_suffix(" - acc"))
        {
            Ok(Self::SubFrom(
                x.parse()
                    .with_context(|| format!("invalid operand: {x:?}"))?,
            ))
        } else {
            bail!("invalid operation: {s:?}");
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    const fn matches(self, n: i64) -> bool {
        match self {
            Self::Lt(y) => n < y,
            Self::Gt(y) => n > y,
        }
    }
}

impl FromStr for Cond {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        if let Some(y) = s.strip_prefix("acc < ") {
            Ok(Self::Lt(
                y.parse()
                    .with_context(|| format!("invalid threshold: {y:?}"))?,
            ))
        } else if let Some(y) = s.strip_prefix("acc > ") {
            Ok(Self::Gt(
                y.parse()
                    .with_context(|| format!("invalid threshold: {y:?}"))?,
            ))
        } else {
            bail!("invalid condition: {s:?}");
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl Instruction {
    const fn apply(self, n: i64) -> i64 {
        match self.cond {
            Some(cond) if !cond.matches(n) => n,
            _ => self.op.apply(n),
        }
    }
}

impl FromStr for Instruction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let (op_str, cond_str) = match s.trim().split_once(" if ") {
            Some((op, cond)) => (op, Some(cond)),
            None => (s.trim(), None),
        };

        Ok(Self {
            op: op_str.parse()?,
            cond: cond_str.map(str::parse).transpose()?,
        })
    }
}

fn parse_program<R: BufRead>(reader: R) -> Result<Vec<Instruction>> {
    let mut instructions = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        instructions.push(trimmed.parse()?);
    }
    Ok(instructions)
}

fn part1<R: BufRead>(reader: R) -> Result<i64> {
    let instructions = parse_program(reader)?;
    Ok(instructions
        .into_iter()
        .fold(INITIAL_ACC, |acc, instr| instr.apply(acc)))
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

    const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(3545, part1(TEST.as_bytes())?);
        Ok(())
    }

    #[rstest]
    #[case("acc = acc + -3", 11, 8)]
    #[case("acc = 93 - acc", 8, 85)]
    #[case("acc = acc + 10 if acc < 100", 90, 100)]
    #[case("acc = acc + 10 if acc < 100", 100, 100)]
    #[case("acc = 2109 - acc if acc > 1055", 1056, 1053)]
    #[case("acc = 2109 - acc if acc > 1055", 1055, 1055)]
    fn test_instruction_apply(
        #[case] line: &str,
        #[case] acc: i64,
        #[case] expected: i64,
    ) -> Result<()> {
        let instr: Instruction = line.parse()?;
        assert_eq!(expected, instr.apply(acc));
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
