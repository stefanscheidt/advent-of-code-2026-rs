use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Coord = (i64, i64);

enum Expr {
    At(Coord),
    Offset { dx: i64, dy: i64, base: String },
    Between { a: String, b: String },
}

enum Frame {
    Visit(String),
    Compute { name: String, expr: Expr },
}

fn parse_pair(s: &str) -> Result<Coord> {
    let (x, y) = s
        .split_once(',')
        .with_context(|| format!("expected 'x,y', got '{s}'"))?;
    Ok((x.parse()?, y.parse()?))
}

fn parse_expr(raw: &str) -> Result<Expr> {
    if let Some(coords) = raw.strip_prefix("at ") {
        return Ok(Expr::At(parse_pair(coords)?));
    }
    if let Some(rest) = raw.strip_prefix("between ") {
        let (a, b) = rest
            .split_once(" and ")
            .with_context(|| format!("expected 'A and B', got '{rest}'"))?;
        return Ok(Expr::Between {
            a: a.to_string(),
            b: b.to_string(),
        });
    }
    if let Some((delta, base)) = raw.split_once(" from ") {
        let (dx, dy) = parse_pair(delta)?;
        return Ok(Expr::Offset {
            dx,
            dy,
            base: base.to_string(),
        });
    }
    bail!("unrecognized instruction: '{raw}'");
}

fn parse_instructions<R: BufRead>(reader: R) -> Result<HashMap<String, String>> {
    let mut instructions = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let (name, expr) = line
            .split_once(" is ")
            .with_context(|| format!("invalid line: '{line}'"))?;
        instructions.insert(name.to_string(), expr.to_string());
    }
    Ok(instructions)
}

fn resolve_target(instructions: &HashMap<String, String>, target: &str) -> Result<Coord> {
    let mut resolved: HashMap<String, Coord> = HashMap::new();
    let mut visiting: HashSet<String> = HashSet::new();
    let mut stack = vec![Frame::Visit(target.to_string())];

    while let Some(frame) = stack.pop() {
        match frame {
            Frame::Visit(name) => {
                if resolved.contains_key(&name) {
                    continue;
                }
                ensure!(
                    visiting.insert(name.clone()),
                    "cycle detected involving '{name}'"
                );

                let raw = instructions
                    .get(&name)
                    .with_context(|| format!("missing instruction for '{name}'"))?;

                let expr = parse_expr(raw)?;
                match &expr {
                    Expr::At(coord) => {
                        visiting.remove(&name);
                        resolved.insert(name, *coord);
                    }
                    Expr::Offset { base, .. } => {
                        let base = base.clone();
                        stack.push(Frame::Compute { name, expr });
                        stack.push(Frame::Visit(base));
                    }
                    Expr::Between { a, b } => {
                        let (a, b) = (a.clone(), b.clone());
                        stack.push(Frame::Compute { name, expr });
                        stack.push(Frame::Visit(b));
                        stack.push(Frame::Visit(a));
                    }
                }
            }
            Frame::Compute { name, expr } => {
                let coord = match expr {
                    Expr::At(c) => c,
                    Expr::Offset { dx, dy, base } => {
                        let &(bx, by) = resolved
                            .get(&base)
                            .with_context(|| format!("unresolved dependency '{base}'"))?;
                        (bx + dx, by + dy)
                    }
                    Expr::Between { a, b } => {
                        let &(ax, ay) = resolved
                            .get(&a)
                            .with_context(|| format!("unresolved dependency '{a}'"))?;
                        let &(bx, by) = resolved
                            .get(&b)
                            .with_context(|| format!("unresolved dependency '{b}'"))?;
                        ensure!(
                            ax & 1 == bx & 1 && ay & 1 == by & 1,
                            "non-integer midpoint between '{a}' and '{b}'"
                        );
                        (i64::midpoint(ax, bx), i64::midpoint(ay, by))
                    }
                };

                visiting.remove(&name);
                resolved.insert(name, coord);
            }
        }
    }

    resolved
        .get(target)
        .copied()
        .with_context(|| format!("failed to resolve '{target}'"))
}

fn part1<R: BufRead>(reader: R) -> Result<String> {
    let instructions = parse_instructions(reader)?;
    let (x, y) = resolve_target(&instructions, "SHOVEL")?;
    Ok(format!("{x},{y}"))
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
    use adv_code_2026::with_input;
    use rstest::rstest;

    const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!("10185,13797", part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }

    #[rstest]
    #[case("A", (10606, 13707))]
    #[case("B", (10623, 13546))]
    #[case("C", (10410, 13777))]
    #[case("D", (10501, 13717))]
    #[case("E", (10379, 13888))]
    #[case("F", (9960, 13817))]
    #[case("SHOVEL", (10185, 13797))]
    fn test_example_locations(#[case] name: &str, #[case] expected: Coord) -> Result<()> {
        let instructions = parse_instructions(BufReader::new(TEST.as_bytes()))?;
        assert_eq!(expected, resolve_target(&instructions, name)?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("10976,14391", part1(reader)?);
            Ok(())
        })
    }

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
