use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Coord = (isize, isize);

const SYMMETRIES: [fn(isize, isize) -> Coord; 8] = [
    |r, c| (r, c),
    |r, c| (-c, r),
    |r, c| (-r, -c),
    |r, c| (c, -r),
    |r, c| (-r, c),
    |r, c| (c, r),
    |r, c| (r, -c),
    |r, c| (-c, -r),
];

/// Undirected adjacency graph mapping each node ID to its connected neighbor IDs.
struct Adjacency {
    edges: HashMap<usize, HashSet<usize>>,
}

impl Adjacency {
    fn from_reader<R: BufRead>(reader: R) -> Result<Self> {
        let mut edges: HashMap<usize, HashSet<usize>> = HashMap::new();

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
                edges.entry(id).or_default().insert(neighbor);
                edges.entry(neighbor).or_default().insert(id);
            }
        }

        Ok(Self { edges })
    }

    fn len(&self) -> usize {
        self.edges.len()
    }

    fn neighbors(&self, id: usize) -> Result<&HashSet<usize>> {
        self.edges
            .get(&id)
            .with_context(|| format!("missing node {id}"))
    }

    fn find_corner_with_neighbors(&self) -> Result<(usize, usize, usize)> {
        let (&corner, corner_neighbors) = self
            .edges
            .iter()
            .find(|(_, neighbors)| neighbors.len() == 2)
            .context("no corner node (degree 2) found")?;

        let mut iter = corner_neighbors.iter().copied();
        let first = iter.next().context("missing first corner neighbor")?;
        let second = iter.next().context("missing second corner neighbor")?;
        Ok((corner, first, second))
    }

    fn unplaced_neighbors(&self, id: usize, placed: &HashMap<usize, Coord>) -> Vec<usize> {
        self.edges
            .get(&id)
            .into_iter()
            .flatten()
            .copied()
            .filter(|n| !placed.contains_key(n))
            .collect()
    }

    fn next_edge_node(&self, id: usize, placed: &HashMap<usize, Coord>) -> Result<Option<usize>> {
        let unplaced = self.unplaced_neighbors(id, placed);
        ensure!(
            unplaced.len() <= 1,
            "expected at most 1 unplaced neighbor for edge node {id}"
        );
        Ok(unplaced.first().copied())
    }

    fn common_unplaced_neighbors(
        &self,
        a: usize,
        b: usize,
        placed: &HashMap<usize, Coord>,
    ) -> Result<usize> {
        let neighbors_b = self.neighbors(b)?;
        self.neighbors(a)?
            .iter()
            .copied()
            .find(|n| !placed.contains_key(n) && neighbors_b.contains(n))
            .with_context(|| format!("no common unplaced neighbor for {a} and {b}"))
    }
}

/// Reconstructed 2D grid in local `(row, col)` coordinates anchored at an arbitrary
/// corner `(0, 0)`, i.e. before rotating, flipping, or translating to world coordinates.
struct LocalGrid {
    rows: Vec<Vec<usize>>,
    coords: HashMap<usize, Coord>,
}

impl LocalGrid {
    fn from_adjacency(adj: &Adjacency) -> Result<Self> {
        let mut coords = HashMap::with_capacity(adj.len());
        let mut rows = place_first_square(adj, &mut coords)?;
        extend_first_two_rows(adj, &mut rows, &mut coords)?;
        fill_remaining_rows(adj, &mut rows, &mut coords)?;

        ensure!(
            coords.len() == adj.len(),
            "placed {} of {} nodes",
            coords.len(),
            adj.len()
        );

        Ok(Self { rows, coords })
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
        self.coords
            .get(&id)
            .copied()
            .with_context(|| format!("missing node {id}"))
    }
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let adj = Adjacency::from_reader(reader)?;
    LocalGrid::from_adjacency(&adj)?.center()
}

fn part2<R: BufRead>(reader: R) -> Result<String> {
    solve_part2(reader, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

// Parameterized helper shared by `part2` and unit tests (which use smaller reference coordinates).
fn solve_part2<R: BufRead>(
    reader: R,
    refs: [(usize, Coord); 3],
    target_id: usize,
) -> Result<String> {
    let adj = Adjacency::from_reader(reader)?;
    let grid = LocalGrid::from_adjacency(&adj)?;

    let [(id1, target1), (id2, target2), (id3, target3)] = refs;
    let pos1 = grid.coord(id1)?;
    let pos2 = grid.coord(id2)?;
    let pos3 = grid.coord(id3)?;
    let target_pos = grid.coord(target_id)?;

    for transform in SYMMETRIES {
        let p1 = transform(pos1.0, pos1.1);
        let dx = target1.0 - p1.0;
        let dy = target1.1 - p1.1;

        let p2 = transform(pos2.0, pos2.1);
        let p3 = transform(pos3.0, pos3.1);

        if (p2.0 + dx, p2.1 + dy) == target2 && (p3.0 + dx, p3.1 + dy) == target3 {
            let pt = transform(target_pos.0, target_pos.1);
            return Ok(format!("{},{}", pt.0 + dx, pt.1 + dy));
        }
    }

    bail!("no matching grid orientation found")
}

fn place_first_square(
    adj: &Adjacency,
    placed: &mut HashMap<usize, Coord>,
) -> Result<Vec<Vec<usize>>> {
    let (corner, n_down, n_right) = adj.find_corner_with_neighbors()?;
    placed.insert(corner, (0, 0));
    placed.insert(n_down, (1, 0));
    placed.insert(n_right, (0, 1));

    let n11 = adj.common_unplaced_neighbors(n_down, n_right, placed)?;
    placed.insert(n11, (1, 1));

    Ok(vec![vec![corner, n_right], vec![n_down, n11]])
}

fn extend_first_two_rows(
    adj: &Adjacency,
    rows: &mut [Vec<usize>],
    placed: &mut HashMap<usize, Coord>,
) -> Result<()> {
    loop {
        let top_right = *rows[0].last().context("empty row 0")?;
        let bot_right = *rows[1].last().context("empty row 1")?;
        let Some(new_top) = adj.next_edge_node(top_right, placed)? else {
            break;
        };

        let c = isize::try_from(rows[0].len())?;
        placed.insert(new_top, (0, c));

        let new_bot = adj.common_unplaced_neighbors(new_top, bot_right, placed)?;
        placed.insert(new_bot, (1, c));

        rows[0].push(new_top);
        rows[1].push(new_bot);
    }
    Ok(())
}

fn fill_remaining_rows(
    adj: &Adjacency,
    rows: &mut Vec<Vec<usize>>,
    placed: &mut HashMap<usize, Coord>,
) -> Result<()> {
    let width = rows[0].len();

    loop {
        let r = isize::try_from(rows.len())?;
        let above_left = rows.last().context("missing previous row")?[0];
        let Some(row_start) = adj.next_edge_node(above_left, placed)? else {
            break;
        };

        placed.insert(row_start, (r, 0));
        let mut row = Vec::with_capacity(width);
        row.push(row_start);

        let prev_row = rows.last().context("missing previous row")?;
        for c in 1..width {
            let cell = adj.common_unplaced_neighbors(prev_row[c], row[c - 1], placed)?;
            placed.insert(cell, (r, isize::try_from(c)?));
            row.push(cell);
        }

        rows.push(row);
    }

    Ok(())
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

    #[test]
    fn test_part2_three_by_three() -> Result<()> {
        let result = solve_part2(
            BufReader::new(TEST_THREE_BY_THREE.as_bytes()),
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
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
