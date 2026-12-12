use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::rc::Rc;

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

        let Some(width) = width else {
            bail!("empty region");
        };
        Ok(Self {
            cells,
            width,
            height,
            robots,
        })
    }

    const fn index(&self, (r, c): Pos) -> usize {
        r * self.width + c
    }

    // Returns the 4-way neighbor cell indices in fixed `[Up, Down, Left, Right]`
    // order, with `None` for out-of-bounds directions. `broadcast_transitions`
    // relies on this ordering so transition slots match the 4 broadcast directions.
    const fn adjacent(&self, idx: usize) -> [Option<usize>; 4] {
        let r = idx / self.width;
        let c = idx % self.width;
        [
            if r > 0 { Some(idx - self.width) } else { None },
            if r + 1 < self.height {
                Some(idx + self.width)
            } else {
                None
            },
            if c > 0 { Some(idx - 1) } else { None },
            if c + 1 < self.width {
                Some(idx + 1)
            } else {
                None
            },
        ]
    }

    fn neighbors(&self, idx: usize) -> impl Iterator<Item = usize> {
        self.adjacent(idx).into_iter().flatten()
    }

    // Uses a multi-source reverse BFS starting from all shelters ('S') to compute
    // the shortest single-robot distance from every reachable cell to a shelter.
    fn distances_from_shelters(&self) -> Vec<Option<u32>> {
        let mut dist = vec![None; self.cells.len()];
        let mut queue = VecDeque::new();

        for (idx, &cell) in self.cells.iter().enumerate() {
            if cell == b'S' {
                dist[idx] = Some(0);
                queue.push_back((idx, 0u32));
            }
        }

        while let Some((idx, d)) = queue.pop_front() {
            for nidx in self.neighbors(idx) {
                if self.cells[nidx] != b'#' && dist[nidx].is_none() {
                    dist[nidx] = Some(d + 1);
                    queue.push_back((nidx, d + 1));
                }
            }
        }

        dist
    }

    // Precomputes, for every cell and each of the 4 broadcast directions (U, D, L, R),
    // the resulting cell index (moving if passable, otherwise staying in place).
    fn broadcast_transitions(&self) -> Result<Vec<[u32; 4]>> {
        let n = self.cells.len();
        let mut transitions = Vec::with_capacity(n);
        for idx in 0..n {
            let mut row = [0u32; 4];
            for (slot, target) in row.iter_mut().zip(self.adjacent(idx)) {
                let dest = match target {
                    Some(nidx) if self.cells[nidx] != b'#' => nidx,
                    _ => idx,
                };
                *slot = u32::try_from(dest).context("cell index overflowed u32")?;
            }
            transitions.push(row);
        }
        Ok(transitions)
    }
}

fn parse_regions<R: BufRead>(reader: R) -> Result<Vec<Region>> {
    let input = std::io::read_to_string(reader)?;
    let mut regions = Vec::new();
    let mut current = Vec::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                regions.push(Region::from_lines(&current)?);
                current.clear();
            }
        } else {
            current.push(trimmed);
        }
    }

    if !current.is_empty() {
        regions.push(Region::from_lines(&current)?);
    }

    ensure!(!regions.is_empty(), "no regions found in input");
    Ok(regions)
}

// Assumes each robot in a region is separated into its own walled-off component
// with its own shelter, so independent single-robot distances from shelters
// cannot cause collisions or shelter conflicts.
fn min_independent_steps_to_shelter(region: &Region) -> Result<usize> {
    let dist = region.distances_from_shelters();
    let mut total = 0usize;
    for &start in &region.robots {
        let steps = dist[region.index(start)]
            .with_context(|| format!("no shelter reachable from {start:?}"))?;
        total += steps as usize;
    }
    Ok(total)
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let regions = parse_regions(reader)?;
    let mut product = 1u64;

    for region in &regions {
        let region_steps = u64::try_from(min_independent_steps_to_shelter(region)?)?;
        product = product
            .checked_mul(region_steps)
            .context("instruction product overflowed u64")?;
    }

    Ok(product)
}

