use adv_code_2026::start_day;
use anyhow::{Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "09";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    AboveBelow,
    RightLeft,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Trace {
    const ALL: [Self; 6] = [
        Self::AboveBelow,
        Self::RightLeft,
        Self::BelowRight,
        Self::BelowLeft,
        Self::AboveRight,
        Self::AboveLeft,
    ];

    const fn connects(self, dir: Direction) -> bool {
        match self {
            Self::AboveBelow => matches!(dir, Direction::North | Direction::South),
            Self::RightLeft => matches!(dir, Direction::East | Direction::West),
            Self::BelowRight => matches!(dir, Direction::South | Direction::East),
            Self::BelowLeft => matches!(dir, Direction::South | Direction::West),
            Self::AboveRight => matches!(dir, Direction::North | Direction::East),
            Self::AboveLeft => matches!(dir, Direction::North | Direction::West),
        }
    }

    const fn as_char(self) -> char {
        match self {
            Self::AboveBelow => '|',
            Self::RightLeft => '-',
            Self::BelowRight => 'F',
            Self::BelowLeft => '7',
            Self::AboveRight => 'L',
            Self::AboveLeft => 'J',
        }
    }

    const fn print_time(self) -> usize {
        match self {
            Self::AboveBelow => 2,
            Self::RightLeft => 3,
            Self::BelowRight => 5,
            Self::BelowLeft => 7,
            Self::AboveRight => 11,
            Self::AboveLeft => 13,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Trace(Trace),
    Obstruction,
    Unknown,
}

impl Tile {
    fn from_char(c: char) -> Result<Self> {
        match c {
            '|' => Ok(Self::Trace(Trace::AboveBelow)),
            '-' => Ok(Self::Trace(Trace::RightLeft)),
            'F' => Ok(Self::Trace(Trace::BelowRight)),
            '7' => Ok(Self::Trace(Trace::BelowLeft)),
            'L' => Ok(Self::Trace(Trace::AboveRight)),
            'J' => Ok(Self::Trace(Trace::AboveLeft)),
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Unknown),
            _ => bail!("invalid tile character: {c:?}"),
        }
    }

    const fn as_char(self) -> char {
        match self {
            Self::Trace(trace) => trace.as_char(),
            Self::Obstruction => '#',
            Self::Unknown => '.',
        }
    }
}

struct Grid {
    rows: Vec<Vec<Tile>>,
}

impl Grid {
    fn from_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut rows = Vec::new();
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                rows.push(
                    trimmed
                        .chars()
                        .map(Tile::from_char)
                        .collect::<Result<_>>()?,
                );
            }
        }
        Ok(Self { rows })
    }

    fn neighbor(&self, r: usize, c: usize, dir: Direction) -> Tile {
        let (nr, nc) = match dir {
            Direction::North if r > 0 => (r - 1, c),
            Direction::East => (r, c + 1),
            Direction::South => (r + 1, c),
            Direction::West if c > 0 => (r, c - 1),
            _ => return Tile::Obstruction,
        };
        self.rows
            .get(nr)
            .and_then(|row| row.get(nc))
            .copied()
            .unwrap_or(Tile::Obstruction)
    }

    fn is_compatible(&self, r: usize, c: usize, trace: Trace, dir: Direction) -> bool {
        match self.neighbor(r, c, dir) {
            Tile::Obstruction => !trace.connects(dir),
            Tile::Trace(other) => trace.connects(dir) == other.connects(dir.opposite()),
            Tile::Unknown => true,
        }
    }

    fn deduce(&mut self) -> Result<()> {
        loop {
            let mut changed = false;

            for r in 0..self.rows.len() {
                for c in 0..self.rows[r].len() {
                    if self.rows[r][c] != Tile::Unknown {
                        continue;
                    }

                    let mut match_count = 0_usize;
                    let mut unique = None;
                    for trace in Trace::ALL {
                        if Direction::ALL
                            .into_iter()
                            .all(|dir| self.is_compatible(r, c, trace, dir))
                        {
                            match_count += 1;
                            unique = Some(trace);
                        }
                    }

                    ensure!(match_count > 0, "no valid trace at ({r}, {c})");
                    if match_count == 1
                        && let Some(trace) = unique
                    {
                        self.rows[r][c] = Tile::Trace(trace);
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }

        Ok(())
    }

    fn score(&self) -> usize {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter().enumerate().filter_map(move |(c, &tile)| {
                    if let Tile::Trace(trace) = tile {
                        Some(trace.print_time() * (1 + r + 1000 * c))
                    } else {
                        None
                    }
                })
            })
            .sum()
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for &tile in row {
                write!(f, "{}", tile.as_char())?;
            }
        }
        Ok(())
    }
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let mut grid = Grid::from_reader(reader)?;
    grid.deduce()?;
    Ok(grid.score())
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

    const EXAMPLE1_INPUT: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE1_EXPECTED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const EXAMPLE2_INPUT: &str = "\
F-7
|#|
L-J
";

    const EXAMPLE2_EXPECTED: &str = "\
F-7
|#|
L-J";

    const EXAMPLE3_INPUT: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const EXAMPLE3_EXPECTED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    #[rstest]
    #[case(EXAMPLE1_INPUT, EXAMPLE1_EXPECTED)]
    #[case(EXAMPLE2_INPUT, EXAMPLE2_EXPECTED)]
    #[case(EXAMPLE3_INPUT, EXAMPLE3_EXPECTED)]
    fn test_deduce_examples(#[case] input: &str, #[case] expected: &str) -> Result<()> {
        let mut grid = Grid::from_reader(input.as_bytes())?;
        grid.deduce()?;
        assert_eq!(expected, grid.to_string());
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE1_INPUT, 290_521)]
    #[case(EXAMPLE2_INPUT, 50_104)]
    #[case(EXAMPLE3_INPUT, 1_853_455)]
    fn test_part1_examples(#[case] input: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, part1(input.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(8_019_015_902, part1(reader)?);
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
