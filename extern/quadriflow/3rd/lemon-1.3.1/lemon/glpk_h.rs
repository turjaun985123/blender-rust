//! GLPK LP/MIP solver interface: problem model, bounds, coefficients, names, sense and message level.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) file `glpk.h`. Self-contained; no GLPK C library is
//! linked (see STATUS).

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/glpk.h";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: GLPK C library binding (glp_* calls) and solver execution, which live in the glpk_cc port; this file carries the model layer and solver facade types";


/// Optimisation sense (LEMON `LpBase::Sense`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sense { Min, Max }
/// Column type for MIP (LEMON `MipSolver::ColType`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColType { Continuous, Integer }
/// Problem status after a solve (LEMON `ProblemType`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProblemType { Optimal, Infeasible, Unbounded, Undefined }
/// Variable/row status at the optimum (LEMON `VarStatus`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VarStatus { Basic, AtLowerBound, AtUpperBound, Free, Fixed }
/// Solver verbosity (LEMON message level 0..=3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageLevel { Quiet, Error, Warning, Normal, Verbose }

#[derive(Clone, Debug)]
struct Column {
    name: String, lower: f64, upper: f64, obj: f64, col_type: ColType,
}
#[derive(Clone, Debug)]
struct Row {
    name: String, lower: f64, upper: f64,
    /// Sparse coefficients: (column index, value).
    coeffs: Vec<(usize, f64)>,
}

/// The shared problem storage behind `GlpkLp`/`GlpkMip`
/// (LEMON `GlpkBase` over `LpBase`): columns, rows, sparse
/// matrix, bounds, objective and names, with index-stable
/// erase semantics (later indices shift down, as in GLPK).
#[derive(Clone, Debug)]
pub struct GlpkBase {
    sense: Sense,
    cols: Vec<Column>,
    rows: Vec<Row>,
    message_level: MessageLevel,
}
impl Default for GlpkBase {
    fn default() -> Self {
        Self { sense: Sense::Min, cols: Vec::new(), rows: Vec::new(),
               message_level: MessageLevel::Normal }
    }
}
impl GlpkBase {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { self.cols.clear(); self.rows.clear(); }
    pub fn col_num(&self) -> usize { self.cols.len() }
    pub fn row_num(&self) -> usize { self.rows.len() }
    pub fn sense(&self) -> Sense { self.sense }
    pub fn set_sense(&mut self, sense: Sense) { self.sense = sense; }
    pub fn message_level(&self) -> MessageLevel { self.message_level }
    pub fn set_message_level(&mut self, level: MessageLevel) { self.message_level = level; }

