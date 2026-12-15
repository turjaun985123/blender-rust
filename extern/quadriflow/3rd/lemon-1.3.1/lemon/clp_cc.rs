//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/clp.cc`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original forwards every LpSolver operation to COIN-OR ClpSimplex.
//! Here the same model is solved by an owned two-phase dictionary
//! simplex (Bland-style pivot choice), bounds/free vars transformed.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/clp.cc";
pub const ORIGINAL_LINES: u32 = 464;
pub const STATUS: &str = "written-partial: COIN-OR ClpSimplex replaced by owned two-phase simplex; primal/dual rays not produced";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense { Min, Max }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Infeasible, Optimal, Unbounded }
const EPS: f64 = 1e-9;
/// Dictionary simplex: max c.x_N + v, x_B = b - A x_N, x >= 0.
struct Dictionary {
    n: Vec<usize>, // nonbasic var ids
    bvars: Vec<usize>,
    a: Vec<Vec<f64>>,
    b: Vec<f64>,
    c: Vec<f64>,
    v: f64,
}
impl Dictionary {
    fn pivot(&mut self, l: usize, e: usize) {
        let ale = self.a[l][e];
        let be = self.b[l] / ale;
        let mut new_row = vec![0.0; self.n.len()];
        for j in 0..self.n.len() {
            new_row[j] = if j == e { 1.0 / ale } else { self.a[l][j] / ale };
        }
        for i in 0..self.bvars.len() {
            if i == l { continue; }
            let aie = self.a[i][e];
            self.b[i] -= aie * be;
            for j in 0..self.n.len() {
                if j == e { self.a[i][j] = -aie / ale; }
                else { self.a[i][j] -= aie * new_row[j]; }
            }
        }
        self.v += self.c[e] * be;
        let ce = self.c[e];
        for j in 0..self.n.len() {
            if j == e { self.c[j] = -ce / ale; } else { self.c[j] -= ce * new_row[j]; }
        }
        self.a[l] = new_row;
        self.b[l] = be;
        std::mem::swap(&mut self.bvars[l], &mut self.n[e]);
    }
    /// Returns Optimal or Unbounded (assumes feasible dictionary).
    fn optimize(&mut self) -> ProblemType {
        loop {
            // entering: smallest var id with positive reduced cost
            let mut e: Option<usize> = None;
            for j in 0..self.n.len() {
                if self.c[j] > EPS && e.map_or(true, |be| self.n[j] < self.n[be]) { e = Some(j); }
            }
            let Some(e) = e else { return ProblemType::Optimal };
            // leaving: min ratio, tie smallest basic var id
            let mut l: Option<usize> = None;
            for i in 0..self.bvars.len() {
                if self.a[i][e] > EPS {
                    let ratio = self.b[i] / self.a[i][e];
                    let better = match l {
                        None => true,
                        Some(bl) => {
                            let br = self.b[bl] / self.a[bl][e];
                            ratio < br - EPS || ((ratio - br).abs() <= EPS && self.bvars[i] < self.bvars[bl])
                        }
                    };
                    if better { l = Some(i); }
                }
            }
            let Some(l) = l else { return ProblemType::Unbounded };
            self.pivot(l, e);
        }
    }
}
/// Solve max obj.y s.t. a y <= rhs, y >= 0. Returns (type, y, value).
pub fn simplex_max(obj: &[f64], a: &[Vec<f64>], rhs: &[f64]) -> (ProblemType, Vec<f64>, f64) {
    let ny = obj.len();
    let m = rhs.len();
    let mut d = Dictionary {
        n: (0..ny).collect(),
        bvars: (ny..ny + m).collect(),
        a: a.to_vec(),
        b: rhs.to_vec(),
        c: obj.to_vec(),
        v: 0.0,
    };
    if m > 0 && d.b.iter().any(|&x| x < -EPS) {
        // Auxiliary problem with artificial x0 (id ny+m).
        let aux_id = ny + m;
        d.n.push(aux_id);
        for row in &mut d.a { row.push(-1.0); }
        let saved_c = std::mem::replace(&mut d.c, {
            let mut c = vec![0.0; ny]; c.push(-1.0); c
        });
        let l = (0..m).min_by(|&i, &j| d.b[i].partial_cmp(&d.b[j]).unwrap()).unwrap();
        let e = d.n.len() - 1;
        d.pivot(l, e);
        let _ = d.optimize();
        if d.v < -1e-7 {
            return (ProblemType::Infeasible, vec![0.0; ny], 0.0);
        }
        // Drive x0 out of basis if present.
        if let Some(l) = d.bvars.iter().position(|&x| x == aux_id) {
            if let Some(e) = (0..d.n.len()).find(|&j| d.a[l][j].abs() > EPS) {
                d.pivot(l, e);
            }
        }
        // Remove x0 column.
        if let Some(e) = d.n.iter().position(|&x| x == aux_id) {
            d.n.remove(e);
            for row in &mut d.a { row.remove(e); }
        }
        // Restore original objective in current dictionary.
        d.v = 0.0;
        d.c = vec![0.0; d.n.len()];
        for var in 0..ny {
            let cj = saved_c[var];
            if cj == 0.0 { continue; }
            if let Some(j) = d.n.iter().position(|&x| x == var) {
                d.c[j] += cj;
            } else if let Some(i) = d.bvars.iter().position(|&x| x == var) {
                d.v += cj * d.b[i];
                for j in 0..d.n.len() { let aij = d.a[i][j]; d.c[j] -= cj * aij; }
            }
        }
    }
    match d.optimize() {
        ProblemType::Unbounded => (ProblemType::Unbounded, vec![0.0; ny], f64::INFINITY),
        _ => {
            let mut y = vec![0.0; ny];
            for (i, &var) in d.bvars.iter().enumerate() {
                if var < ny { y[var] = d.b[i]; }
            }
            (ProblemType::Optimal, y, d.v)
        }
    }
}
/// Full LP model (mirrors clp_h::ClpLp fields).
#[derive(Debug, Clone, PartialEq)]
pub struct LpModel {
    pub sense: Sense,
    pub obj: Vec<f64>,
    pub col_lo: Vec<f64>,
    pub col_hi: Vec<f64>,
    pub row_lo: Vec<f64>,
    pub row_hi: Vec<f64>,
    pub coeffs: Vec<Vec<f64>>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct LpSolution {
    pub problem_type: ProblemType,
    pub primal: Vec<f64>,
    pub primal_value: f64,
}
/// Transform bounds/free variables and solve.
pub fn solve_lp(model: &LpModel) -> LpSolution {
    let n = model.obj.len();
    // y variables: for each x_j, x = shift + sum coef*y
    let mut shift = vec![0.0; n];
    let mut y_of: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    let mut ny = 0usize;
    let mut extra_rows: Vec<(Vec<f64>, f64)> = Vec::new(); // filled after ny known
    let mut upper_bounds: Vec<(usize, f64)> = Vec::new();
    for j in 0..n {
        let (lo, hi) = (model.col_lo[j], model.col_hi[j]);
        if lo.is_finite() {
            shift[j] = lo;
            y_of[j].push((ny, 1.0)); ny += 1;
            if hi.is_finite() { upper_bounds.push((j, hi - lo)); }
        } else if hi.is_finite() {
            shift[j] = hi;
            y_of[j].push((ny, -1.0)); ny += 1;
        } else {
            y_of[j].push((ny, 1.0)); y_of[j].push((ny + 1, -1.0)); ny += 2;
        }
    }
    let sign = if model.sense == Sense::Max { 1.0 } else { -1.0 };
    let mut obj_y = vec![0.0; ny];
    for j in 0..n {
        for &(yi, coef) in &y_of[j] { obj_y[yi] += sign * model.obj[j] * coef; }
    }
    let mut a_rows: Vec<Vec<f64>> = Vec::new();
    let mut rhs: Vec<f64> = Vec::new();
    for r in 0..model.row_lo.len() {
        let mut row = vec![0.0; ny];
        let mut const_part = 0.0;
        for j in 0..n {
            const_part += model.coeffs[r][j] * shift[j];
            for &(yi, coef) in &y_of[j] { row[yi] += model.coeffs[r][j] * coef; }
        }
        if model.row_hi[r].is_finite() {
            a_rows.push(row.clone()); rhs.push(model.row_hi[r] - const_part);
        }
        if model.row_lo[r].is_finite() {
            a_rows.push(row.iter().map(|v| -v).collect());
            rhs.push(const_part - model.row_lo[r]);
        }
    }
    for (j, bound) in upper_bounds {
        let mut row = vec![0.0; ny];
        row[y_of[j][0].0] = 1.0;
        extra_rows.push((row, bound));
    }
    for (row, bound) in extra_rows { a_rows.push(row); rhs.push(bound); }
    let (pt, y, _val) = simplex_max(&obj_y, &a_rows, &rhs);
    if pt != ProblemType::Optimal {
        return LpSolution { problem_type: pt, primal: vec![0.0; n], primal_value: 0.0 };
    }
    let mut primal = shift.clone();
    for j in 0..n {
        for &(yi, coef) in &y_of[j] { primal[j] += coef * y[yi]; }
    }
    let primal_value: f64 = model.obj.iter().zip(&primal).map(|(c, x)| c * x).sum();
    LpSolution { problem_type: pt, primal, primal_value }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn model(sense: Sense) -> LpModel {
        // max 3x+2y s.t. x+y<=4, x<=2, x,y>=0  -> x=2,y=2 val 10
        LpModel { sense, obj: vec![3.0, 2.0], col_lo: vec![0.0, 0.0],
                  col_hi: vec![f64::INFINITY; 2], row_lo: vec![-f64::INFINITY, -f64::INFINITY],
                  row_hi: vec![4.0, 2.0], coeffs: vec![vec![1.0, 1.0], vec![1.0, 0.0]] }
    }
    #[test]
    fn solves_max_and_min() {
        let s = solve_lp(&model(Sense::Max));
        assert_eq!(s.problem_type, ProblemType::Optimal);
        assert!((s.primal_value - 10.0).abs() < 1e-7);
        // min x+y s.t. x+y>=3 -> 3 (auxiliary phase)
        let mut m = model(Sense::Min);
        m.obj = vec![1.0, 1.0];
        m.row_lo = vec![3.0]; m.row_hi = vec![f64::INFINITY];
        m.coeffs = vec![vec![1.0, 1.0]];
        let s2 = solve_lp(&m);
        assert_eq!(s2.problem_type, ProblemType::Optimal);
        assert!((s2.primal_value - 3.0).abs() < 1e-7);
    }
    #[test]
    fn infeasible_unbounded_free() {
        let mut m = model(Sense::Max);
        m.row_lo = vec![10.0]; m.row_hi = vec![4.0]; m.coeffs = vec![vec![1.0, 1.0]];
        assert_eq!(solve_lp(&m).problem_type, ProblemType::Infeasible);
        let mut u = model(Sense::Max);
        u.row_lo = vec![]; u.row_hi = vec![]; u.coeffs = vec![];
        assert_eq!(solve_lp(&u).problem_type, ProblemType::Unbounded);
        // free variable: min x s.t. x>=-5 -> -5
        let f = LpModel { sense: Sense::Min, obj: vec![1.0],
            col_lo: vec![-f64::INFINITY], col_hi: vec![f64::INFINITY],
            row_lo: vec![-5.0], row_hi: vec![f64::INFINITY], coeffs: vec![vec![1.0]] };
        let sf = solve_lp(&f);
        assert!((sf.primal_value + 5.0).abs() < 1e-7);
    }
}
