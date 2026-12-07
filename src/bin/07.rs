use adv_code_2026::start_day;
use anyhow::{Context, Result, bail, ensure};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

type Coord = (i64, i64);

enum Expr<'a> {
    At(Coord),
    Offset { dx: i64, dy: i64, base: &'a str },
    Between { a: &'a str, b: &'a str },
}

enum Frame<'a> {
    Visit(&'a str),
    Compute { name: &'a str, expr: Expr<'a> },
}

fn parse_pair(s: &str) -> Result<Coord> {
    let (x, y) = s
        .split_once(',')
        .with_context(|| format!("expected 'x,y', got '{s}'"))?;
    Ok((x.parse()?, y.parse()?))
}

fn parse_expr(raw: &str) -> Result<Expr<'_>> {
    if let Some(coords) = raw.strip_prefix("at ") {
        return Ok(Expr::At(parse_pair(coords)?));
    }
    if let Some(rest) = raw.strip_prefix("between ") {
        let (a, b) = rest
            .split_once(" and ")
            .with_context(|| format!("expected 'A and B', got '{rest}'"))?;
        return Ok(Expr::Between { a, b });
    }
    if let Some((delta, base)) = raw.split_once(" from ") {
        let (dx, dy) = parse_pair(delta)?;
        return Ok(Expr::Offset { dx, dy, base });
    }
    bail!("unrecognized instruction: '{raw}'");
}

fn parse_instructions<R: BufRead>(reader: R) -> Result<HashMap<String, String>> {
    let mut instructions = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let (name, expr) = line
            .split_once(" is ")
            .with_context(|| format!("invalid line: '{line}'"))?;
        instructions.insert(name.to_string(), expr.to_string());
    }
    Ok(instructions)
}

fn resolve_target<'a>(instructions: &'a HashMap<String, String>, target: &'a str) -> Result<Coord> {
    let mut resolved: HashMap<&'a str, Coord> = HashMap::new();
    let mut visiting: HashSet<&'a str> = HashSet::new();
    let mut stack = vec![Frame::Visit(target)];

    while let Some(frame) = stack.pop() {
        match frame {
            Frame::Visit(name) => {
                if resolved.contains_key(name) {
                    continue;
                }
                ensure!(visiting.insert(name), "cycle detected involving '{name}'");

                let raw = instructions
                    .get(name)
                    .with_context(|| format!("missing instruction for '{name}'"))?;

                let expr = parse_expr(raw)?;
                match &expr {
                    Expr::At(coord) => {
                        visiting.remove(name);
                        resolved.insert(name, *coord);
                    }
                    Expr::Offset { base, .. } => {
                        let base = *base;
                        stack.push(Frame::Compute { name, expr });
                        stack.push(Frame::Visit(base));
                    }
                    Expr::Between { a, b } => {
                        let (a, b) = (*a, *b);
                        stack.push(Frame::Compute { name, expr });
                        stack.push(Frame::Visit(b));
                        stack.push(Frame::Visit(a));
                    }
                }
            }
            Frame::Compute { name, expr } => {
                let coord = match expr {
                    Expr::At(c) => c,
                    Expr::Offset { dx, dy, base } => {
                        let &(bx, by) = resolved
                            .get(base)
                            .with_context(|| format!("unresolved dependency '{base}'"))?;
                        (bx + dx, by + dy)
                    }
                    Expr::Between { a, b } => {
                        let &(ax, ay) = resolved
                            .get(a)
                            .with_context(|| format!("unresolved dependency '{a}'"))?;
                        let &(bx, by) = resolved
                            .get(b)
                            .with_context(|| format!("unresolved dependency '{b}'"))?;
                        ensure!(
                            ax & 1 == bx & 1 && ay & 1 == by & 1,
                            "non-integer midpoint between '{a}' and '{b}'"
                        );
                        (i64::midpoint(ax, bx), i64::midpoint(ay, by))
                    }
                };

                visiting.remove(name);
                resolved.insert(name, coord);
            }
        }
    }

    resolved
        .get(target)
        .copied()
        .with_context(|| format!("failed to resolve '{target}'"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Rational {
    num: i128,
    den: i128,
}

impl Rational {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    fn new(num: i128, den: i128) -> Result<Self> {
        ensure!(den != 0, "division by zero");
        if num == 0 {
            return Ok(Self::ZERO);
        }
        let sign = if den < 0 { -1 } else { 1 };
        let g = gcd(num.unsigned_abs(), den.unsigned_abs());
        let g = i128::try_from(g)?;
        Ok(Self {
            num: (num / g) * sign,
            den: (den / g) * sign,
        })
    }

    fn from_int(n: i64) -> Self {
        Self {
            num: i128::from(n),
            den: 1,
        }
    }

    fn checked_sub(self, rhs: Self) -> Result<Self> {
        let num = self
            .num
            .checked_mul(rhs.den)
            .and_then(|a| rhs.num.checked_mul(self.den).and_then(|b| a.checked_sub(b)))
            .context("rational subtraction overflow")?;
        let den = self
            .den
            .checked_mul(rhs.den)
            .context("rational denominator overflow")?;
        Self::new(num, den)
    }

    fn checked_mul(self, rhs: Self) -> Result<Self> {
        let num = self
            .num
            .checked_mul(rhs.num)
            .context("rational multiplication overflow")?;
        let den = self
            .den
            .checked_mul(rhs.den)
            .context("rational denominator overflow")?;
        Self::new(num, den)
    }

    fn checked_div(self, rhs: Self) -> Result<Self> {
        ensure!(rhs.num != 0, "division by zero");
        let num = self
            .num
            .checked_mul(rhs.den)
            .context("rational division overflow")?;
        let den = self
            .den
            .checked_mul(rhs.num)
            .context("rational denominator overflow")?;
        Self::new(num, den)
    }

    fn into_i64(self) -> Result<i64> {
        ensure!(
            self.den == 1,
            "non-integer coordinate: {}/{}",
            self.num,
            self.den
        );
        i64::try_from(self.num).context("coordinate out of i64 range")
    }
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

struct Equation {
    terms: Vec<(usize, i64)>,
    rhs_x: i64,
    rhs_y: i64,
}

fn add_term(terms: &mut Vec<(usize, i64)>, var: usize, coeff: i64) {
    if let Some((_, existing)) = terms.iter_mut().find(|(v, _)| *v == var) {
        *existing += coeff;
    } else {
        terms.push((var, coeff));
    }
}

fn intern<'a>(var_ids: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    if let Some(&id) = var_ids.get(name) {
        id
    } else {
        let id = var_ids.len();
        var_ids.insert(name, id);
        id
    }
}

type EquationGraph<'a> = (HashMap<&'a str, usize>, Vec<Equation>, Vec<Vec<usize>>);