    /// Append a column; returns its index. Bounds may be infinite.
    pub fn add_col(&mut self, lower: f64, upper: f64, obj: f64) -> usize {
        self.cols.push(Column { name: String::new(), lower, upper, obj,
                                col_type: ColType::Continuous });
        self.cols.len() - 1
    }
    /// Append a row `lower <= sum(coeffs) <= upper`; returns index.
    pub fn add_row(&mut self, lower: f64, upper: f64, coeffs: &[(usize, f64)]) -> usize {
        self.rows.push(Row { name: String::new(), lower, upper,
                             coeffs: coeffs.to_vec() });
        self.rows.len() - 1
    }
    pub fn erase_col(&mut self, col: usize) {
        if col >= self.cols.len() { return; }
        self.cols.remove(col);
        for row in &mut self.rows {
            row.coeffs.retain(|&(c, _)| c != col);
            for coeff in &mut row.coeffs {
                if coeff.0 > col { coeff.0 -= 1; }
            }
        }
    }
    pub fn erase_row(&mut self, row: usize) {
        if row < self.rows.len() { self.rows.remove(row); }
    }
    pub fn col_name(&self, col: usize) -> Option<&str> {
        self.cols.get(col).map(|c| c.name.as_str())
    }
    pub fn set_col_name(&mut self, col: usize, name: &str) {
        if let Some(c) = self.cols.get_mut(col) { c.name = name.to_string(); }
    }
    pub fn col_by_name(&self, name: &str) -> Option<usize> {
        self.cols.iter().position(|c| c.name == name && !name.is_empty())
    }
    pub fn row_name(&self, row: usize) -> Option<&str> {
        self.rows.get(row).map(|r| r.name.as_str())
    }
    pub fn set_row_name(&mut self, row: usize, name: &str) {
        if let Some(r) = self.rows.get_mut(row) { r.name = name.to_string(); }
    }
    pub fn row_by_name(&self, name: &str) -> Option<usize> {
        self.rows.iter().position(|r| r.name == name && !name.is_empty())
    }
    pub fn set_coeff(&mut self, row: usize, col: usize, value: f64) {
        if row >= self.rows.len() || col >= self.cols.len() { return; }
        let coeffs = &mut self.rows[row].coeffs;
        match coeffs.iter_mut().find(|(c, _)| *c == col) {
            Some(entry) => entry.1 = value,
            None => coeffs.push((col, value)),
        }
        coeffs.retain(|&(_, v)| v != 0.0);
    }
    pub fn coeff(&self, row: usize, col: usize) -> f64 {
        self.rows.get(row)
            .and_then(|r| r.coeffs.iter().find(|(c, _)| *c == col))
            .map(|&(_, v)| v).unwrap_or(0.0)
    }
    pub fn row_coeffs(&self, row: usize) -> &[(usize, f64)] {
        self.rows.get(row).map(|r| r.coeffs.as_slice()).unwrap_or(&[])
    }
    pub fn set_row_coeffs(&mut self, row: usize, coeffs: &[(usize, f64)]) {
        if let Some(r) = self.rows.get_mut(row) { r.coeffs = coeffs.to_vec(); }
    }
    pub fn col_coeffs(&self, col: usize) -> Vec<(usize, f64)> {
        self.rows.iter().enumerate()
            .filter_map(|(r, row)| row.coeffs.iter()
                .find(|(c, _)| *c == col).map(|&(_, v)| (r, v)))
            .collect()
    }
    pub fn set_col_coeffs(&mut self, col: usize, coeffs: &[(usize, f64)]) {
        for row in &mut self.rows { row.coeffs.retain(|&(c, _)| c != col); }
        for &(r, v) in coeffs { self.set_coeff(r, col, v); }
    }
    pub fn col_lower_bound(&self, col: usize) -> f64 {
        self.cols.get(col).map(|c| c.lower).unwrap_or(f64::NEG_INFINITY)
    }
    pub fn col_upper_bound(&self, col: usize) -> f64 {
        self.cols.get(col).map(|c| c.upper).unwrap_or(f64::INFINITY)
    }
    pub fn set_col_lower_bound(&mut self, col: usize, v: f64) {
        if let Some(c) = self.cols.get_mut(col) { c.lower = v; }
    }
    pub fn set_col_upper_bound(&mut self, col: usize, v: f64) {
        if let Some(c) = self.cols.get_mut(col) { c.upper = v; }
    }
    pub fn row_lower_bound(&self, row: usize) -> f64 {
        self.rows.get(row).map(|r| r.lower).unwrap_or(f64::NEG_INFINITY)
    }
    pub fn row_upper_bound(&self, row: usize) -> f64 {
        self.rows.get(row).map(|r| r.upper).unwrap_or(f64::INFINITY)
    }
    pub fn set_row_lower_bound(&mut self, row: usize, v: f64) {
        if let Some(r) = self.rows.get_mut(row) { r.lower = v; }
    }
    pub fn set_row_upper_bound(&mut self, row: usize, v: f64) {
        if let Some(r) = self.rows.get_mut(row) { r.upper = v; }
    }
    pub fn obj_coeff(&self, col: usize) -> f64 {
        self.cols.get(col).map(|c| c.obj).unwrap_or(0.0)
    }
    pub fn set_obj_coeff(&mut self, col: usize, v: f64) {
        if let Some(c) = self.cols.get_mut(col) { c.obj = v; }
    }
    pub fn obj_coeffs(&self) -> Vec<f64> { self.cols.iter().map(|c| c.obj).collect() }
    pub fn set_obj_coeffs(&mut self, coeffs: &[f64]) {
        for (c, &v) in self.cols.iter_mut().zip(coeffs) { c.obj = v; }
    }
    pub fn col_type(&self, col: usize) -> ColType {
        self.cols.get(col).map(|c| c.col_type).unwrap_or(ColType::Continuous)
    }
    pub fn set_col_type(&mut self, col: usize, t: ColType) {
        if let Some(c) = self.cols.get_mut(col) { c.col_type = t; }
    }
    /// MPS-style text dump of the model (LEMON `_write` analogue;
    /// GLPK's own MPS/LP writers are part of the unported binding).
    pub fn write(&self) -> String {
        let mut out = String::from("NAME          LEMON-GLPK
ROWS
");
        for (i, row) in self.rows.iter().enumerate() {
            let kind = if row.lower == row.upper { "E" }
                else if row.upper.is_finite() { "L" } else { "G" };
            out.push_str(&format!(" {kind}  R{i}
"));
        }
        out.push_str("COLUMNS
");
        for (j, col) in self.cols.iter().enumerate() {
            out.push_str(&format!("    C{j}  OBJ  {}\n", col.obj));
            for (i, row) in self.rows.iter().enumerate() {
                let v = row.coeffs.iter().find(|(c, _)| *c == j).map(|&(_, v)| v);
                if let Some(v) = v { out.push_str(&format!("    C{j}  R{i}  {v}\n")); }
            }
        }
        out.push_str("RHS
");
        for (i, row) in self.rows.iter().enumerate() {
            let rhs = if row.upper.is_finite() { row.upper } else { row.lower };
            out.push_str(&format!("    RHS  R{i}  {rhs}\n"));
        }
        out.push_str("BOUNDS
");
        for (j, col) in self.cols.iter().enumerate() {
            if col.lower.is_finite() {
                out.push_str(&format!(" LO BND  C{j}  {}\n", col.lower));
            }
            if col.upper.is_finite() {
                out.push_str(&format!(" UP BND  C{j}  {}\n", col.upper));
            }
        }
        out.push_str("ENDATA
");
        out
    }
}

/// LP solver facade (LEMON `GlpkLp`). Model editing delegates to
/// the embedded `GlpkBase`; actual solving is the backend in the
/// `glpk_cc` port, so `solve` reports `Undefined` here.
#[derive(Clone, Debug, Default)]
pub struct GlpkLp { base: GlpkBase, presolver: bool }
impl GlpkLp {
    pub fn new() -> Self { Self::default() }
    pub fn base(&self) -> &GlpkBase { &self.base }
    pub fn base_mut(&mut self) -> &mut GlpkBase { &mut self.base }
    pub fn solver_name(&self) -> &str { "GLPK" }
    pub fn presolver(&self) -> bool { self.presolver }
    pub fn set_presolver(&mut self, on: bool) { self.presolver = on; }
    pub fn solve(&mut self) -> ProblemType { ProblemType::Undefined }
    pub fn solve_primal(&mut self) -> ProblemType { self.solve() }
    pub fn solve_dual(&mut self) -> ProblemType { self.solve() }
}

/// MIP solver facade (LEMON `GlpkMip`); see `GlpkLp`.
#[derive(Clone, Debug, Default)]
pub struct GlpkMip { base: GlpkBase }
impl GlpkMip {
    pub fn new() -> Self { Self::default() }
    pub fn base(&self) -> &GlpkBase { &self.base }
    pub fn base_mut(&mut self) -> &mut GlpkBase { &mut self.base }
    pub fn solver_name(&self) -> &str { "GLPK" }
    pub fn solve(&mut self) -> ProblemType { ProblemType::Undefined }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_editing_round_trip() {
        let mut lp = GlpkLp::new();
        let b = lp.base_mut();
        let x = b.add_col(0.0, 10.0, 1.0);
        let y = b.add_col(0.0, f64::INFINITY, 2.0);
        b.set_col_name(x, "x");
        let r = b.add_row(f64::NEG_INFINITY, 5.0, &[(x, 1.0), (y, 1.0)]);
        assert_eq!(b.col_by_name("x"), Some(x));
        assert_eq!(b.coeff(r, y), 1.0);
        b.set_coeff(r, y, 3.0);
        assert_eq!(b.col_coeffs(y), vec![(r, 3.0)]);
        b.erase_col(x);
        assert_eq!(b.col_num(), 1);
        assert_eq!(b.coeff(r, 0), 3.0); // y shifted into slot 0
        assert!(b.write().contains("ENDATA"));
    }
}
