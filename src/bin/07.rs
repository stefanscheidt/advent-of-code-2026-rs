//! Day 7 solver modeling coordinate instructions as a sparse linear equation system
//! solved via integer-only Gauss-Jordan elimination.
//!
//! Inspired by [maneatingape/advent-of-code-rust `year2026/day07.rs`](https://github.com/maneatingape/advent-of-code-rust/blob/main/src/year2026/day07.rs).
//!
//! # Mathematical References
//! - [System of linear equations](https://en.wikipedia.org/wiki/System_of_linear_equations)
//! - [Gaussian / Gauss-Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination)
//! - [Row echelon form (RREF)](https://en.wikipedia.org/wiki/Row_echelon_form)
//! - [Pivot element](https://en.wikipedia.org/wiki/Pivot_element)
//! - [Euclidean algorithm (GCD)](https://en.wikipedia.org/wiki/Euclidean_algorithm)

use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::mem::take;

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

// Pseudo-columns for the constant x and y coordinates (lowercase cannot collide
// with uppercase location names). Equations are stored as `sum(c_i * v_i) + x*T + y*U = 0`
// where T = -1 and U = -1, so `v = eq[T] / eq[v]`.
const T: &str = "t";
const U: &str = "u";

type Coord = (i64, i64);
type Row<'a> = HashMap<&'a str, i128>;
type Columns<'a> = HashMap<&'a str, Vec<usize>>;

const fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

fn add_term<'a>(row: &mut Row<'a>, columns: &mut Columns<'a>, var: &'a str, coeff: i128, i: usize) {
    *row.entry(var).or_insert(0) += coeff;
    columns.entry(var).or_default().push(i);
}

/// Parses coordinate instructions into sparse rows of a [system of linear
/// equations](https://en.wikipedia.org/wiki/System_of_linear_equations) and a
/// column-to-row index.
fn build_system(lines: &[String]) -> Result<(Vec<Row<'_>>, Columns<'_>)> {
    let mut tokens = Vec::new();
    let mut rows = Vec::with_capacity(lines.len());
    let mut columns: Columns<'_> = HashMap::new();

    for (i, line) in lines.iter().enumerate() {
        tokens.clear();
        tokens.extend(line.split([' ', ',']));

        let mut row = Row::new();
        match tokens.as_slice() {
            [x, "is", "at", t, u] => {
                add_term(&mut row, &mut columns, x, 1, i);
                row.insert(T, t.parse()?);
                row.insert(U, u.parse()?);
            }
            [y, "is", t, u, "from", x] => {
                add_term(&mut row, &mut columns, y, 1, i);
                add_term(&mut row, &mut columns, x, -1, i);
                row.insert(T, t.parse()?);
                row.insert(U, u.parse()?);
            }
            [z, "is", "between", x, "and", y] => {
                add_term(&mut row, &mut columns, z, 2, i);
                add_term(&mut row, &mut columns, x, -1, i);
                add_term(&mut row, &mut columns, y, -1, i);
            }
            _ => bail!("invalid line: '{line}'"),
        }

        row.retain(|_, v| *v != 0);
        rows.push(row);
    }

    Ok((rows, columns))
}