fn build_equations(lines: &[String]) -> Result<EquationGraph<'_>> {
    let mut var_ids: HashMap<&str, usize> = HashMap::new();
    let mut equations = Vec::with_capacity(lines.len());
    let mut var_to_eqs: Vec<Vec<usize>> = Vec::new();

    for line in lines {
        let (name, raw_expr) = line
            .split_once(" is ")
            .with_context(|| format!("invalid line: '{line}'"))?;
        let lhs = intern(&mut var_ids, name);
        let eq_idx = equations.len();

        let mut terms = Vec::new();
        let (rhs_x, rhs_y) = match parse_expr(raw_expr)? {
            Expr::At((x, y)) => {
                add_term(&mut terms, lhs, 1);
                (x, y)
            }
            Expr::Offset { dx, dy, base } => {
                let base_id = intern(&mut var_ids, base);
                add_term(&mut terms, lhs, 1);
                add_term(&mut terms, base_id, -1);
                (dx, dy)
            }
            Expr::Between { a, b } => {
                let a_id = intern(&mut var_ids, a);
                let b_id = intern(&mut var_ids, b);
                add_term(&mut terms, lhs, 2);
                add_term(&mut terms, a_id, -1);
                add_term(&mut terms, b_id, -1);
                (0, 0)
            }
        };
        terms.retain(|&(_, c)| c != 0);

        if var_to_eqs.len() < var_ids.len() {
            var_to_eqs.resize_with(var_ids.len(), Vec::new);
        }
        for &(var, _) in &terms {
            var_to_eqs[var].push(eq_idx);
        }
        equations.push(Equation {
            terms,
            rhs_x,
            rhs_y,
        });
    }

    Ok((var_ids, equations, var_to_eqs))
}