// Guided joint A* for broadcast mode: all robots move simultaneously on each
// instruction, scored by f = g + h, where:
// - g is the number of instructions taken so far,
// - h is the max single-robot shelter distance across all robots (lower bound remaining),
// - f is the estimated total instruction count through the current state.
fn min_broadcast_steps_to_shelter(region: &Region) -> Result<usize> {
    if region.robots.is_empty() {
        return Ok(0);
    }

    let dist = region.distances_from_shelters();
    let start_vec: Vec<u32> = region
        .robots
        .iter()
        .map(|&pos| u32::try_from(region.index(pos)).context("cell index overflowed u32"))
        .collect::<Result<_>>()?;

    let mut h0 = 0u32;
    for &pos in &start_vec {
        let d = dist[pos as usize].context("robot cannot reach any shelter")?;
        h0 = h0.max(d);
    }

    let transitions = region.broadcast_transitions()?;
    let start: Rc<[u32]> = Rc::from(start_vec);
    let mut states: Vec<Rc<[u32]>> = vec![Rc::clone(&start)];
    let mut state_ids: HashMap<Rc<[u32]>, u32> = HashMap::new();
    state_ids.insert(start, 0);
    let mut best_g: Vec<u32> = vec![0];

    // Min-heap ordered by (f, h, g, state_id).
    let mut heap: BinaryHeap<Reverse<(u32, u32, u32, u32)>> = BinaryHeap::new();
    heap.push(Reverse((h0, h0, 0, 0)));

    let mut next_state = Vec::with_capacity(region.robots.len());

    while let Some(Reverse((_f, h, g, id))) = heap.pop() {
        if g != best_g[id as usize] {
            continue;
        }
        if h == 0 {
            return Ok(g as usize);
        }

        let cur_state = Rc::clone(&states[id as usize]);
        'dirs: for dir in [0, 1, 2, 3] {
            next_state.clear();
            let mut nh = 0u32;
            let mut moved = false;
            for &pos in cur_state.iter() {
                let npos = transitions[pos as usize][dir];
                let Some(d) = dist[npos as usize] else {
                    continue 'dirs;
                };
                moved |= npos != pos;
                next_state.push(npos);
                nh = nh.max(d);
            }
            if !moved {
                continue;
            }

            let ng = g + 1;
            if let Some(&nid) = state_ids.get(next_state.as_slice()) {
                if ng < best_g[nid as usize] {
                    best_g[nid as usize] = ng;
                    heap.push(Reverse((ng + nh, nh, ng, nid)));
                }
            } else {
                let nid = u32::try_from(states.len()).context("state count overflowed u32")?;
                let owned: Rc<[u32]> = Rc::from(next_state.as_slice());
                state_ids.insert(Rc::clone(&owned), nid);
                states.push(owned);
                best_g.push(ng);
                heap.push(Reverse((ng + nh, nh, ng, nid)));
            }
        }
    }

    bail!("no broadcast sequence places all robots in shelters")
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let regions = parse_regions(reader)?;
    let mut product = 1u64;

    for region in &regions {
        let region_steps = u64::try_from(min_broadcast_steps_to_shelter(region)?)?;
        product = product
            .checked_mul(region_steps)
            .context("instruction product overflowed u64")?;
    }

    Ok(product)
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
    #[case(EXAMPLE_REGION_1, 28)]
    #[case(EXAMPLE_REGION_2, 36)]
    #[case(EXAMPLE_REGION_3, 48)]
    fn test_example_region_total_steps(
        #[case] region_str: &str,
        #[case] expected: usize,
    ) -> Result<()> {
        let region = Region::from_lines(region_str.lines())?;
        assert_eq!(expected, min_independent_steps_to_shelter(&region)?);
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

    #[rstest]
    #[case((0, 0), None)]
    #[case((2, 2), None)]
    #[case((5, 5), Some(0))]
    #[case((5, 11), Some(0))]
    #[case((5, 17), Some(0))]
    #[case((1, 1), Some(8))]
    #[case((1, 7), Some(8))]
    #[case((1, 13), Some(12))]
    #[case((1, 5), Some(12))]
    #[case((3, 9), Some(16))]
    #[case((1, 17), Some(16))]
    fn test_distances_from_shelters_cells(
        #[case] pos: Pos,
        #[case] expected: Option<u32>,
    ) -> Result<()> {
        let region = Region::from_lines(EXAMPLE_REGION_1.lines())?;
        let dist = region.distances_from_shelters();
        assert_eq!(expected, dist[region.index(pos)]);
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE_REGION_1, vec![Some(8), Some(8), Some(12)])]
    #[case(EXAMPLE_REGION_2, vec![Some(8), Some(8), Some(8), Some(12)])]
    #[case(EXAMPLE_REGION_3, vec![Some(12), Some(24), Some(12)])]
    fn test_distances_from_shelters_robots(
        #[case] region_str: &str,
        #[case] expected: Vec<Option<u32>>,
    ) -> Result<()> {
        let region = Region::from_lines(region_str.lines())?;
        let dist = region.distances_from_shelters();
        let actual: Vec<Option<u32>> = region
            .robots
            .iter()
            .map(|&pos| dist[region.index(pos)])
            .collect();
        assert_eq!(expected, actual);
        Ok(())
    }

    #[rstest]
    #[case(EXAMPLE_REGION_1, 21)]
    #[case(EXAMPLE_REGION_2, 16)]
    #[case(EXAMPLE_REGION_3, 34)]
    fn test_min_broadcast_steps_to_shelter(
        #[case] region_str: &str,
        #[case] expected: usize,
    ) -> Result<()> {
        let region = Region::from_lines(region_str.lines())?;
        assert_eq!(expected, min_broadcast_steps_to_shelter(&region)?);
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

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(11_424, part2(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(1_118_870_972, part2(reader)?);
            Ok(())
        })
    }
}