/// Reduces `rows` to [reduced row echelon form](https://en.wikipedia.org/wiki/Row_echelon_form)
/// using fraction-free [Gauss-Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination):
/// for each variable, selects a [pivot](https://en.wikipedia.org/wiki/Pivot_element) row,
/// eliminates the variable from all other rows with integer scaling, and normalizes
/// coefficients by their [GCD](https://en.wikipedia.org/wiki/Euclidean_algorithm).
fn eliminate<'a>(rows: &mut [Row<'a>], columns: &mut Columns<'a>) {
    let ids: Vec<_> = columns.keys().copied().collect();
    let mut used = vec![false; rows.len()];

    for id in ids {
        let mut targets = columns.remove(id).expect("id came from columns keys");

        // Pivot on a row not yet used as a pivot that still contains `id`.
        // If none exists, `id` is a free variable.
        let Some(index) = targets
            .iter()
            .position(|&to| !used[to] && rows[to].contains_key(id))
        else {
            columns.insert(id, targets);
            continue;
        };

        targets.swap(0, index);
        let from = targets[0];
        used[from] = true;
        let equation = take(&mut rows[from]);
        let pivot = equation[id];

        for to in targets.drain(1..) {
            let other = &mut rows[to];
            let Some(&coeff) = other.get(id) else {
                continue;
            };

            for v in other.values_mut() {
                *v *= pivot;
            }
            for (&col, &this) in &equation {
                let entry = other.entry(col).or_insert_with(|| {
                    if let Some(list) = columns.get_mut(col) {
                        list.push(to);
                    }
                    0
                });
                *entry -= coeff * this;
            }

            other.retain(|_, v| *v != 0);
            let g = other.values().fold(0, |acc, &v| gcd(v.abs(), acc));
            if g > 1 {
                for v in other.values_mut() {
                    *v /= g;
                }
            }
        }

        columns.insert(id, targets);
        rows[from] = equation;
    }
}

fn resolve_target<R: BufRead>(reader: R, target: &str) -> Result<Coord> {
    let mut lines = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_owned());
        }
    }

    let (mut rows, mut columns) = build_system(&lines)?;
    eliminate(&mut rows, &mut columns);

    let target_rows = columns
        .get(target)
        .with_context(|| format!("missing variable '{target}'"))?;
    ensure!(target_rows.len() == 1, "'{target}' is underdetermined");

    let equation = &rows[target_rows[0]];
    ensure!(
        equation.keys().all(|&k| k == target || k == T || k == U),
        "'{target}' depends on free variables"
    );

    let coeff = equation[target];
    let x_num = equation.get(T).copied().unwrap_or(0);
    let y_num = equation.get(U).copied().unwrap_or(0);
    ensure!(
        x_num % coeff == 0 && y_num % coeff == 0,
        "non-integer coordinates for '{target}'"
    );

    Ok((i64::try_from(x_num / coeff)?, i64::try_from(y_num / coeff)?))
}

fn part1<R: BufRead>(reader: R) -> Result<String> {
    let (x, y) = resolve_target(reader, "SHOVEL")?;
    Ok(format!("{x},{y}"))
}

fn part2<R: BufRead>(reader: R) -> Result<String> {
    let (x, y) = resolve_target(reader, "X")?;
    Ok(format!("{x},{y}"))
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

    const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!("10185,13797", part1(TEST.as_bytes())?);
        Ok(())
    }

    #[rstest]
    #[case("A", (10606, 13707))]
    #[case("B", (10623, 13546))]
    #[case("C", (10410, 13777))]
    #[case("D", (10501, 13717))]
    #[case("E", (10379, 13888))]
    #[case("F", (9960, 13817))]
    #[case("SHOVEL", (10185, 13797))]
    fn test_example_locations(#[case] name: &str, #[case] expected: Coord) -> Result<()> {
        assert_eq!(expected, resolve_target(TEST.as_bytes(), name)?);
        Ok(())
    }

    #[test]
    fn test_part1_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("10976,14391", part1(reader)?);
            Ok(())
        })
    }

    #[test]
    fn test_part2_underdetermined_intermediates() -> Result<()> {
        let input = "\
X is +10,-20 from U
P is +10,-20 from U
M is between N and V
M is between P and V
Q is between N and R
R is at 100,200
Q is at 150,250
";
        assert_eq!("200,300", part2(input.as_bytes())?);
        Ok(())
    }

    #[test]
    fn test_part2_with_input() -> Result<()> {
        with_input(INPUT_FILE, |reader| {
            assert_eq!("14912,13324", part2(reader)?);
            Ok(())
        })
    }
}
