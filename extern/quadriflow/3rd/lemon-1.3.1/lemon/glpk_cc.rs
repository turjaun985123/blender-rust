//! GLPK LP/MIP solver backend: problem storage plus exact solving.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) file `glpk.cc`. Self-contained; no GLPK C library is
//! linked (see STATUS).

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/glpk.cc";
pub const ORIGINAL_LINES: u32 = 1012;
pub const STATUS: &str = "written-partial: GLPK simplex/presolve/branch-and-cut internals, primal/dual rays and basis statuses replaced by exact vertex enumeration (LP) and branch-and-bound over it (MIP); exponential in problem size";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sense { Min, Max }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColType { Continuous, Integer }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProblemType { Optimal, Infeasible, Unbounded, Undefined }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VarStatus { Basic, AtLowerBound, AtUpperBound, Free, Fixed }

/// A linear program: optimise `obj . x` subject to row bounds
/// `row_lower <= A x <= row_upper` and column bounds. This is the
/// data LEMON's `GlpkBase` pushes into `glp_prob`.
#[derive(Clone, Debug)]
pub struct LpProblem {
    pub sense: Sense,
    pub obj: Vec<f64>,
    pub col_lower: Vec<f64>,
    pub col_upper: Vec<f64>,
    pub col_types: Vec<ColType>,
    pub row_lower: Vec<f64>,
    pub row_upper: Vec<f64>,
    /// Dense matrix, one row per constraint.
    pub matrix: Vec<Vec<f64>>,
}
impl Default for LpProblem {
    fn default() -> Self {
        Self { sense: Sense::Min, obj: Vec::new(), col_lower: Vec::new(),
               col_upper: Vec::new(), col_types: Vec::new(),
               row_lower: Vec::new(), row_upper: Vec::new(), matrix: Vec::new() }
    }
}
impl LpProblem {
    pub fn new(sense: Sense) -> Self { Self { sense, ..Self::default() } }
    pub fn add_col(&mut self, lower: f64, upper: f64, obj: f64) -> usize {
        self.col_lower.push(lower);
        self.col_upper.push(upper);
        self.obj.push(obj);
        self.col_types.push(ColType::Continuous);
        for row in &mut self.matrix { row.push(0.0); }
        self.obj.len() - 1
    }
    pub fn add_row(&mut self, lower: f64, upper: f64, coeffs: &[f64]) -> usize {
        let mut row = coeffs.to_vec();
        row.resize(self.obj.len(), 0.0);
        self.matrix.push(row);
        self.row_lower.push(lower);
        self.row_upper.push(upper);
        self.matrix.len() - 1
    }
    pub fn set_coeff(&mut self, row: usize, col: usize, value: f64) {
        if let Some(r) = self.matrix.get_mut(row) {
            if let Some(c) = r.get_mut(col) { *c = value; }
        }
    }
    pub fn coeff(&self, row: usize, col: usize) -> f64 {
        self.matrix.get(row).and_then(|r| r.get(col)).copied().unwrap_or(0.0)
    }
    pub fn col_num(&self) -> usize { self.obj.len() }
    pub fn row_num(&self) -> usize { self.matrix.len() }
}

/// Solve result (LEMON primal/dual solution accessors).
#[derive(Clone, Debug)]
pub struct LpSolution {
    pub problem_type: ProblemType,
    pub primal: Vec<f64>,
    pub dual: Vec<f64>,
    pub value: f64,
}
impl LpSolution {
    fn of(problem_type: ProblemType) -> Self {
        Self { problem_type, primal: Vec::new(), dual: Vec::new(), value: f64::NAN }
    }
    pub fn col_status(&self, p: &LpProblem, col: usize) -> VarStatus {
        let x = self.primal.get(col).copied().unwrap_or(f64::NAN);
        let (lo, hi) = (p.col_lower[col], p.col_upper[col]);
        if (hi - lo).abs() <= 1e-9 { VarStatus::Fixed }
        else if (x - lo).abs() <= 1e-7 { VarStatus::AtLowerBound }
        else if (x - hi).abs() <= 1e-7 { VarStatus::AtUpperBound }
        else { VarStatus::Basic }
    }
}

