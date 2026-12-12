use adv_code_2026::start_day;
use anyhow::{Context, Result, anyhow, bail, ensure};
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

    const fn print_time(self) -> u64 {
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

/// Stack-allocated candidate set (at most 6 `Trace` variants) to avoid per-cell
/// `Vec` heap allocations in the `deduce` and `most_constrained_unknown` hot loops.
#[derive(Clone, Copy)]
struct Candidates {
    buf: [Trace; 6],
    len: u8,
}

impl Default for Candidates {
    fn default() -> Self {
        Self {
            buf: [Trace::AboveBelow; 6],
            len: 0,
        }
    }
}

impl Candidates {
    fn push(&mut self, trace: Trace) {
        self.buf[usize::from(self.len)] = trace;
        self.len += 1;
    }

    fn len(self) -> usize {
        usize::from(self.len)
    }

    const fn is_empty(self) -> bool {
        self.len == 0
    }

    const fn single(self) -> Option<Trace> {
        if self.len == 1 {
            Some(self.buf[0])
        } else {
            None
        }
    }

    fn as_slice(&self) -> &[Trace] {
        &self.buf[..self.len()]
    }
}

#[derive(Clone)]
struct Grid {
    cells: Vec<Tile>,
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
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let start = cells.len();
            for ch in trimmed.chars() {
                cells.push(Tile::from_char(ch)?);
            }
            let row_len = cells.len() - start;
            match width {
                Some(w) => ensure!(row_len == w, "grid rows must have equal width"),
                None => width = Some(row_len),
            }
            height += 1;
        }

        Ok(Self {
            cells,
            width: width.unwrap_or(0),
            height,
        })
    }

    const fn neighbor_index(&self, idx: usize, dir: Direction) -> Option<usize> {
        let r = idx / self.width;
        let c = idx % self.width;
        match dir {
            Direction::North if r > 0 => Some(idx - self.width),
            Direction::East if c + 1 < self.width => Some(idx + 1),
            Direction::South if r + 1 < self.height => Some(idx + self.width),
            Direction::West if c > 0 => Some(idx - 1),
            _ => None,
        }
    }

    fn neighbor(&self, idx: usize, dir: Direction) -> Tile {
        self.neighbor_index(idx, dir)
            .map_or(Tile::Obstruction, |nidx| self.cells[nidx])
    }

    fn is_compatible(&self, idx: usize, trace: Trace, dir: Direction) -> bool {
        match self.neighbor(idx, dir) {
            Tile::Obstruction => !trace.connects(dir),
            Tile::Trace(other) => trace.connects(dir) == other.connects(dir.opposite()),
            Tile::Unknown => true,
        }
    }

    fn candidates(&self, idx: usize) -> Candidates {
        let mut cands = Candidates::default();
        for trace in Trace::ALL {
            if Direction::ALL
                .into_iter()
                .all(|dir| self.is_compatible(idx, trace, dir))
            {
                cands.push(trace);
            }
        }
        cands
    }

    fn enqueue_unknown_neighbors(&self, idx: usize, worklist: &mut Vec<usize>) {
        for dir in Direction::ALL {
            if let Some(nidx) = self.neighbor_index(idx, dir)
                && self.cells[nidx] == Tile::Unknown
            {
                worklist.push(nidx);
            }
        }
    }

    /// Resolves forced `Unknown` cells reachable from `worklist` until no more
    /// single-candidate cells remain or a contradiction (0 candidates) is found.
    fn propagate(&mut self, worklist: &mut Vec<usize>) -> std::result::Result<(), (usize, usize)> {
        while let Some(idx) = worklist.pop() {
            if self.cells[idx] != Tile::Unknown {
                continue;
            }

            let cands = self.candidates(idx);
            if cands.is_empty() {
                return Err((idx / self.width, idx % self.width));
            }
            if let Some(trace) = cands.single() {
                self.cells[idx] = Tile::Trace(trace);
                // Resolving `idx` can constrain its remaining unknown neighbors.
                self.enqueue_unknown_neighbors(idx, worklist);
            }
        }

        Ok(())
    }

    fn deduce(&mut self) -> std::result::Result<(), (usize, usize)> {
        let mut worklist: Vec<usize> = (0..self.cells.len())
            .filter(|&idx| self.cells[idx] == Tile::Unknown)
            .collect();
        self.propagate(&mut worklist)
    }

    fn total_traces(&self) -> usize {
        self.cells
            .iter()
            .filter(|&&tile| tile != Tile::Obstruction)
            .count()
    }

    fn has_closed_subloop(&self, total_traces: usize) -> bool {
        let mut visited = vec![false; self.cells.len()];
        let mut stack = Vec::new();

        for idx in 0..self.cells.len() {
            if visited[idx] || !matches!(self.cells[idx], Tile::Trace(_)) {
                continue;
            }

            visited[idx] = true;
            stack.push(idx);
            let mut comp_len = 0_usize;
            let mut closed = true;

            while let Some(cur) = stack.pop() {
                comp_len += 1;
                if let Tile::Trace(trace) = self.cells[cur] {
                    for dir in Direction::ALL {
                        if !trace.connects(dir) {
                            continue;
                        }
                        let Some(nidx) = self.neighbor_index(cur, dir) else {
                            closed = false;
                            continue;
                        };
                        match self.cells[nidx] {
                            Tile::Trace(_) => {
                                if !visited[nidx] {
                                    visited[nidx] = true;
                                    stack.push(nidx);
                                }
                            }
                            Tile::Unknown | Tile::Obstruction => closed = false,
                        }
                    }
                }
            }

            if closed && comp_len < total_traces {
                return true;
            }
        }

        false
    }

    fn most_constrained_unknown(&self) -> Option<(usize, Candidates)> {
        let mut best: Option<(usize, Candidates)> = None;

        for idx in 0..self.cells.len() {
            if self.cells[idx] != Tile::Unknown {
                continue;
            }
            let cands = self.candidates(idx);
            if best.is_none_or(|(_, b)| cands.len() < b.len()) {
                best = Some((idx, cands));
                if cands.len() <= 2 {
                    return best;
                }
            }
        }

        best
    }

    fn solve_single_loop(mut self) -> Option<Self> {
        // Run full-board propagation once so every remaining Unknown has >= 2 candidates.
        if self.deduce().is_err() {
            return None;
        }
        let total_traces = self.total_traces();
        self.solve_single_loop_rec(total_traces)
    }

    fn solve_single_loop_rec(self, total_traces: usize) -> Option<Self> {
        if self.has_closed_subloop(total_traces) {
            return None;
        }
        let Some((idx, cands)) = self.most_constrained_unknown() else {
            return Some(self);
        };

        let mut worklist = Vec::new();
        for &trace in cands.as_slice() {
            let mut next = self.clone();
            next.cells[idx] = Tile::Trace(trace);
            // Only neighbors of the guessed cell (and cascading deductions) can lose candidates.
            worklist.clear();
            next.enqueue_unknown_neighbors(idx, &mut worklist);
            if next.propagate(&mut worklist).is_ok()
                && let Some(solved) = next.solve_single_loop_rec(total_traces)
            {
                return Some(solved);
            }
        }
        None
    }

    fn score(&self) -> Result<u64> {
        let mut total = 0u64;
        for (idx, &tile) in self.cells.iter().enumerate() {
            if let Tile::Trace(trace) = tile {
                let r = u64::try_from(idx / self.width)?;
                let c = u64::try_from(idx % self.width)?;
                total += trace.print_time() * (1 + r + 1000 * c);
            }
        }
        Ok(total)
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.width == 0 {
            return Ok(());
        }
        for (i, row) in self.cells.chunks(self.width).enumerate() {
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

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let mut grid = Grid::from_reader(reader)?;
    grid.deduce()
        .map_err(|(r, c)| anyhow!("no valid trace at ({r}, {c})"))?;
    grid.score()
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let solved = Grid::from_reader(reader)?
        .solve_single_loop()
        .context("no single-loop solution found")?;
    solved.score()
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
        grid.deduce()
            .map_err(|(r, c)| anyhow!("no valid trace at ({r}, {c})"))?;
        assert_eq!(expected, grid.to_string());
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE1_INPUT, 290_521)]
    #[case(EXAMPLE2_INPUT, 50_104)]
    #[case(EXAMPLE3_INPUT, 1_853_455)]
    fn test_part1_examples(#[case] input: &str, #[case] expected: u64) -> Result<()> {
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

    const EXAMPLE1_PART2_EXPECTED: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const EXAMPLE3_PART2_EXPECTED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    #[rstest]
    #[case(EXAMPLE1_INPUT, EXAMPLE1_PART2_EXPECTED)]
    #[case(EXAMPLE2_INPUT, EXAMPLE2_EXPECTED)]
    #[case(EXAMPLE3_INPUT, EXAMPLE3_PART2_EXPECTED)]
    fn test_solve_single_loop_examples(#[case] input: &str, #[case] expected: &str) -> Result<()> {
        let solved = Grid::from_reader(input.as_bytes())?
            .solve_single_loop()
            .context("expected solution")?;
        assert_eq!(expected, solved.to_string());
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE1_INPUT, 662_985)]
    #[case(EXAMPLE2_INPUT, 50_104)]
    #[case(EXAMPLE3_INPUT, 2_663_193)]
    fn test_part2_examples(#[case] input: &str, #[case] expected: u64) -> Result<()> {
        assert_eq!(expected, part2(input.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(8_736_912_679, part2(reader)?);
            Ok(())
        })
    }
}