fn component_matrix(
    target_id: usize,
    equations: &[Equation],
    var_to_eqs: &[Vec<usize>],
) -> (usize, Vec<Vec<Rational>>) {
    let mut comp_vars: HashMap<usize, usize> = HashMap::new();
    let mut comp_eqs: Vec<usize> = Vec::new();
    let mut seen_eqs = vec![false; equations.len()];
    let mut queue = VecDeque::new();

    comp_vars.insert(target_id, 0);
    queue.push_back(target_id);

    while let Some(var) = queue.pop_front() {
        for &eq_idx in &var_to_eqs[var] {
            if seen_eqs[eq_idx] {
                continue;
            }
            seen_eqs[eq_idx] = true;
            comp_eqs.push(eq_idx);

            for &(v, _) in &equations[eq_idx].terms {
                if !comp_vars.contains_key(&v) {
                    let col = comp_vars.len();
                    comp_vars.insert(v, col);
                    queue.push_back(v);
                }
            }
        }
    }

    let n_vars = comp_vars.len();
    let mut matrix = vec![vec![Rational::ZERO; n_vars + 2]; comp_eqs.len()];

    for (row, &eq_idx) in comp_eqs.iter().enumerate() {
        let eq = &equations[eq_idx];
        for &(var, coeff) in &eq.terms {
            let col = comp_vars[&var];
            matrix[row][col] = Rational::from_int(coeff);
        }
        matrix[row][n_vars] = Rational::from_int(eq.rhs_x);
        matrix[row][n_vars + 1] = Rational::from_int(eq.rhs_y);
    }

    (n_vars, matrix)
}

fn rref_solve(matrix: &mut [Vec<Rational>], n_vars: usize, target: &str) -> Result<Coord> {
    let n_cols = n_vars + 2;
    let mut pivot_row = 0;
    let mut target_row = None;

    for col in 0..n_vars {
        let Some(found) = (pivot_row..matrix.len()).find(|&r| matrix[r][col] != Rational::ZERO)
        else {
            continue;
        };
        matrix.swap(pivot_row, found);

        let pivot = matrix[pivot_row][col];
        if pivot != Rational::ONE {
            for cell in &mut matrix[pivot_row][col..n_cols] {
                *cell = cell.checked_div(pivot)?;
            }
        }

        let (upper, rest) = matrix.split_at_mut(pivot_row);
        let (pivot_slice, lower) = rest.split_first_mut().expect("pivot row exists");
        for row in upper.iter_mut().chain(lower.iter_mut()) {
            let factor = row[col];
            if factor == Rational::ZERO {
                continue;
            }
            row[col] = Rational::ZERO;
            for (cell, &p_cell) in row[col + 1..n_cols]
                .iter_mut()
                .zip(&pivot_slice[col + 1..n_cols])
            {
                if p_cell != Rational::ZERO {
                    *cell = cell.checked_sub(factor.checked_mul(p_cell)?)?;
                }
            }
        }

        if col == 0 {
            target_row = Some(pivot_row);
        }
        pivot_row += 1;
    }

    for row in &matrix[pivot_row..] {
        ensure!(
            row[n_vars] == Rational::ZERO && row[n_vars + 1] == Rational::ZERO,
            "inconsistent equation system"
        );
    }

    let t_row = target_row.with_context(|| format!("'{target}' is unconstrained"))?;
    ensure!(
        matrix[t_row][1..n_vars]
            .iter()
            .all(|&c| c == Rational::ZERO),
        "'{target}' is underdetermined"
    );

    Ok((
        matrix[t_row][n_vars].into_i64()?,
        matrix[t_row][n_vars + 1].into_i64()?,
    ))
}

fn resolve_linear<R: BufRead>(reader: R, target: &str) -> Result<Coord> {
    let mut lines = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if !line.is_empty() {
            lines.push(line);
        }
    }

    let (var_ids, equations, var_to_eqs) = build_equations(&lines)?;
    let target_id = *var_ids
        .get(target)
        .with_context(|| format!("missing variable '{target}'"))?;
    let (n_vars, mut matrix) = component_matrix(target_id, &equations, &var_to_eqs);
    rref_solve(&mut matrix, n_vars, target)
}

fn part1<R: BufRead>(reader: R) -> Result<String> {
    let instructions = parse_instructions(reader)?;
    let (x, y) = resolve_target(&instructions, "SHOVEL")?;
    Ok(format!("{x},{y}"))
}

fn part2<R: BufRead>(reader: R) -> Result<String> {
    let (x, y) = resolve_linear(reader, "X")?;
    Ok(format!("{x},{y}"))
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
        assert_eq!("10185,13797", part1(BufReader::new(TEST.as_bytes()))?);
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
        let instructions = parse_instructions(BufReader::new(TEST.as_bytes()))?;
        assert_eq!(expected, resolve_target(&instructions, name)?);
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
    fn test_linear_solver_on_part1_example() -> Result<()> {
        assert_eq!(
            (10185, 13797),
            resolve_linear(BufReader::new(TEST.as_bytes()), "SHOVEL")?
        );
        Ok(())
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
        assert_eq!("200,300", part2(BufReader::new(input.as_bytes()))?);
        Ok(())
    }

    // #[test]
    // fn test_part2_with_input() -> Result<()> {
    //     with_input(INPUT_FILE, |reader| {
    //         assert_eq!("14912,13324", part2(reader)?);
    //         Ok(())
    //     })
    // }
}
