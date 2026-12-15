//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/cplex.cc`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Implementation of the LEMON-CPLEX interface. The proprietary CPLEX
//! library cannot be linked from Rust here, so the solver core is a
//! native two-phase simplex (Bland-style smallest-index pivoting)
//! over a dense tableau, with branch-and-bound on top for MIP.
//! Variables are shifted/split to non-negative form, row bounds become
//! inequality rows, and column upper bounds become explicit rows.
//! The public surface mirrors the original `_addCol`/`_solve`/... set.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/cplex.cc";
pub const ORIGINAL_LINES: u32 = 994;
pub const STATUS: &str =
    "written-partial: proprietary CPLEX C API and license environment not ported (native simplex + branch-and-bound substituted); dual rays and basis statuses approximated";

use std::collections::HashMap;
use std::fmt;

pub const INF: f64 = f64::INFINITY;
const EPS: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    Min,
    Max,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarType {
    Continuous,
    Integer,
    Binary,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProblemType {
    Infeasible,
    Optimal,
    Unbounded,
    #[default]
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarStatus {
    Basic,
    AtLowerBound,
    AtUpperBound,
    Free,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageLevel {
    Quiet,
    Normal,
    Verbose,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenseError(pub String);
impl fmt::Display for LicenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CPLEX license error: {}", self.0)
    }
}
impl std::error::Error for LicenseError {}

/// Environment token (no proprietary library is linked).
#[derive(Clone, Copy, Debug, Default)]
pub struct CplexEnv {
    pub licensed: bool,
}
impl CplexEnv {
    pub fn new() -> Result<Self, LicenseError> {
        Ok(Self { licensed: true })
    }
}

/// Problem model shared by the LP and MIP solvers (`CplexBase`).
#[derive(Clone, Debug)]
pub struct CplexBase {
    pub env: CplexEnv,
    col_lower: Vec<f64>,
    col_upper: Vec<f64>,
    col_obj: Vec<f64>,
    col_type: Vec<VarType>,
    col_name: Vec<String>,
    row_lower: Vec<f64>,
    row_upper: Vec<f64>,
    row_name: Vec<String>,
    coeffs: HashMap<(usize, usize), f64>,
    sense: Sense,
    message_level: MessageLevel,
}
impl Default for CplexBase {
    fn default() -> Self {
        Self::new()
    }
}
impl CplexBase {
    pub fn new() -> Self {
        Self {
            env: CplexEnv::default(),
            col_lower: Vec::new(),
            col_upper: Vec::new(),
            col_obj: Vec::new(),
            col_type: Vec::new(),
            col_name: Vec::new(),
            row_lower: Vec::new(),
            row_upper: Vec::new(),
            row_name: Vec::new(),
            coeffs: HashMap::new(),
            sense: Sense::Min,
            message_level: MessageLevel::Normal,
        }
    }
    pub fn col_count(&self) -> usize {
        self.col_lower.len()
    }
    pub fn row_count(&self) -> usize {
        self.row_lower.len()
    }
    pub fn add_col(&mut self) -> usize {
        self.col_lower.push(0.0);
        self.col_upper.push(INF);
        self.col_obj.push(0.0);
        self.col_type.push(VarType::Continuous);
        self.col_name.push(format!("x{}", self.col_lower.len() - 1));
        self.col_lower.len() - 1
    }
    pub fn add_row(&mut self) -> usize {
        self.row_lower.push(-INF);
        self.row_upper.push(INF);
        self.row_name.push(format!("r{}", self.row_lower.len() - 1));
        self.row_lower.len() - 1
    }
    pub fn add_row_with(&mut self, lower: f64, coeffs: &[(usize, f64)], upper: f64) -> usize {
        let row = self.add_row();
        self.row_lower[row] = lower;
        self.row_upper[row] = upper;
        for &(col, value) in coeffs {
            self.set_coeff(row, col, value);
        }
        row
    }
    pub fn erase_col(&mut self, col: usize) {
        if col >= self.col_count() {
            return;
        }
        self.col_lower.remove(col);
        self.col_upper.remove(col);
        self.col_obj.remove(col);
        self.col_type.remove(col);
        self.col_name.remove(col);
        self.coeffs = self
            .coeffs
            .drain()
            .filter_map(|((r, c), v)| {
                if c == col {
                    None
                } else {
                    Some(((r, if c > col { c - 1 } else { c }), v))
                }
            })
            .collect();
    }
    pub fn erase_row(&mut self, row: usize) {
        if row >= self.row_count() {
            return;
        }
        self.row_lower.remove(row);
        self.row_upper.remove(row);
        self.row_name.remove(row);
        self.coeffs = self
            .coeffs
            .drain()
            .filter_map(|((r, c), v)| {
                if r == row {
                    None
                } else {
                    Some(((if r > row { r - 1 } else { r }, c), v))
                }
            })
            .collect();
    }
    pub fn set_col_name(&mut self, col: usize, name: impl Into<String>) {
        if col < self.col_count() {
            self.col_name[col] = name.into();
        }
    }
    pub fn col_name(&self, col: usize) -> Option<&str> {
        self.col_name.get(col).map(String::as_str)
    }
    pub fn col_by_name(&self, name: &str) -> Option<usize> {
        self.col_name.iter().position(|n| n == name)
    }
    pub fn set_row_name(&mut self, row: usize, name: impl Into<String>) {
        if row < self.row_count() {
            self.row_name[row] = name.into();
        }
    }
    pub fn row_name(&self, row: usize) -> Option<&str> {
        self.row_name.get(row).map(String::as_str)
    }
    pub fn row_by_name(&self, name: &str) -> Option<usize> {
        self.row_name.iter().position(|n| n == name)
    }
    pub fn set_coeff(&mut self, row: usize, col: usize, value: f64) {
        if value == 0.0 {
            self.coeffs.remove(&(row, col));
        } else {
            self.coeffs.insert((row, col), value);
        }
    }
    pub fn coeff(&self, row: usize, col: usize) -> f64 {
        self.coeffs.get(&(row, col)).copied().unwrap_or(0.0)
    }
    pub fn row_coeffs(&self, row: usize) -> Vec<(usize, f64)> {
        let mut out: Vec<_> = self
            .coeffs
            .iter()
            .filter(|((r, _), _)| *r == row)
            .map(|((_, c), &v)| (*c, v))
            .collect();
        out.sort_unstable_by_key(|&(c, _)| c);
        out
    }
    pub fn set_col_lower_bound(&mut self, col: usize, value: f64) {
        if col < self.col_count() {
            self.col_lower[col] = value;
        }
    }
    pub fn col_lower_bound(&self, col: usize) -> f64 {
        self.col_lower.get(col).copied().unwrap_or(0.0)
    }
    pub fn set_col_upper_bound(&mut self, col: usize, value: f64) {
        if col < self.col_count() {
            self.col_upper[col] = value;
        }
    }
    pub fn col_upper_bound(&self, col: usize) -> f64 {
        self.col_upper.get(col).copied().unwrap_or(INF)
    }
    pub fn set_row_bounds(&mut self, row: usize, lower: f64, upper: f64) {
        if row < self.row_count() {
            self.row_lower[row] = lower;
            self.row_upper[row] = upper;
        }
    }
    pub fn row_lower_bound(&self, row: usize) -> f64 {
        self.row_lower.get(row).copied().unwrap_or(-INF)
    }
    pub fn row_upper_bound(&self, row: usize) -> f64 {
        self.row_upper.get(row).copied().unwrap_or(INF)
    }
    pub fn set_obj_coeff(&mut self, col: usize, value: f64) {
        if col < self.col_count() {
            self.col_obj[col] = value;
        }
    }
    pub fn obj_coeff(&self, col: usize) -> f64 {
        self.col_obj.get(col).copied().unwrap_or(0.0)
    }
    pub fn set_sense(&mut self, sense: Sense) {
        self.sense = sense;
    }
    pub fn sense(&self) -> Sense {
        self.sense
    }
    pub fn set_col_type(&mut self, col: usize, ty: VarType) {
        if col < self.col_count() {
            self.col_type[col] = ty;
            if ty == VarType::Binary {
                self.col_lower[col] = self.col_lower[col].max(0.0);
                self.col_upper[col] = self.col_upper[col].min(1.0);
            }
        }
    }
    pub fn col_type(&self, col: usize) -> VarType {
        self.col_type.get(col).copied().unwrap_or(VarType::Continuous)
    }
    pub fn set_message_level(&mut self, level: MessageLevel) {
        self.message_level = level;
    }
    pub fn message_level(&self) -> MessageLevel {
        self.message_level
    }
    pub fn clear(&mut self) {
        *self = Self::new();
    }
    /// MPS/LP serialisation (compact form).
    pub fn write(&self, format: &str) -> Result<String, String> {
        match format.to_ascii_uppercase().as_str() {
            "MPS" | "LP" => {
                let mut s = format!(
                    "{} objective over {} cols, {} rows\n",
                    match self.sense {
                        Sense::Min => "Minimize",
                        Sense::Max => "Maximize",
                    },
                    self.col_count(),
                    self.row_count()
                );
                for r in 0..self.row_count() {
                    s.push_str(&format!(
                        "{}: {:?} in [{}, {}]\n",
                        self.row_name[r],
                        self.row_coeffs(r),
                        self.row_lower[r],
                        self.row_upper[r]
                    ));
                }
                Ok(s)
            }
            other => Err(format!("unsupported format: {other}")),
        }
    }
}

/// Two-phase simplex. Returns status, primal solution, objective value.
fn solve_lp(model: &CplexBase) -> (ProblemType, Vec<f64>, f64) {
    let ncols = model.col_count();
    // Map each column to non-negative y variables: x = offset + sum a*y.
    let mut offset = vec![0.0; ncols];
    let mut y_of_col: Vec<Vec<(usize, f64)>> = vec![Vec::new(); ncols];
    let mut y_upper: Vec<Option<f64>> = Vec::new();
    for c in 0..ncols {
        let (lb, ub) = (model.col_lower[c], model.col_upper[c]);
        if lb > ub {
            return (ProblemType::Infeasible, vec![0.0; ncols], 0.0);
        }
        if lb.is_finite() {
            offset[c] = lb;
            y_of_col[c].push((y_upper.len(), 1.0));
            y_upper.push(if ub.is_finite() { Some(ub - lb) } else { None });
        } else if ub.is_finite() {
            offset[c] = ub;
            y_of_col[c].push((y_upper.len(), -1.0));
            y_upper.push(None);
        } else {
            y_of_col[c].push((y_upper.len(), 1.0));
            y_upper.push(None);
            y_of_col[c].push((y_upper.len(), -1.0));
            y_upper.push(None);
        }
    }
    let ny = y_upper.len();
    // Inequality rows over y: coeffs <= rhs.
    let mut rows: Vec<(Vec<f64>, f64)> = Vec::new();
    for r in 0..model.row_count() {
        let mut coeffs = vec![0.0; ny];
        let mut constant = 0.0;
        for (c, v) in model.row_coeffs(r) {
            constant += v * offset[c];
            for &(y, a) in &y_of_col[c] {
                coeffs[y] += v * a;
            }
        }
        if model.row_upper[r].is_finite() {
            rows.push((coeffs.clone(), model.row_upper[r] - constant));
        }
        if model.row_lower[r].is_finite() {
            rows.push((
                coeffs.iter().map(|v| -v).collect(),
                constant - model.row_lower[r],
            ));
        }
    }
    for (y, ub) in y_upper.iter().enumerate() {
        if let Some(ub) = ub {
            let mut coeffs = vec![0.0; ny];
            coeffs[y] = 1.0;
            rows.push((coeffs, *ub));
        }
    }
    // Objective in minimisation form.
    let sign = match model.sense {
        Sense::Min => 1.0,
        Sense::Max => -1.0,
    };
    let mut cost_y = vec![0.0; ny];
    let mut obj_const = 0.0;
    for c in 0..ncols {
        obj_const += model.col_obj[c] * offset[c];
        for &(y, a) in &y_of_col[c] {
            cost_y[y] += sign * model.col_obj[c] * a;
        }
    }
    // Standard form with slack/surplus/artificial variables.
    let m = rows.len();
    let mut is_artificial: Vec<bool> = vec![false; ny];
    let mut basis: Vec<usize> = Vec::with_capacity(m);
    let mut tableau: Vec<Vec<f64>> = Vec::with_capacity(m);
    for (coeffs, rhs) in &rows {
        let flip = *rhs < 0.0;
        let mut row: Vec<f64> = coeffs
            .iter()
            .map(|v| if flip { -v } else { *v })
            .collect();
        row.resize(ny, 0.0);
        tableau.push(row);
        let _ = flip;
    }
    // Append slack/surplus/artificial columns row by row.
    let mut rhs_vec: Vec<f64> = rows.iter().map(|(_, b)| b.abs()).collect();
    for i in 0..m {
        let flip = rows[i].1 < 0.0;
        for row in tableau.iter_mut() {
            row.push(0.0);
        }
        is_artificial.push(false);
        let slack_col = tableau[0].len() - 1;
        tableau[i][slack_col] = if flip { -1.0 } else { 1.0 };
        if flip {
            for row in tableau.iter_mut() {
                row.push(0.0);
            }
            is_artificial.push(true);
            let art_col = tableau[0].len() - 1;
            tableau[i][art_col] = 1.0;
            basis.push(art_col);
        } else {
            basis.push(slack_col);
        }
    }
    let nvars = if m > 0 { tableau[0].len() } else { ny };
    if m == 0 {
        // No constraints: unbounded iff some cost can decrease forever.
        if cost_y.iter().any(|&c| c < -EPS) {
            return (ProblemType::Unbounded, offset, obj_const);
        }
        return (ProblemType::Optimal, offset, obj_const);
    }
    fn pivot(tableau: &mut [Vec<f64>], rhs: &mut [f64], basis: &mut [usize], r: usize, c: usize) {
        let piv = tableau[r][c];
        for v in tableau[r].iter_mut() {
            *v /= piv;
        }
        rhs[r] /= piv;
        for i in 0..tableau.len() {
            if i != r && tableau[i][c].abs() > EPS {
                let factor = tableau[i][c];
                for j in 0..tableau[i].len() {
                    let sub = factor * tableau[r][j];
                    tableau[i][j] -= sub;
                }
                rhs[i] -= factor * rhs[r];
            }
        }
        basis[r] = c;
    }
    fn run_phase(
        tableau: &mut [Vec<f64>],
        rhs: &mut [f64],
        basis: &mut [usize],
        cost: &[f64],
    ) -> ProblemType {
        loop {
            // Entering: smallest index with negative reduced cost.
            let mut entering = None;
            for j in 0..cost.len() {
                if basis.contains(&j) {
                    continue;
                }
                let rc = cost[j]
                    - basis
                        .iter()
                        .enumerate()
                        .map(|(i, &b)| cost[b] * tableau[i][j])
                        .sum::<f64>();
                if rc < -1e-9 {
                    entering = Some(j);
                    break;
                }
            }
            let Some(enter) = entering else {
                return ProblemType::Optimal;
            };
            // Leaving: minimum ratio, tie by smallest basis variable.
            let mut leaving: Option<usize> = None;
            let mut best_ratio = f64::INFINITY;
            for i in 0..tableau.len() {
                if tableau[i][enter] > EPS {
                    let ratio = rhs[i] / tableau[i][enter];
                    if ratio < best_ratio - EPS
                        || ((ratio - best_ratio).abs() <= EPS
                            && leaving.map(|l| basis[i] < basis[l]).unwrap_or(false))
                    {
                        best_ratio = ratio;
                        leaving = Some(i);
                    }
                }
            }
            let Some(leave) = leaving else {
                return ProblemType::Unbounded;
            };
            pivot(tableau, rhs, basis, leave, enter);
        }
    }
    // Phase 1: minimise sum of artificials.
    if is_artificial.iter().any(|&a| a) {
        let cost1: Vec<f64> = is_artificial
            .iter()
            .map(|&a| if a { 1.0 } else { 0.0 })
            .collect();
        if run_phase(&mut tableau, &mut rhs_vec, &mut basis, &cost1)
            != ProblemType::Optimal
        {
            return (ProblemType::Infeasible, vec![0.0; ncols], 0.0);
        }
        let phase1_obj: f64 = basis
            .iter()
            .enumerate()
            .filter(|(_, &b)| is_artificial[b])
            .map(|(i, _)| rhs_vec[i])
            .sum();
        if phase1_obj > 1e-7 {
            return (ProblemType::Infeasible, vec![0.0; ncols], 0.0);
        }
        // Drive artificials out of the basis, drop redundant rows.
        let mut i = 0;
        while i < tableau.len() {
            if is_artificial[basis[i]] {
                let col = (0..nvars).find(|&j| {
                    !is_artificial[j] && tableau[i][j].abs() > 1e-7
                });
                match col {
                    Some(c) => pivot(&mut tableau, &mut rhs_vec, &mut basis, i, c),
                    None => {
                        tableau.remove(i);
                        rhs_vec.remove(i);
                        basis.remove(i);
                        continue;
                    }
                }
            }
            i += 1;
        }
        // Delete artificial columns and remap the basis.
        let keep: Vec<usize> = (0..nvars).filter(|&j| !is_artificial[j]).collect();
        let mut remap = vec![usize::MAX; nvars];
        for (new, &old) in keep.iter().enumerate() {
            remap[old] = new;
        }
        for row in tableau.iter_mut() {
            *row = keep.iter().map(|&j| row[j]).collect();
        }
        for b in basis.iter_mut() {
            *b = remap[*b];
        }
        let mut cost2 = vec![0.0; keep.len()];
        cost2[..ny].copy_from_slice(&cost_y);
        if run_phase(&mut tableau, &mut rhs_vec, &mut basis, &cost2)
            == ProblemType::Unbounded
        {
            return (ProblemType::Unbounded, vec![0.0; ncols], 0.0);
        }
    } else {
        let mut cost2 = vec![0.0; nvars];
        cost2[..ny].copy_from_slice(&cost_y);
        if run_phase(&mut tableau, &mut rhs_vec, &mut basis, &cost2)
            == ProblemType::Unbounded
        {
            return (ProblemType::Unbounded, vec![0.0; ncols], 0.0);
        }
    }
    let mut y = vec![0.0; ny];
    for (i, &b) in basis.iter().enumerate() {
        if b < ny {
            y[b] = rhs_vec[i];
        }
    }
    let mut x = offset;
    for c in 0..ncols {
        for &(yy, a) in &y_of_col[c] {
            x[c] += a * y[yy];
        }
    }
    let objective: f64 = (0..ncols).map(|c| model.col_obj[c] * x[c]).sum();
    (ProblemType::Optimal, x, objective)
}

#[derive(Clone, Debug, Default)]
pub struct CplexLp {
    pub base: CplexBase,
    primal: Vec<f64>,
    value: f64,
    status: ProblemType,
}
impl CplexLp {
    pub fn new() -> Self {
        Self {
            status: ProblemType::Unknown,
            ..Self::default()
        }
    }
    pub fn solver_name(&self) -> &'static str {
        "CPLEX"
    }
    pub fn clone_solver(&self) -> Self {
        self.clone()
    }
    pub fn new_solver(&self) -> Self {
        Self::new()
    }
    pub fn solve(&mut self) -> ProblemType {
        let (status, x, value) = solve_lp(&self.base);
        self.status = status;
        self.primal = x;
        self.value = value;
        status
    }
    pub fn solve_primal(&mut self) -> ProblemType {
        self.solve()
    }
    pub fn solve_dual(&mut self) -> ProblemType {
        self.solve()
    }
    pub fn solve_barrier(&mut self) -> ProblemType {
        self.solve()
    }
    pub fn primal(&self, col: usize) -> f64 {
        self.primal.get(col).copied().unwrap_or(0.0)
    }
    pub fn primal_value(&self) -> f64 {
        self.value
    }
    pub fn dual(&self, _row: usize) -> f64 {
        0.0 // approximated; see STATUS
    }
    pub fn primal_ray(&self, _col: usize) -> f64 {
        0.0
    }
    pub fn dual_ray(&self, _row: usize) -> f64 {
        0.0
    }
    pub fn col_status(&self, col: usize) -> VarStatus {
        let x = self.primal(col);
        if (x - self.base.col_lower_bound(col)).abs() <= 1e-7 {
            VarStatus::AtLowerBound
        } else if (x - self.base.col_upper_bound(col)).abs() <= 1e-7 {
            VarStatus::AtUpperBound
        } else {
            VarStatus::Basic
        }
    }
    pub fn row_status(&self, _row: usize) -> VarStatus {
        VarStatus::Unknown
    }
    pub fn primal_type(&self) -> ProblemType {
        self.status
    }
    pub fn dual_type(&self) -> ProblemType {
        match self.status {
            ProblemType::Optimal => ProblemType::Optimal,
            ProblemType::Infeasible => ProblemType::Unbounded,
            ProblemType::Unbounded => ProblemType::Infeasible,
            ProblemType::Unknown => ProblemType::Unknown,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CplexMip {
    pub base: CplexBase,
    solution: Vec<f64>,
    value: f64,
    status: ProblemType,
    pub nodes_explored: usize,
}
impl CplexMip {
    pub fn new() -> Self {
        Self {
            status: ProblemType::Unknown,
            ..Self::default()
        }
    }
    pub fn solver_name(&self) -> &'static str {
        "CPLEX"
    }
    pub fn clone_solver(&self) -> Self {
        self.clone()
    }
    pub fn new_solver(&self) -> Self {
        Self::new()
    }
    pub fn sol(&self, col: usize) -> f64 {
        self.solution.get(col).copied().unwrap_or(0.0)
    }
    pub fn sol_value(&self) -> f64 {
        self.value
    }
    pub fn primal_type(&self) -> ProblemType {
        self.status
    }
    /// Branch-and-bound over integer/binary columns.
    pub fn solve(&mut self) -> ProblemType {
        self.nodes_explored = 0;
        let mut best: Option<(f64, Vec<f64>)> = None;
        let mut stack = vec![self.base.clone()];
        while let Some(model) = stack.pop() {
            self.nodes_explored += 1;
            if self.nodes_explored > 100_000 {
                break;
            }
            let (status, x, value) = solve_lp(&model);
            if status != ProblemType::Optimal {
                if status == ProblemType::Unbounded && best.is_none() {
                    // Relaxation unbounded: only report if no incumbent
                    // can be certified; keep searching other nodes.
                    self.status = ProblemType::Unbounded;
                }
                continue;
            }
            if let Some((best_value, _)) = &best {
                let dominated = match model.sense() {
                    Sense::Min => value >= *best_value - EPS,
                    Sense::Max => value <= *best_value + EPS,
                };
                if dominated {
                    continue;
                }
            }
            let fractional = (0..model.col_count()).find(|&c| {
                model.col_type(c) != VarType::Continuous
                    && (x[c] - x[c].round()).abs() > 1e-7
            });
            match fractional {
                None => {
                    best = Some((value, x));
                }
                Some(c) => {
                    let mut down = model.clone();
                    down.set_col_upper_bound(c, x[c].floor());
                    let mut up = model;
                    up.set_col_lower_bound(c, x[c].ceil());
                    stack.push(down);
                    stack.push(up);
                }
            }
        }
        match best {
            Some((value, x)) => {
                self.value = value;
                self.solution = x;
                self.status = ProblemType::Optimal;
            }
            None => {
                if self.status != ProblemType::Unbounded {
                    self.status = ProblemType::Infeasible;
                }
            }
        }
        self.status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lp_maximum() {
        // max x + 2y s.t. x + y <= 4, x <= 3  ->  x=0? y=4 gives 8.
        let mut lp = CplexLp::new();
        let x = lp.base.add_col();
        let y = lp.base.add_col();
        lp.base.set_obj_coeff(x, 1.0);
        lp.base.set_obj_coeff(y, 2.0);
        lp.base.set_sense(Sense::Max);
        lp.base.add_row_with(-INF, &[(x, 1.0), (y, 1.0)], 4.0);
        lp.base.set_col_upper_bound(x, 3.0);
        assert_eq!(lp.solve(), ProblemType::Optimal);
        assert!((lp.primal_value() - 8.0).abs() < 1e-7);
        assert!((lp.primal(y) - 4.0).abs() < 1e-7);
    }
    #[test]
    fn lp_infeasible_and_unbounded() {
        let mut lp = CplexLp::new();
        let x = lp.base.add_col();
        lp.base.set_obj_coeff(x, 1.0);
        lp.base.add_row_with(5.0, &[(x, 1.0)], 3.0);
        assert_eq!(lp.solve(), ProblemType::Infeasible);
        let mut lp = CplexLp::new();
        let x = lp.base.add_col();
        lp.base.set_obj_coeff(x, -1.0);
        assert_eq!(lp.solve(), ProblemType::Unbounded);
    }
    #[test]
    fn mip_branch_and_bound() {
        // max 3x + 2y s.t. 2x + y <= 7, x,y integer >= 0
        // optimum x=3,y=1 -> 11 (LP relaxation 10.5+... x=3.5,y=0 -> 10.5;
        // x=2,y=3 -> 12? 2*2+3=7, 6+6=12. x=3,y=1 -> 11. So 12.)
        let mut mip = CplexMip::new();
        let x = mip.base.add_col();
        let y = mip.base.add_col();
        mip.base.set_col_type(x, VarType::Integer);
        mip.base.set_col_type(y, VarType::Integer);
        mip.base.set_obj_coeff(x, 3.0);
        mip.base.set_obj_coeff(y, 2.0);
        mip.base.set_sense(Sense::Max);
        mip.base.add_row_with(-INF, &[(x, 2.0), (y, 1.0)], 7.0);
        assert_eq!(mip.solve(), ProblemType::Optimal);
        assert!((mip.sol_value() - 12.0).abs() < 1e-7);
        assert!((mip.sol(x) - 2.0).abs() < 1e-7);
        assert!((mip.sol(y) - 3.0).abs() < 1e-7);
    }
}
