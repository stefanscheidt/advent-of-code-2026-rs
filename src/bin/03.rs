use adv_code_2026::start_day;
use anyhow::{Context, Result, ensure};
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
    cells: Vec<u8>,
    width: usize,
    height: usize,
}

impl Grid {
    fn from_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut cells = Vec::new();
        let mut width = None;
        let mut height = 0;

        for line in reader.lines() {
            let line = line?;
            let row = line.as_bytes();
            match width {
                Some(w) => ensure!(row.len() == w, "grid rows must have equal width"),
                None => width = Some(row.len()),
            }
            cells.extend_from_slice(row);
            height += 1;
        }

        Ok(Self {
            cells,
            width: width.unwrap_or(0),
            height,
        })
    }

    fn is_hash_at(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x] == b'#'
    }

    #[expect(clippy::similar_names)]
    fn count_squares_at(&self, x: usize, y: usize, rotation: Rotation) -> usize {
        if x >= self.width || y >= self.height || !self.is_hash_at(x, y) {
            return 0;
        }

        // `(x, y)` is the topmost (or top-left when `dy == 0`) vertex of the square;
        // for `dx >= 1, dy >= 0`, the remaining vertices are `(x + dx, y + dy)`,
        // `(x - dy, y + dx)`, and `(x + dx - dy, y + dx + dy)`.
        let dx_max = (self.width - x).min(self.height - y) - 1;
        let mut count = 0;
        for dx in 1..=dx_max {
            let dy_max = match rotation {
                Rotation::Aligned => 0,
                Rotation::Any => x.min(self.height - 1 - y - dx),
            };
            for dy in 0..=dy_max {
                if self.is_hash_at(x + dx, y + dy)
                    && self.is_hash_at(x - dy, y + dx)
                    && self.is_hash_at(x + dx - dy, y + dx + dy)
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
        assert_eq!(expected, part1(input.as_bytes())?);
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
        assert_eq!(expected, part2(input.as_bytes())?);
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
