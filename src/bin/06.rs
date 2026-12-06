use adv_code_2026::start_day;
use anyhow::{Context, Result, bail};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (left, right) = line
            .split_once('-')
            .with_context(|| format!("invalid line: {line}"))?;
        let id: usize = left.parse()?;

        for neighbor_str in right.split(',') {
            let neighbor: usize = neighbor_str.parse()?;
            adj.entry(id).or_default().insert(neighbor);
            adj.entry(neighbor).or_default().insert(id);
        }
    }

    while adj.len() > 1 {
        let border: Vec<usize> = adj
            .iter()
            .filter_map(|(&id, neighbors)| matches!(neighbors.len(), 2 | 3).then_some(id))
            .collect();

        if border.is_empty() {
            bail!("no border nodes found with {} nodes remaining", adj.len());
        }

        for id in border {
            if let Some(neighbors) = adj.remove(&id) {
                for neighbor in neighbors {
                    if let Some(set) = adj.get_mut(&neighbor) {
                        set.remove(&id);
                    }
                }
            }
        }
    }

    adj.into_keys().next().context("no center node found")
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

    const TEST_THREE_BY_THREE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    // 5x5 grid numbered 1..=25 row-wise; center is 13
    const TEST_FIVE_BY_FIVE: &str = "\
1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25
";

    #[test]
    fn test_part1_three_by_three() -> Result<()> {
        assert_eq!(6, part1(BufReader::new(TEST_THREE_BY_THREE.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_five_by_five() -> Result<()> {
        assert_eq!(13, part1(BufReader::new(TEST_FIVE_BY_FIVE.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(1282, part1(reader)?);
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