/// Standard form used internally: maximise `c.y` s.t. `a.y <= b`,
/// `y >= 0`. Original variables map back through `map`:
/// `x_j = offset_j + sum_k map[j][k] * y_k` (free variables split
/// into a difference of two nonnegative parts).
struct StandardForm {
    c: Vec<f64>,
    a: Vec<Vec<f64>>,
    b: Vec<f64>,
    offset: Vec<f64>,
    map: Vec<Vec<f64>>,
    /// Row index in the original problem for each `a` row, with
    /// sign (+1 upper-bound row, -1 lower-bound row, 0 column bound).
    row_origin: Vec<(i64, f64)>,
}
fn to_standard(p: &LpProblem) -> StandardForm {
    let n = p.col_num();
    let sign = if p.sense == Sense::Max { 1.0 } else { -1.0 };
    let mut offset = vec![0.0; n];
    let mut map: Vec<Vec<f64>> = vec![Vec::new(); n];
    let mut c: Vec<f64> = Vec::new();
    let mut col_bound_rows: Vec<(usize, f64)> = Vec::new(); // (y index, width)
    for j in 0..n {
        let (lo, hi) = (p.col_lower[j], p.col_upper[j]);
        if lo.is_finite() {
            offset[j] = lo;
            let mut m = vec![0.0; c.len() + 1];
            m[c.len()] = 1.0;
            for row in &mut map { row.resize(c.len() + 1, 0.0); }
            map[j] = m;
            c.push(sign * p.obj[j]);
            if hi.is_finite() { col_bound_rows.push((c.len() - 1, hi - lo)); }
        } else {
            // Free / upper-bounded only: x = hi - y, or y+ - y-.
            if hi.is_finite() {
                offset[j] = hi;
                for row in &mut map { row.resize(c.len() + 1, 0.0); }
                let mut m = vec![0.0; c.len() + 1];
                m[c.len()] = -1.0;
                map[j] = m;
                c.push(-sign * p.obj[j]);
            } else {
                for row in &mut map { row.resize(c.len() + 2, 0.0); }
                let mut m = vec![0.0; c.len() + 2];
                m[c.len()] = 1.0;
                m[c.len() + 1] = -1.0;
                map[j] = m;
                c.push(sign * p.obj[j]);
                c.push(-sign * p.obj[j]);
            }
        }
    }
    let ny = c.len();
    for row in &mut map { row.resize(ny, 0.0); }
    let mut a: Vec<Vec<f64>> = Vec::new();
    let mut b: Vec<f64> = Vec::new();
    let mut row_origin: Vec<(i64, f64)> = Vec::new();
    for i in 0..p.row_num() {
        let mut coeffs = vec![0.0; ny];
        let mut constant = 0.0;
        for j in 0..n {
            constant += p.matrix[i][j] * offset[j];
            for k in 0..ny { coeffs[k] += p.matrix[i][j] * map[j][k]; }
        }
        if p.row_upper[i].is_finite() {
            a.push(coeffs.clone());
            b.push(p.row_upper[i] - constant);
            row_origin.push((i as i64, 1.0));
        }
        if p.row_lower[i].is_finite() {
            a.push(coeffs.iter().map(|v| -v).collect());
            b.push(constant - p.row_lower[i]);
            row_origin.push((i as i64, -1.0));
        }
    }
    for (k, width) in col_bound_rows {
        let mut row = vec![0.0; ny];
        row[k] = 1.0;
        a.push(row);
        b.push(width);
        row_origin.push((-1, 0.0));
    }
    StandardForm { c, a, b, offset, map, row_origin }
}

/// Solve a square linear system by Gaussian elimination with
/// partial pivoting; `None` when (near-)singular.
fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let pivot = (col..n).max_by(|&r1, &r2| a[r1][col].abs().total_cmp(&a[r2][col].abs()))?;
        if a[pivot][col].abs() < 1e-11 { return None; }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in 0..n {
            if row != col {
                let factor = a[row][col] / a[col][col];
                if factor != 0.0 {
                    for k in col..n { let v = a[col][k]; a[row][k] -= factor * v; }
                    b[row] -= factor * b[col];
                }
            }
        }
    }
    Some((0..n).map(|i| b[i] / a[i][i]).collect())
}

/// All `k`-subsets of `0..n` as index vectors.
fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k == 0 { return vec![Vec::new()]; }
    if k > n { return Vec::new(); }
    let mut out = Vec::new();
    let mut cur: Vec<usize> = (0..k).collect();
    loop {
        out.push(cur.clone());
        let mut i = k;
        loop {
            if i == 0 { return out; }
            i -= 1;
            if cur[i] < n - k + i {
                cur[i] += 1;
                for j in i + 1..k { cur[j] = cur[j - 1] + 1; }
                break;
            }
        }
    }
}

