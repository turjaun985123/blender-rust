//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/clp.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! ClpLp is LEMON's LpSolver interface backed by COIN-OR Clp. Here the
//! full model surface (cols/rows/bounds/coeffs/names/sense) is owned
//! plain data; solving lives in clp_cc (no external Clp linkage).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/clp.h";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written-partial: COIN-OR ClpSimplex linkage replaced by owned model (solver in clp_cc)";
use std::collections::HashMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense { Min, Max }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Infeasible, Optimal, Unbounded, Undefined }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveExitStatus { Solved, Unsolved }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStatus { Basic, NonBasicLower, NonBasicUpper, Free, Fixed }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLevel { Nothing, Error, Warning, Normal, Verbose }
pub const INF: f64 = f64::INFINITY;
/// LP model: min/max obj.x s.t. row_lo <= A x <= row_hi, col_lo <= x <= col_hi.
#[derive(Debug, Clone, PartialEq)]
pub struct ClpLp {
    pub sense: Sense,
    pub obj: Vec<f64>,
    pub col_lo: Vec<f64>,
    pub col_hi: Vec<f64>,
    pub row_lo: Vec<f64>,
    pub row_hi: Vec<f64>,
    pub coeffs: Vec<Vec<f64>>, // row-major dense
    col_names: Vec<String>,
    row_names: Vec<String>,
    col_names_ref: HashMap<String, usize>,
    row_names_ref: HashMap<String, usize>,
    pub message_level: MessageLevel,
    pub primal: Vec<f64>,
    pub dual: Vec<f64>,
    pub primal_value: f64,
    pub primal_type: ProblemType,
    pub dual_type: ProblemType,
}
impl Default for ClpLp { fn default() -> Self { Self::new() } }
impl ClpLp {
    pub fn new() -> Self {
        Self { sense: Sense::Min, obj: vec![], col_lo: vec![], col_hi: vec![],
               row_lo: vec![], row_hi: vec![], coeffs: vec![],
               col_names: vec![], row_names: vec![],
               col_names_ref: HashMap::new(), row_names_ref: HashMap::new(),
               message_level: MessageLevel::Normal,
               primal: vec![], dual: vec![], primal_value: 0.0,
               primal_type: ProblemType::Undefined, dual_type: ProblemType::Undefined }
    }
    pub fn solver_name(&self) -> &'static str { "Clp" }
    pub fn new_solver(&self) -> Self { Self::new() }
    pub fn clone_solver(&self) -> Self { self.clone() }
    pub fn col_num(&self) -> usize { self.obj.len() }
    pub fn row_num(&self) -> usize { self.row_lo.len() }
    pub fn add_col(&mut self) -> usize {
        self.obj.push(0.0); self.col_lo.push(0.0); self.col_hi.push(INF);
        self.col_names.push(String::new());
        for row in &mut self.coeffs { row.push(0.0); }
        self.col_num() - 1
    }
    pub fn add_row(&mut self) -> usize {
        self.row_lo.push(-INF); self.row_hi.push(INF);
        self.row_names.push(String::new());
        self.coeffs.push(vec![0.0; self.col_num()]);
        self.row_num() - 1
    }
    pub fn add_row_with(&mut self, lo: f64, coeffs: &[(usize, f64)], hi: f64) -> usize {
        let r = self.add_row();
        self.row_lo[r] = lo; self.row_hi[r] = hi;
        for &(c, v) in coeffs { self.coeffs[r][c] = v; }
        r
    }
    pub fn erase_col(&mut self, i: usize) {
        self.obj.remove(i); self.col_lo.remove(i); self.col_hi.remove(i);
        let name = self.col_names.remove(i);
        self.col_names_ref.remove(&name);
        for row in &mut self.coeffs { row.remove(i); }
        self.rebuild_name_refs();
    }
    pub fn erase_row(&mut self, i: usize) {
        self.row_lo.remove(i); self.row_hi.remove(i); self.coeffs.remove(i);
        let name = self.row_names.remove(i);
        self.row_names_ref.remove(&name);
        self.rebuild_name_refs();
    }
    fn rebuild_name_refs(&mut self) {
        self.col_names_ref = self.col_names.iter().enumerate()
            .filter(|(_, n)| !n.is_empty()).map(|(i, n)| (n.clone(), i)).collect();
        self.row_names_ref = self.row_names.iter().enumerate()
            .filter(|(_, n)| !n.is_empty()).map(|(i, n)| (n.clone(), i)).collect();
    }
    pub fn set_col_name(&mut self, col: usize, name: &str) {
        self.col_names[col] = name.to_string(); self.rebuild_name_refs();
    }
    pub fn col_name(&self, col: usize) -> &str { &self.col_names[col] }
    pub fn col_by_name(&self, name: &str) -> Option<usize> { self.col_names_ref.get(name).copied() }
    pub fn set_row_name(&mut self, row: usize, name: &str) {
        self.row_names[row] = name.to_string(); self.rebuild_name_refs();
    }
    pub fn row_name(&self, row: usize) -> &str { &self.row_names[row] }
    pub fn row_by_name(&self, name: &str) -> Option<usize> { self.row_names_ref.get(name).copied() }
    pub fn set_coeff(&mut self, row: usize, col: usize, v: f64) { self.coeffs[row][col] = v; }
    pub fn coeff(&self, row: usize, col: usize) -> f64 { self.coeffs[row][col] }
    pub fn set_row_coeffs(&mut self, row: usize, coeffs: &[(usize, f64)]) {
        for v in &mut self.coeffs[row] { *v = 0.0; }
        for &(c, v) in coeffs { self.coeffs[row][c] = v; }
    }
    pub fn row_coeffs(&self, row: usize) -> Vec<(usize, f64)> {
        self.coeffs[row].iter().enumerate().filter(|(_, v)| **v != 0.0).map(|(c, v)| (c, *v)).collect()
    }
    pub fn set_col_coeffs(&mut self, col: usize, coeffs: &[(usize, f64)]) {
        for row in &mut self.coeffs { row[col] = 0.0; }
        for &(r, v) in coeffs { self.coeffs[r][col] = v; }
    }
    pub fn col_coeffs(&self, col: usize) -> Vec<(usize, f64)> {
        self.coeffs.iter().enumerate().filter(|(_, r)| r[col] != 0.0).map(|(r, row)| (r, row[col])).collect()
    }
    pub fn set_col_lower(&mut self, i: usize, v: f64) { self.col_lo[i] = v; }
    pub fn col_lower(&self, i: usize) -> f64 { self.col_lo[i] }
    pub fn set_col_upper(&mut self, i: usize, v: f64) { self.col_hi[i] = v; }
    pub fn col_upper(&self, i: usize) -> f64 { self.col_hi[i] }
    pub fn set_row_lower(&mut self, i: usize, v: f64) { self.row_lo[i] = v; }
    pub fn row_lower(&self, i: usize) -> f64 { self.row_lo[i] }
    pub fn set_row_upper(&mut self, i: usize, v: f64) { self.row_hi[i] = v; }
    pub fn row_upper(&self, i: usize) -> f64 { self.row_hi[i] }
    pub fn set_obj_coeff(&mut self, i: usize, v: f64) { self.obj[i] = v; }
    pub fn obj_coeff(&self, i: usize) -> f64 { self.obj[i] }
    pub fn set_obj_coeffs(&mut self, coeffs: &[(usize, f64)]) {
        for v in &mut self.obj { *v = 0.0; }
        for &(c, v) in coeffs { self.obj[c] = v; }
    }
    pub fn obj_coeffs(&self) -> Vec<(usize, f64)> {
        self.obj.iter().enumerate().filter(|(_, v)| **v != 0.0).map(|(c, v)| (c, *v)).collect()
    }
    pub fn set_sense(&mut self, s: Sense) { self.sense = s; }
    pub fn sense(&self) -> Sense { self.sense }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn set_message_level(&mut self, l: MessageLevel) { self.message_level = l; }
    pub fn primal(&self, i: usize) -> f64 { self.primal.get(i).copied().unwrap_or(0.0) }
    pub fn dual(&self, i: usize) -> f64 { self.dual.get(i).copied().unwrap_or(0.0) }
    pub fn primal_value(&self) -> f64 { self.primal_value }
    /// Activity of row r at current primal solution.
    pub fn row_activity(&self, r: usize) -> f64 {
        self.coeffs[r].iter().zip(&self.primal).map(|(a, x)| a * x).sum()
    }
    pub fn col_status(&self, i: usize) -> VarStatus {
        let x = self.primal(i);
        if (self.col_hi[i] - self.col_lo[i]).abs() < 1e-9 { VarStatus::Fixed }
        else if (x - self.col_lo[i]).abs() < 1e-7 { VarStatus::NonBasicLower }
        else if (x - self.col_hi[i]).abs() < 1e-7 { VarStatus::NonBasicUpper }
        else { VarStatus::Basic }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_surface() {
        let mut lp = ClpLp::new();
        let x = lp.add_col(); let y = lp.add_col();
        lp.set_col_name(x, "x"); lp.set_col_name(y, "y");
        assert_eq!(lp.col_by_name("y"), Some(y));
        let r = lp.add_row_with(0.0, &[(x, 1.0), (y, 2.0)], 10.0);
        lp.set_row_name(r, "cap");
        assert_eq!(lp.row_by_name("cap"), Some(r));
        assert_eq!(lp.coeff(r, y), 2.0);
        assert_eq!(lp.row_coeffs(r).len(), 2);
        lp.set_obj_coeffs(&[(x, 3.0), (y, 1.0)]);
        lp.erase_col(x);
        assert_eq!(lp.col_num(), 1);
        assert_eq!(lp.col_by_name("y"), Some(0));
    }
}
