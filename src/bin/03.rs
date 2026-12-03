use adv_code_2026::start_day;
use anyhow::{Result, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

fn grid_size(grid: &[Vec<u8>]) -> Result<(usize, usize)> {
    let height = grid.len();
    let Some(width) = grid.first().map(Vec::len) else {
        return Ok((0, 0));
    };
    ensure!(
        grid.iter().all(|row| row.len() == width),
        "grid rows must have equal width"
    );
    Ok((width, height))
}

fn count_squares_at(grid: &[Vec<u8>], width: usize, height: usize, x: usize, y: usize) -> usize {
    if grid[y][x] != b'#' {
        return 0;
    }
    let s_max = (width - x).min(height - y) - 1;
    let mut count = 0;
    for s in 1..=s_max {
        if grid[y][x + s] == b'#' && grid[y + s][x] == b'#' && grid[y + s][x + s] == b'#' {
            count += 1;
        }
    }
    count
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let grid: Vec<Vec<u8>> = reader
        .lines()
        .map(|line| Ok(line?.into_bytes()))
        .collect::<Result<_>>()?;

    let (width, height) = grid_size(&grid)?;

    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            count += count_squares_at(&grid, width, height, x, y);
        }
    }

    Ok(count)
}

fn count_squares_rotated_at(
    grid: &[Vec<u8>],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> usize {
    if grid[y][x] != b'#' {
        return 0;
    }

    let mut count = 0;
    for dx in 1..=(width - 1 - x).min(height - 1 - y) {
        for dy in 0..=x.min(height - 1 - y - dx) {
            if grid[y + dy][x + dx] == b'#'
                && grid[y + dx][x - dy] == b'#'
                && grid[y + dx + dy][x + dx - dy] == b'#'
            {
                count += 1;
            }
        }
    }
    count
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let grid: Vec<Vec<u8>> = reader
        .lines()
        .map(|line| Ok(line?.into_bytes()))
        .collect::<Result<_>>()?;

    let (width, height) = grid_size(&grid)?;

    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            count += count_squares_rotated_at(&grid, width, height, x, y);
        }
    }

    Ok(count)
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

    #[rstest]
    #[case(
        "\
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[case(
        "\
.#..#
.....
.....
.#..#
.....
",
        1
    )]
    #[case(
        "\
.....
.....
.##..
.##..
.....
",
        1
    )]
    #[case(
        "\
#.###
.##.#
##.##
.#.#.
.##.#
",
        1
    )]
    #[case(
        "\
#..#
.##.
.##.
#..#
",
        2
    )]
    #[case(
        "\
#...#
.....
..#.#
.....
#.#.#
",
        2
    )]
    #[case(
        "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
        2
    )]
    #[case(
        "\
.##..
.##.#
.....
#.##.
..##.
",
        2
    )]
    #[case(
        "\
#.#.#
.....
#.#.#
.....
#.#.#
",
        5
    )]
    #[case(
        "\
#####
#####
#####
#####
#####
",
        30
    )]
    fn test_part1(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part1(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(309, part1(reader)?);
            Ok(())
        })
    }

    #[rstest]
    #[case(
        "\
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[case(
        "\
.#...
....#
.....
#....
...#.
",
        1
    )]
    #[case(
        "\
..#..
.....
#...#
.....
..#..
",
        1
    )]
    #[case(
        "\
....#..
.......
#......
.......
......#
.......
..#....
",
        1
    )]
    #[case(
        "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        6
    )]
    #[case(
        "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        6
    )]
    #[case(
        "\
#.###
.##.#
##.##
.#.#.
.##.#
",
        5
    )]
    #[case(
        "\
#######
#######
#######
#######
#######
#######
#######
",
        196
    )]
    fn test_part2(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part2(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(1321, part2(reader)?);
            Ok(())
        })
    }
}
