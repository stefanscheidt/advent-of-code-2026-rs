use adv_code_2026::start_day;
use anyhow::{Context, Result, anyhow, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::{Add, Sub};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Coord(isize, isize);

impl Add for Coord {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Coord {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

const SYMMETRIES: [fn(Coord) -> Coord; 8] = [
    |Coord(r, c)| Coord(r, c),
    |Coord(r, c)| Coord(-c, r),
    |Coord(r, c)| Coord(-r, -c),
    |Coord(r, c)| Coord(c, -r),
    |Coord(r, c)| Coord(-r, c),
    |Coord(r, c)| Coord(c, r),
    |Coord(r, c)| Coord(r, -c),
    |Coord(r, c)| Coord(-c, -r),
];

/// Undirected adjacency graph mapping each node ID to its connected neighbor IDs.
struct Adjacency {
    edges: HashMap<usize, Vec<usize>>,
}

impl Adjacency {
    fn from_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut adj = Self {
            edges: HashMap::new(),
        };

        for line in reader.lines() {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let (left, right) = line
                .split_once('-')
                .with_context(|| format!("invalid line: {line}"))?;
            let id: usize = left.trim().parse()?;

            for neighbor_str in right.split(',') {
                let neighbor: usize = neighbor_str.trim().parse()?;
                adj.add_edge(id, neighbor);
            }
        }

        Ok(adj)
    }

    fn add_edge(&mut self, a: usize, b: usize) {
        let neighbors_a = self.edges.entry(a).or_default();
        if !neighbors_a.contains(&b) {
            neighbors_a.push(b);
        }
        let neighbors_b = self.edges.entry(b).or_default();
        if !neighbors_b.contains(&a) {
            neighbors_b.push(a);
        }
    }

    fn len(&self) -> usize {
        self.edges.len()
    }

    fn neighbors(&self, id: usize) -> Result<&[usize]> {
        self.edges
            .get(&id)
            .map(Vec::as_slice)
            .with_context(|| format!("missing node {id}"))
    }

    fn degree(&self, id: usize) -> Result<usize> {
        Ok(self.neighbors(id)?.len())
    }

    fn find_corner(&self) -> Result<usize> {
        self.edges
            .iter()
            .find_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
            .context("no corner node (degree 2) found")
    }
}

/// Reconstructed 2D grid in local `(row, col)` coordinates anchored at an arbitrary
/// corner `(0, 0)`, i.e. before rotating, flipping, or translating to world coordinates.
struct LocalGrid {
    rows: Vec<Vec<usize>>,
}

impl LocalGrid {
    fn from_adjacency(adj: &Adjacency) -> Result<Self> {
        let size = adj.len().isqrt();
        ensure!(
            size >= 2 && size * size == adj.len(),
            "expected square grid of size >= 2x2, got {} nodes",
            adj.len()
        );

        let mut visited = HashSet::with_capacity(adj.len());
        let mut top_row = Vec::with_capacity(size);

        // Start at an arbitrary corner and pick one of its neighbors as the top-edge direction.
        let corner = adj.find_corner()?;
        top_row.push(corner);
        visited.insert(corner);

        let mut current = *adj
            .neighbors(corner)?
            .first()
            .context("corner has no neighbors")?;
        top_row.push(current);
        visited.insert(current);

        for _ in 2..size {
            let mut next = None;
            for &neighbor in adj.neighbors(current)? {
                if !visited.contains(&neighbor) && adj.degree(neighbor)? <= 3 {
                    ensure!(next.is_none(), "ambiguous top-edge step from {current}");
                    next = Some(neighbor);
                }
            }
            current = next.with_context(|| format!("missing top-edge neighbor from {current}"))?;
            top_row.push(current);
            visited.insert(current);
        }

        let mut rows = Vec::with_capacity(size);
        rows.push(top_row);

        for _ in 1..size {
            let prev_row = rows.last().context("missing previous row")?;
            let mut row = Vec::with_capacity(size);
            for &above in prev_row {
                let cell = adj
                    .neighbors(above)?
                    .iter()
                    .copied()
                    .filter(|n| !visited.contains(n))
                    .exactly_one()
                    .map_err(|_| anyhow!("expected 1 unvisited neighbor below {above}"))?;
                visited.insert(cell);
                row.push(cell);
            }
            rows.push(row);
        }

        Ok(Self { rows })
    }

    fn center(&self) -> Result<usize> {
        let height = self.rows.len();
        let width = self.rows.first().map_or(0, Vec::len);
        ensure!(
            height % 2 == 1 && height == width,
            "expected odd square grid, got {height}x{width}"
        );
        Ok(self.rows[height / 2][width / 2])
    }

    fn coord(&self, id: usize) -> Result<Coord> {
        for (r, row) in self.rows.iter().enumerate() {
            if let Some(c) = row.iter().position(|&cell| cell == id) {
                return Ok(Coord(isize::try_from(r)?, isize::try_from(c)?));
            }
        }
        bail!("missing node {id}")
    }
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let adj = Adjacency::from_reader(reader)?;
    LocalGrid::from_adjacency(&adj)?.center()
}

fn part2<R: BufRead>(reader: R) -> Result<String> {
    solve_part2(
        reader,
        [(1, Coord(47, 30)), (2, Coord(29, 59)), (3, Coord(56, 35))],
        2026,
    )
}

// Parameterized helper shared by `part2` and unit tests (which use smaller reference coordinates).
fn solve_part2<R: BufRead>(
    reader: R,
    refs: [(usize, Coord); 3],
    target_id: usize,
) -> Result<String> {
    let adj = Adjacency::from_reader(reader)?;
    let grid = LocalGrid::from_adjacency(&adj)?;

    let [(id0, target0), rest @ ..] = refs;
    let pos0 = grid.coord(id0)?;
    let rest: Vec<_> = rest
        .iter()
        .map(|&(id, target)| Ok((grid.coord(id)?, target)))
        .collect::<Result<_>>()?;
    let target_pos = grid.coord(target_id)?;

    for transform in SYMMETRIES {
        let offset = target0 - transform(pos0);
        if rest
            .iter()
            .all(|&(pos, target)| transform(pos) + offset == target)
        {
            return Ok((transform(target_pos) + offset).to_string());
        }
    }

    bail!("no matching grid orientation found")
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
        assert_eq!(6, part1(TEST_THREE_BY_THREE.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_five_by_five() -> Result<()> {
        assert_eq!(13, part1(TEST_FIVE_BY_FIVE.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(1282, part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2_three_by_three() -> Result<()> {
        let result = solve_part2(
            TEST_THREE_BY_THREE.as_bytes(),
            [(1, Coord(11, 20)), (2, Coord(10, 22)), (3, Coord(12, 20))],
            7,
        )?;
        assert_eq!("12,22", result);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("42,37", part2(reader)?);
            Ok(())
        })
    }
}
