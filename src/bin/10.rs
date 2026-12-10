use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "10";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Pos = (usize, usize);

struct Region {
    cells: Vec<u8>,
    width: usize,
    height: usize,
    robots: Vec<Pos>,
}

impl Region {
    fn from_lines<I, S>(lines: I) -> Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut cells = Vec::new();
        let mut width: Option<usize> = None;
        let mut height = 0;
        let mut robots = Vec::new();

        for (r, line) in lines.into_iter().enumerate() {
            let row = line.as_ref().as_bytes();
            if let Some(w) = width {
                ensure!(
                    row.len() == w,
                    "inconsistent row width at row {r}: expected {w}, got {}",
                    row.len()
                );
            } else {
                ensure!(!row.is_empty(), "region row {r} is empty");
                width = Some(row.len());
            }

            for (c, &tile) in row.iter().enumerate() {
                if tile == b'@' {
                    robots.push((r, c));
                }
            }
            cells.extend_from_slice(row);
            height += 1;
        }

        ensure!(!cells.is_empty(), "empty region");
        Ok(Self {
            cells,
            width: width.unwrap_or(0),
            height,
            robots,
        })
    }

    const fn index(&self, (r, c): Pos) -> usize {
        r * self.width + c
    }

    fn neighbors(&self, idx: usize) -> impl Iterator<Item = usize> {
        let r = idx / self.width;
        let c = idx % self.width;
        [
            (r > 0).then(|| idx - self.width),
            (r + 1 < self.height).then(|| idx + self.width),
            (c > 0).then(|| idx - 1),
            (c + 1 < self.width).then(|| idx + 1),
        ]
        .into_iter()
        .flatten()
    }
}

fn parse_regions<R: BufRead>(reader: R) -> Result<Vec<Region>> {
    let mut regions = Vec::new();
    let mut current = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                regions.push(Region::from_lines(&current)?);
                current.clear();
            }
        } else {
            current.push(trimmed.to_owned());
        }
    }

    if !current.is_empty() {
        regions.push(Region::from_lines(&current)?);
    }

    ensure!(!regions.is_empty(), "no regions found in input");
    Ok(regions)
}

fn min_steps_to_shelter(region: &Region, start: Pos) -> Result<usize> {
    ensure!(
        start.0 < region.height && start.1 < region.width,
        "start position {start:?} out of bounds ({}x{})",
        region.height,
        region.width
    );
    let start_idx = region.index(start);
    ensure!(
        region.cells[start_idx] != b'#',
        "start position {start:?} is on a wall"
    );

    let mut visited = vec![false; region.cells.len()];
    let mut queue = VecDeque::new();
    visited[start_idx] = true;
    queue.push_back((start_idx, 0usize));

    while let Some((idx, steps)) = queue.pop_front() {
        if region.cells[idx] == b'S' {
            return Ok(steps);
        }

        for nidx in region.neighbors(idx) {
            if region.cells[nidx] != b'#' && !visited[nidx] {
                visited[nidx] = true;
                queue.push_back((nidx, steps + 1));
            }
        }
    }

    bail!("no shelter reachable from {start:?}")
}

// Assumes each robot in a region is separated into its own walled-off component
// with its own shelter, so independent single-robot BFS per robot cannot cause
// collisions or shelter conflicts.
fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let regions = parse_regions(reader)?;
    let mut product = 1usize;

    for region in &regions {
        let mut region_steps = 0usize;
        for &start in &region.robots {
            region_steps += min_steps_to_shelter(region, start)?;
        }
        product = product
            .checked_mul(region_steps)
            .context("instruction product overflowed usize")?;
    }

    Ok(product)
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

    const EXAMPLE_REGION_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const EXAMPLE_REGION_2: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const EXAMPLE_REGION_3: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    const TEST: &str = concatcp!(
        EXAMPLE_REGION_1,
        "\n\n",
        EXAMPLE_REGION_2,
        "\n\n",
        EXAMPLE_REGION_3
    );

    #[rstest]
    #[case(EXAMPLE_REGION_1, (1, 1), 8)]
    #[case(EXAMPLE_REGION_1, (1, 7), 8)]
    #[case(EXAMPLE_REGION_1, (1, 13), 12)]
    #[case(EXAMPLE_REGION_2, (1, 1), 8)]
    #[case(EXAMPLE_REGION_2, (1, 7), 8)]
    #[case(EXAMPLE_REGION_2, (1, 13), 8)]
    #[case(EXAMPLE_REGION_2, (1, 19), 12)]
    #[case(EXAMPLE_REGION_3, (1, 1), 12)]
    #[case(EXAMPLE_REGION_3, (1, 9), 24)]
    #[case(EXAMPLE_REGION_3, (1, 17), 12)]
    fn test_min_steps_to_shelter(
        #[case] region_str: &str,
        #[case] start: Pos,
        #[case] expected: usize,
    ) -> Result<()> {
        let region = Region::from_lines(region_str.lines())?;
        assert_eq!(expected, min_steps_to_shelter(&region, start)?);
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE_REGION_1, 28)]
    #[case(EXAMPLE_REGION_2, 36)]
    #[case(EXAMPLE_REGION_3, 48)]
    fn test_example_region_total_steps(
        #[case] region_str: &str,
        #[case] expected: usize,
    ) -> Result<()> {
        let region = Region::from_lines(region_str.lines())?;
        let total: usize = region
            .robots
            .iter()
            .map(|&start| min_steps_to_shelter(&region, start))
            .sum::<Result<usize>>()?;
        assert_eq!(expected, total);
        Ok(())
    }

    #[test]
    fn test_parse_regions() -> Result<()> {
        let regions = parse_regions(TEST.as_bytes())?;
        assert_eq!(3, regions.len());
        assert_eq!(vec![(1, 1), (1, 7), (1, 13)], regions[0].robots);
        assert_eq!(vec![(1, 1), (1, 7), (1, 13), (1, 19)], regions[1].robots);
        assert_eq!(vec![(1, 1), (1, 9), (1, 17)], regions[2].robots);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(48_384, part1(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(48_467_607_552, part1(reader)?);
            Ok(())
        })
    }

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
