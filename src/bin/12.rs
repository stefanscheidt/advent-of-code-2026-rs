use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "12";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");
const EXPANSIONS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Top = 0,
    Bottom = 1,
    Left = 2,
    Right = 3,
}

impl Side {
    const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    const fn index(self) -> usize {
        self as usize
    }

    const fn midpoint_coord(self, size: usize) -> (usize, usize) {
        let mid = size / 2;
        match self {
            Self::Top => (0, mid),
            Self::Bottom => (size - 1, mid),
            Self::Left => (mid, 0),
            Self::Right => (mid, size - 1),
        }
    }
}

type DistMatrix = [[Option<u64>; 4]; 4];

struct RoomSpec {
    recursive: Vec<usize>,
    mundane: Vec<u8>,
}

struct Schematic {
    size: usize,
    root: usize,
    rooms: Vec<RoomSpec>,
}

impl Schematic {
    fn parse<R: BufRead>(reader: R) -> Result<Self> {
        let mut raw_rooms: Vec<(u8, Vec<String>, Vec<String>)> = Vec::new();
        let mut name_to_idx: HashMap<u8, usize> = HashMap::new();
        let mut size: Option<usize> = None;

        let mut lines = Vec::new();
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                lines.push(trimmed.to_string());
            }
        }

        let mut i = 0;
        while i < lines.len() {
            let header = &lines[i];
            let name_str = header
                .strip_prefix("Room \"")
                .and_then(|rest| rest.strip_suffix("\":"))
                .with_context(|| format!("expected room header, got {header:?}"))?;
            ensure!(
                name_str.len() == 1,
                "room name must be a single ASCII character, got {name_str:?}"
            );
            let name = name_str.as_bytes()[0];
            i += 1;

            ensure!(
                i < lines.len(),
                "missing recursive grid for room {name_str}"
            );
            let room_size = lines[i].len();
            ensure!(
                room_size >= 3 && room_size % 2 == 1,
                "room grid size must be odd >= 3, got {room_size}"
            );
            if let Some(expected) = size {
                ensure!(
                    room_size == expected,
                    "inconsistent room size: expected {expected}, got {room_size}"
                );
            } else {
                size = Some(room_size);
            }

            ensure!(
                i + 2 * room_size <= lines.len(),
                "incomplete grids for room {name_str}"
            );
            let rec_rows = lines[i..i + room_size].to_vec();
            let mun_rows = lines[i + room_size..i + 2 * room_size].to_vec();
            i += 2 * room_size;

            for (r, row) in rec_rows.iter().chain(mun_rows.iter()).enumerate() {
                ensure!(
                    row.len() == room_size,
                    "inconsistent row width in room {name_str} at row {r}: expected {room_size}, got {}",
                    row.len()
                );
            }

            let idx = raw_rooms.len();
            ensure!(
                name_to_idx.insert(name, idx).is_none(),
                "duplicate room {name_str}"
            );
            raw_rooms.push((name, rec_rows, mun_rows));
        }

        let Some(size) = size else {
            bail!("no rooms found in input");
        };
        let root = *name_to_idx
            .get(&b'T')
            .context("missing starting room \"T\"")?;

        let mut rooms = Vec::with_capacity(raw_rooms.len());
        for (_, rec_rows, mun_rows) in raw_rooms {
            let mut recursive = Vec::with_capacity(size * size);
            for row in &rec_rows {
                for &b in row.as_bytes() {
                    let sub_idx = *name_to_idx
                        .get(&b)
                        .with_context(|| format!("unknown room reference '{}'", b as char))?;
                    recursive.push(sub_idx);
                }
            }

            let mut mundane = Vec::with_capacity(size * size);
            for row in &mun_rows {
                for &b in row.as_bytes() {
                    ensure!(
                        b == b'#' || b == b'.',
                        "invalid mundane cell '{}'",
                        b as char
                    );
                    mundane.push(b);
                }
            }

            rooms.push(RoomSpec { recursive, mundane });
        }

        Ok(Self { size, root, rooms })
    }
}

