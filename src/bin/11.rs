use adv_code_2026::start_day;
use anyhow::{Context, Error, Result, bail};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");
const PI_ITEM_ID: i64 = 2026;

/// Non-empty closed integer interval `[lo, hi]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    lo: i64,
    hi: i64,
}

impl Interval {
    const fn new(lo: i64, hi: i64) -> Option<Self> {
        if lo <= hi {
            Some(Self { lo, hi })
        } else {
            None
        }
    }

    const fn point(n: i64) -> Self {
        Self { lo: n, hi: n }
    }

    const fn clamp_min(self, min: i64) -> Option<Self> {
        let lo = if self.lo > min { self.lo } else { min };
        Self::new(lo, self.hi)
    }

    const fn clamp_max(self, max: i64) -> Option<Self> {
        let hi = if self.hi < max { self.hi } else { max };
        Self::new(self.lo, hi)
    }

    /// Number of integers contained in `[lo, hi]`.
    const fn len(self) -> u64 {
        self.hi.abs_diff(self.lo) + 1
    }
}

/// Sorted, disjoint, non-adjacent collection of closed integer intervals.
#[derive(Debug, Clone, PartialEq, Eq)]
struct IntervalSet(Vec<Interval>);

impl IntervalSet {
    fn singleton(n: i64) -> Self {
        Self(vec![Interval::point(n)])
    }

    /// Normalizes arbitrary intervals into sorted, disjoint, non-adjacent form.
    fn from_merged(mut intervals: Vec<Interval>) -> Self {
        intervals.sort_unstable();
        let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
        for iv in intervals {
            if let Some(last) = merged.last_mut()
                && iv.lo <= last.hi.saturating_add(1)
            {
                if iv.hi > last.hi {
                    last.hi = iv.hi;
                }
            } else {
                merged.push(iv);
            }
        }
        Self(merged)
    }

    /// Computes the set of inverse-image intervals before executing `instr`.
    fn invert_step(self, instr: Instruction) -> Self {
        let mut next = Vec::with_capacity(self.0.len() * 2);
        for post in self.0 {
            instr.invert_interval(post, &mut next);
        }
        Self::from_merged(next)
    }

    /// Total number of integers covered by this set.
    fn count(&self) -> u64 {
        self.0.iter().copied().map(Interval::len).sum()
    }
}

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

    /// Maps a post-operation interval back to its pre-operation interval.
    const fn invert_interval(self, post: Interval) -> Interval {
        match self {
            Self::Add(x) => Interval {
                lo: post.lo - x,
                hi: post.hi - x,
            },
            Self::SubFrom(x) => Interval {
                lo: x - post.hi,
                hi: x - post.lo,
            },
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

    /// Restricts `interval` to values satisfying this condition.
    const fn filter_true(self, interval: Interval) -> Option<Interval> {
        match self {
            Self::Lt(y) => interval.clamp_max(y - 1),
            Self::Gt(y) => interval.clamp_min(y + 1),
        }
    }

    /// Restricts `interval` to values failing this condition.
    const fn filter_false(self, interval: Interval) -> Option<Interval> {
        match self {
            Self::Lt(y) => interval.clamp_min(y),
            Self::Gt(y) => interval.clamp_max(y),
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

    /// Pushes all valid inverse-image intervals of `post` under this instruction into `out`.
    fn invert_interval(self, post: Interval, out: &mut Vec<Interval>) {
        let pre = self.op.invert_interval(post);
        match self.cond {
            Some(cond) => {
                if let Some(applied) = cond.filter_true(pre) {
                    out.push(applied);
                }
                if let Some(skipped) = cond.filter_false(post) {
                    out.push(skipped);
                }
            }
            None => out.push(pre),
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
        .fold(PI_ITEM_ID, |acc, instr| instr.apply(acc)))
}

/// Counts all integer initial values that produce `PI_ITEM_ID` after executing the program.
fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let instructions = parse_program(reader)?;
    let inverse_image = instructions
        .into_iter()
        .rev()
        .fold(IntervalSet::singleton(PI_ITEM_ID), IntervalSet::invert_step);
    Ok(inverse_image.count())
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

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(8_523_187, part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(40, part2(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(213_349_098_628_744, part2(reader)?);
            Ok(())
        })
    }
}
