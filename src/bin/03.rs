use adv_code_2026::start_day;
use anyhow::{Result, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Clone, Copy)]
enum Rotation {
    Aligned,
    Any,
}

struct Grid {
    cells: Vec<Vec<u8>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn new(cells: Vec<Vec<u8>>) -> Result<Self> {
        let height = cells.len();
        let width = cells.first().map_or(0, Vec::len);
        ensure!(
            cells.iter().all(|row| row.len() == width),
            "grid rows must have equal width"
        );
        Ok(Self {
            cells,
            width,
            height,
        })
    }

    fn from_reader<R: BufRead>(reader: R) -> Result<Self> {
        let cells = reader
            .lines()
            .map(|line| Ok(line?.into_bytes()))
            .collect::<Result<_>>()?;
        Self::new(cells)
    }

    #[allow(clippy::similar_names)]
    fn count_squares_at(&self, x: usize, y: usize, rotation: Rotation) -> usize {
        if x >= self.width || y >= self.height || self.cells[y][x] != b'#' {
            return 0;
        }

        let dx_max = (self.width - x).min(self.height - y) - 1;
        let mut count = 0;
        for dx in 1..=dx_max {
            let dy_max = match rotation {
                Rotation::Aligned => 0,
                Rotation::Any => x.min(self.height - 1 - y - dx),
            };
            for dy in 0..=dy_max {
                if self.cells[y + dy][x + dx] == b'#'
                    && self.cells[y + dx][x - dy] == b'#'
                    && self.cells[y + dx + dy][x + dx - dy] == b'#'
                {
                    count += 1;
                }
            }
        }
        count
    }

    fn count_squares(&self, rotation: Rotation) -> usize {
        let mut count = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                count += self.count_squares_at(x, y, rotation);
            }
        }
        count
    }
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    Ok(Grid::from_reader(reader)?.count_squares(Rotation::Aligned))
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    Ok(Grid::from_reader(reader)?.count_squares(Rotation::Any))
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