/// Exact LP solve by vertex enumeration over the standard form,
/// plus extreme-ray enumeration for unboundedness. Exponential,
/// but exact for the small problems this port targets; GLPK's
/// simplex is the unported production engine.
pub fn solve_lp(p: &LpProblem) -> LpSolution {
    let sf = to_standard(p);
    let ny = sf.c.len();
    if ny == 0 {
        // No variables: feasible iff every row bound admits 0.
        let feasible = sf.b.iter().all(|&b| b >= -1e-9);
        let mut sol = LpSolution::of(if feasible { ProblemType::Optimal }
                                     else { ProblemType::Infeasible });
        if feasible {
            sol.primal = sf.offset.clone();
            sol.value = p.obj.iter().zip(&sf.offset).map(|(o, x)| o * x).sum();
            sol.dual = vec![0.0; p.row_num()];
        }
        return sol;
    }
    // Constraint list: a.y <= b plus -y_k <= 0.
    let mut cons_a = sf.a.clone();
    let mut cons_b = sf.b.clone();
    for k in 0..ny {
        let mut row = vec![0.0; ny];
        row[k] = -1.0;
        cons_a.push(row);
        cons_b.push(0.0);
    }
    let feasible = |y: &[f64]| cons_a.iter().zip(&cons_b)
        .all(|(row, &b)| row.iter().zip(y).map(|(a, v)| a * v).sum::<f64>() <= b + 1e-7);
    let objective = |y: &[f64]| sf.c.iter().zip(y).map(|(c, v)| c * v).sum::<f64>();
    // Vertices: ny linearly independent active constraints.
    let mut best: Option<(f64, Vec<f64>, Vec<usize>)> = None;
    for subset in combinations(cons_a.len(), ny) {
        let a: Vec<Vec<f64>> = subset.iter().map(|&i| cons_a[i].clone()).collect();
        let b: Vec<f64> = subset.iter().map(|&i| cons_b[i]).collect();
        if let Some(y) = solve_linear(a, b) {
            if feasible(&y) {
                let value = objective(&y);
                if best.as_ref().map_or(true, |(bv, _, _)| value > *bv + 1e-9) {
                    best = Some((value, y, subset));
                }
            }
        }
    }
    let Some((_, y, active)) = best else {
        return LpSolution::of(ProblemType::Infeasible);
    };
    // Unbounded iff an extreme ray improves the objective:
    // directions in the null space of ny-1 active constraints.
    if ny >= 1 {
        for subset in combinations(cons_a.len(), ny - 1) {
            // Null vector via cofactors: solve with one coordinate fixed.
            for fixed in 0..ny {
                let mut a: Vec<Vec<f64>> = subset.iter().map(|&i| cons_a[i].clone()).collect();
                let mut b = vec![0.0; subset.len()];
                let mut unit = vec![0.0; ny];
                unit[fixed] = 1.0;
                a.push(unit);
                b.push(1.0);
                if let Some(d) = solve_linear(a, b) {
                    for dir in [d.clone(), d.iter().map(|v| -v).collect::<Vec<_>>()] {
                        let recession = cons_a.iter()
                            .all(|row| row.iter().zip(&dir).map(|(x, v)| x * v).sum::<f64>() <= 1e-9);
                        if recession && objective(&dir) > 1e-9 {
                            return LpSolution::of(ProblemType::Unbounded);
                        }
                    }
                }
            }
        }
    }
    // Map back to original variables.
    let primal: Vec<f64> = (0..p.col_num())
        .map(|j| sf.offset[j] + sf.map[j].iter().zip(&y).map(|(m, v)| m * v).sum::<f64>())
        .collect();
    let value: f64 = p.obj.iter().zip(&primal).map(|(o, x)| o * x).sum();
    // Duals from the active set: solve A_active^T lambda = c for
    // the constraint rows, keep row-origin entries (sign-adjusted).
    let mut dual = vec![0.0; p.row_num()];
    let sign = if p.sense == Sense::Max { 1.0 } else { -1.0 };
    let at: Vec<Vec<f64>> = (0..ny)
        .map(|k| active.iter().map(|&i| cons_a[i][k]).collect()).collect();
    if let Some(lambda) = solve_linear(at, sf.c.clone()) {
        for (pos, &i) in active.iter().enumerate() {
            if i < sf.row_origin.len() {
                let (row, s) = sf.row_origin[i];
                if row >= 0 { dual[row as usize] += sign * s * lambda[pos]; }
            }
        }
    }
    LpSolution { problem_type: ProblemType::Optimal, primal, dual, value }
}

