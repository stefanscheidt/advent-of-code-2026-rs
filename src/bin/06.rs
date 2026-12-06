use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Adjacency = HashMap<usize, HashSet<usize>>;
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

fn parse_adjacency<R: BufRead>(reader: R) -> Result<Adjacency> {
    let mut adj: Adjacency = HashMap::new();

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

    Ok(adj)
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let mut adj = parse_adjacency(reader)?;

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

fn unplaced_neighbors(adj: &Adjacency, id: usize, placed: &HashMap<usize, Coord>) -> Vec<usize> {
    adj.get(&id)
        .into_iter()
        .flatten()
        .copied()
        .filter(|n| !placed.contains_key(n))
        .collect()
}

fn common_unplaced(
    adj: &Adjacency,
    a: usize,
    b: usize,
    placed: &HashMap<usize, Coord>,
) -> Result<usize> {
    let neighbors_b = adj.get(&b).with_context(|| format!("missing node {b}"))?;
    adj.get(&a)
        .with_context(|| format!("missing node {a}"))?
        .iter()
        .copied()
        .find(|n| !placed.contains_key(n) && neighbors_b.contains(n))
        .with_context(|| format!("no common unplaced neighbor for {a} and {b}"))
}

fn build_local_grid(adj: &Adjacency) -> Result<HashMap<usize, Coord>> {
    let (&corner, corner_neighbors) = adj
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .context("no corner node (degree 2) found")?;

    let mut iter = corner_neighbors.iter().copied();
    let n_down = iter.next().context("missing first corner neighbor")?;
    let n_right = iter.next().context("missing second corner neighbor")?;

    let mut placed = HashMap::with_capacity(adj.len());
    placed.insert(corner, (0, 0));
    placed.insert(n_down, (1, 0));
    placed.insert(n_right, (0, 1));

    let n11 = common_unplaced(adj, n_down, n_right, &placed)?;
    placed.insert(n11, (1, 1));

    let mut rows = vec![vec![corner, n_right], vec![n_down, n11]];

    loop {
        let top_right = *rows[0].last().context("empty row 0")?;
        let bot_right = *rows[1].last().context("empty row 1")?;
        let next_top = unplaced_neighbors(adj, top_right, &placed);
        if next_top.is_empty() {
            break;
        }
        ensure!(
            next_top.len() == 1,
            "expected at most 1 unplaced neighbor for top-edge node {top_right}"
        );

        let new_top = next_top[0];
        let c = isize::try_from(rows[0].len())?;
        placed.insert(new_top, (0, c));

        let new_bot = common_unplaced(adj, new_top, bot_right, &placed)?;
        placed.insert(new_bot, (1, c));

        rows[0].push(new_top);
        rows[1].push(new_bot);
    }

    let width = rows[0].len();

    loop {
        let r = isize::try_from(rows.len())?;
        let above_left = rows.last().context("missing previous row")?[0];
        let next_left = unplaced_neighbors(adj, above_left, &placed);
        if next_left.is_empty() {
            break;
        }
        ensure!(
            next_left.len() == 1,
            "expected at most 1 unplaced neighbor for left-edge node {above_left}"
        );

        let row_start = next_left[0];
        placed.insert(row_start, (r, 0));
        let mut row = Vec::with_capacity(width);
        row.push(row_start);

        let prev_row = rows.last().context("missing previous row")?;
        for c in 1..width {
            let up = prev_row[c];
            let left = row[c - 1];
            let cell = common_unplaced(adj, up, left, &placed)?;
            placed.insert(cell, (r, isize::try_from(c)?));
            row.push(cell);
        }

        rows.push(row);
    }

    ensure!(
        placed.len() == adj.len(),
        "placed {} of {} nodes",
        placed.len(),
        adj.len()
    );

    Ok(placed)
}

fn solve_part2<R: BufRead>(
    reader: R,
    refs: [(usize, Coord); 3],
    target_id: usize,
) -> Result<String> {
    let adj = parse_adjacency(reader)?;
    let placed = build_local_grid(&adj)?;

    let [(id1, target1), (id2, target2), (id3, target3)] = refs;
    let pos1 = *placed
        .get(&id1)
        .with_context(|| format!("missing node {id1}"))?;
    let pos2 = *placed
        .get(&id2)
        .with_context(|| format!("missing node {id2}"))?;
    let pos3 = *placed
        .get(&id3)
        .with_context(|| format!("missing node {id3}"))?;
    let target_pos = *placed
        .get(&target_id)
        .with_context(|| format!("missing node {target_id}"))?;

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

fn part2<R: BufRead>(reader: R) -> Result<String> {
    solve_part2(reader, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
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