/// Computes pairwise doorway distances (`T, B, L, R`) for a mundane grid via BFS.
fn compute_mundane_matrix(mundane: &[u8], size: usize) -> Result<DistMatrix> {
    let mid = size / 2;

    // Verify each outer wall has a single opening at its midpoint.
    for idx in 0..size {
        let is_mid = idx == mid;
        ensure!(
            (mundane[idx] == b'.') == is_mid,
            "unexpected top-wall opening configuration at col {idx}"
        );
        ensure!(
            (mundane[(size - 1) * size + idx] == b'.') == is_mid,
            "unexpected bottom-wall opening configuration at col {idx}"
        );
        ensure!(
            (mundane[idx * size] == b'.') == is_mid,
            "unexpected left-wall opening configuration at row {idx}"
        );
        ensure!(
            (mundane[idx * size + (size - 1)] == b'.') == is_mid,
            "unexpected right-wall opening configuration at row {idx}"
        );
    }

    let mut matrix: DistMatrix = [[None; 4]; 4];
    let mut dist = vec![None; size * size];
    let mut queue = VecDeque::new();

    for from_side in Side::ALL {
        dist.fill(None);
        queue.clear();

        let (sr, sc) = from_side.midpoint_coord(size);
        let start = sr * size + sc;
        dist[start] = Some(0_u64);
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            let d = dist[pos].expect("queued node has distance");
            let r = pos / size;
            let c = pos % size;

            let neighbors = [
                (r > 0).then(|| pos - size),
                (r + 1 < size).then(|| pos + size),
                (c > 0).then(|| pos - 1),
                (c + 1 < size).then(|| pos + 1),
            ];

            for next in neighbors.into_iter().flatten() {
                if mundane[next] == b'.' && dist[next].is_none() {
                    dist[next] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }

        for to_side in Side::ALL {
            if to_side != from_side {
                let (tr, tc) = to_side.midpoint_coord(size);
                matrix[from_side.index()][to_side.index()] = dist[tr * size + tc];
            }
        }
    }

    Ok(matrix)
}

const fn port_node(r: usize, c: usize, dim: usize, side: Side) -> usize {
    (r * dim + c) * 4 + side.index()
}

fn push_neighbors(
    u: usize,
    size: usize,
    recursive: &[usize],
    prev: &[DistMatrix],
    out: &mut Vec<(usize, u64)>,
) {
    out.clear();
    let cell = u / 4;
    let side_idx = u % 4;
    let r = cell / size;
    let c = cell % size;
    let room_idx = recursive[cell];
    let mat = &prev[room_idx];

    for to_side in Side::ALL {
        if let Some(w) = mat[side_idx][to_side.index()] {
            out.push((cell * 4 + to_side.index(), w));
        }
    }

    match Side::ALL[side_idx] {
        Side::Top if r > 0 => out.push((port_node(r - 1, c, size, Side::Bottom), 1)),
        Side::Bottom if r + 1 < size => out.push((port_node(r + 1, c, size, Side::Top), 1)),
        Side::Left if c > 0 => out.push((port_node(r, c - 1, size, Side::Right), 1)),
        Side::Right if c + 1 < size => out.push((port_node(r, c + 1, size, Side::Left), 1)),
        _ => {}
    }
}

/// Verifies that no off-center outer boundary port can reach any other outer boundary port.
fn verify_only_center_ports_active(
    size: usize,
    recursive: &[usize],
    prev: &[DistMatrix],
) -> Result<()> {
    let total_nodes = 4 * size * size;
    let mid = size / 2;

    let mut is_boundary = vec![false; total_nodes];
    let mut is_center_boundary = vec![false; total_nodes];

    for idx in 0..size {
        let is_mid = idx == mid;
        let nodes = [
            port_node(0, idx, size, Side::Top),
            port_node(size - 1, idx, size, Side::Bottom),
            port_node(idx, 0, size, Side::Left),
            port_node(idx, size - 1, size, Side::Right),
        ];
        for n in nodes {
            is_boundary[n] = true;
            if is_mid {
                is_center_boundary[n] = true;
            }
        }
    }

    let mut visited = vec![false; total_nodes];
    let mut stack = Vec::new();
    let mut neighbors = Vec::with_capacity(5);

    for start in 0..total_nodes {
        if !is_boundary[start] || is_center_boundary[start] || visited[start] {
            continue;
        }
        visited[start] = true;
        stack.push(start);
        let mut boundary_count = 0usize;

        while let Some(u) = stack.pop() {
            if is_boundary[u] {
                boundary_count += 1;
            }
            push_neighbors(u, size, recursive, prev, &mut neighbors);
            for &(v, _) in &neighbors {
                if !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }

        ensure!(
            boundary_count == 1,
            "off-center boundary port reached another boundary port"
        );
    }

    Ok(())
}

/// Lifts depth `(d - 1)` distance matrices to depth `d` via Dijkstra from the 4 center ports.
fn lift_matrix(size: usize, recursive: &[usize], prev: &[DistMatrix]) -> Result<DistMatrix> {
    verify_only_center_ports_active(size, recursive, prev)?;

    let total_nodes = 4 * size * size;
    let mut matrix: DistMatrix = [[None; 4]; 4];
    let mut dist = vec![u64::MAX; total_nodes];
    let mut heap = BinaryHeap::new();
    let mut neighbors = Vec::with_capacity(5);

    let center_ports: [usize; 4] = Side::ALL.map(|side| {
        let (r, c) = side.midpoint_coord(size);
        port_node(r, c, size, side)
    });

    for from_side in Side::ALL {
        dist.fill(u64::MAX);
        heap.clear();

        let start = center_ports[from_side.index()];
        dist[start] = 0;
        heap.push(Reverse((0_u64, start)));

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue;
            }
            push_neighbors(u, size, recursive, prev, &mut neighbors);
            for &(v, w) in &neighbors {
                let nd = d.checked_add(w).context("distance overflowed u64")?;
                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push(Reverse((nd, v)));
                }
            }
        }

        for to_side in Side::ALL {
            if to_side != from_side {
                let d = dist[center_ports[to_side.index()]];
                if d < u64::MAX {
                    matrix[from_side.index()][to_side.index()] = Some(d);
                }
            }
        }
    }

    Ok(matrix)
}

fn solve_for_expansions<R: BufRead>(reader: R, expansions: usize) -> Result<u64> {
    let schematic = Schematic::parse(reader)?;

    let mut matrices: Vec<DistMatrix> = schematic
        .rooms
        .iter()
        .map(|room| compute_mundane_matrix(&room.mundane, schematic.size))
        .collect::<Result<_>>()?;

    for _depth in 0..=expansions {
        matrices = schematic
            .rooms
            .iter()
            .map(|room| lift_matrix(schematic.size, &room.recursive, &matrices))
            .collect::<Result<_>>()?;
    }

    matrices[schematic.root][Side::Left.index()][Side::Right.index()]
        .context("no path from leftmost column to rightmost column")
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    solve_for_expansions(reader, EXPANSIONS)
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

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use adv_code_2026::with_input;

    const TEST: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn test_part1_zero_expansions() -> Result<()> {
        assert_eq!(40, solve_for_expansions(TEST.as_bytes(), 0)?);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(19_472_200, part1(TEST.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!(940_915_655_951_060, part1(reader)?);
            Ok(())
        })
    }
}