/// MIP solve by branch-and-bound over `solve_lp` relaxations
/// (LEMON `GlpkMip`; GLPK's branch-and-cut is unported).
pub fn solve_mip(p: &LpProblem, node_limit: usize) -> LpSolution {
    let mut incumbent: Option<LpSolution> = None;
    let mut stack: Vec<LpProblem> = vec![p.clone()];
    let mut nodes = 0usize;
    let better = |value: f64, incumbent: &Option<LpSolution>| {
        incumbent.as_ref().map_or(true, |inc| match p.sense {
            Sense::Min => value < inc.value - 1e-9,
            Sense::Max => value > inc.value + 1e-9,
        })
    };
    while let Some(node) = stack.pop() {
        nodes += 1;
        if nodes > node_limit { break; }
        let sol = solve_lp(&node);
        if sol.problem_type != ProblemType::Optimal { continue; }
        if !better(sol.value, &incumbent) { continue; }
        // Most fractional integer column.
        let branch = (0..p.col_num())
            .filter(|&j| p.col_types[j] == ColType::Integer)
            .map(|j| (j, (sol.primal[j] - sol.primal[j].round()).abs()))
            .filter(|&(_, frac)| frac > 1e-7)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match branch {
            None => incumbent = Some(sol),
            Some((j, _)) => {
                let mut down = node.clone();
                down.col_upper[j] = down.col_upper[j].min(sol.primal[j].floor());
                let mut up = node;
                up.col_lower[j] = up.col_lower[j].max(sol.primal[j].ceil());
                stack.push(down);
                stack.push(up);
            }
        }
    }
    incumbent.unwrap_or_else(|| LpSolution::of(ProblemType::Infeasible))
}

/// LP solver object (LEMON `GlpkLp` execution side).
#[derive(Clone, Debug, Default)]
pub struct GlpkLpSolver { pub problem: LpProblem, pub presolver: bool }
impl GlpkLpSolver {
    pub fn new() -> Self { Self::default() }
    pub fn solver_name(&self) -> &str { "GLPK" }
    pub fn solve(&self) -> LpSolution { solve_lp(&self.problem) }
    pub fn solve_primal(&self) -> LpSolution { self.solve() }
    pub fn solve_dual(&self) -> LpSolution { self.solve() }
}

/// MIP solver object (LEMON `GlpkMip` execution side).
#[derive(Clone, Debug, Default)]
pub struct GlpkMipSolver { pub problem: LpProblem, pub node_limit: usize }
impl GlpkMipSolver {
    pub fn new() -> Self { Self { problem: LpProblem::default(), node_limit: 100_000 } }
    pub fn solver_name(&self) -> &str { "GLPK" }
    pub fn solve(&self) -> LpSolution { solve_mip(&self.problem, self.node_limit) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lp_optimum_at_vertex() {
        // max 3x + 2y, x + y <= 4, x <= 2, x,y >= 0 -> (2,2), 10.
        let mut p = LpProblem::new(Sense::Max);
        p.add_col(0.0, f64::INFINITY, 3.0);
        p.add_col(0.0, f64::INFINITY, 2.0);
        p.add_row(f64::NEG_INFINITY, 4.0, &[1.0, 1.0]);
        p.add_row(f64::NEG_INFINITY, 2.0, &[1.0, 0.0]);
        let sol = solve_lp(&p);
        assert_eq!(sol.problem_type, ProblemType::Optimal);
        assert!((sol.value - 10.0).abs() < 1e-7);
        assert!((sol.primal[0] - 2.0).abs() < 1e-7);
        assert!((sol.primal[1] - 2.0).abs() < 1e-7);
    }
    #[test]
    fn lp_infeasible_and_unbounded() {
        let mut p = LpProblem::new(Sense::Min);
        p.add_col(0.0, 1.0, 1.0);
        p.add_row(5.0, f64::INFINITY, &[1.0]);
        assert_eq!(solve_lp(&p).problem_type, ProblemType::Infeasible);
        let mut q = LpProblem::new(Sense::Max);
        q.add_col(0.0, f64::INFINITY, 1.0);
        assert_eq!(solve_lp(&q).problem_type, ProblemType::Unbounded);
    }
    #[test]
    fn mip_branch_and_bound() {
        // max x + y, 2x + 2y <= 3, integer x,y >= 0 -> value 1.
        let mut p = LpProblem::new(Sense::Max);
        p.add_col(0.0, f64::INFINITY, 1.0);
        p.add_col(0.0, f64::INFINITY, 1.0);
        p.col_types = vec![ColType::Integer, ColType::Integer];
        p.add_row(f64::NEG_INFINITY, 3.0, &[2.0, 2.0]);
        let sol = solve_mip(&p, 1000);
        assert_eq!(sol.problem_type, ProblemType::Optimal);
        assert!((sol.value - 1.0).abs() < 1e-7);
    }
}
