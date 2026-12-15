//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/cbc.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! CbcMip is LEMON's MipSolver backed by COIN-OR Cbc. Model surface is
//! owned plain data here (incl. integrality); solving in cbc_cc.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/cbc.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: COIN-OR CbcModel/OsiSolverInterface linkage replaced by owned model (solver in cbc_cc)";
use std::collections::HashMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense { Min, Max }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Infeasible, Optimal, Unbounded, Undefined }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColType { Continuous, Integer }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLevel { Nothing, Error, Warning, Normal, Verbose }
pub const INF: f64 = f64::INFINITY;
#[derive(Debug, Clone, PartialEq)]
pub struct CbcMip {
    pub sense: Sense,
    pub obj: Vec<f64>,
    pub col_lo: Vec<f64>,
    pub col_hi: Vec<f64>,
    pub col_type: Vec<ColType>,
    pub row_lo: Vec<f64>,
    pub row_hi: Vec<f64>,
    pub coeffs: Vec<Vec<f64>>,
    col_names: Vec<String>,
    row_names: Vec<String>,
    pub message_level: MessageLevel,
    /// CBC-style controls.
    pub time_limit_secs: f64,
    pub node_limit: i64,
    pub gap_tolerance: f64,
    pub primal: Vec<f64>,
    pub primal_value: f64,
    pub primal_type: ProblemType,
    pub nodes_explored: i64,
}
impl Default for CbcMip { fn default() -> Self { Self::new() } }
impl CbcMip {
    pub fn new() -> Self {
        Self { sense: Sense::Min, obj: vec![], col_lo: vec![], col_hi: vec![], col_type: vec![],
               row_lo: vec![], row_hi: vec![], coeffs: vec![], col_names: vec![], row_names: vec![],
               message_level: MessageLevel::Normal, time_limit_secs: INF, node_limit: i64::MAX,
               gap_tolerance: 0.0, primal: vec![], primal_value: 0.0,
               primal_type: ProblemType::Undefined, nodes_explored: 0 }
    }
    pub fn solver_name(&self) -> &'static str { "Cbc" }
    pub fn new_solver(&self) -> Self { Self::new() }
    pub fn clone_solver(&self) -> Self { self.clone() }
    pub fn col_num(&self) -> usize { self.obj.len() }
    pub fn row_num(&self) -> usize { self.row_lo.len() }
    pub fn add_col(&mut self) -> usize {
        self.obj.push(0.0); self.col_lo.push(0.0); self.col_hi.push(INF);
        self.col_type.push(ColType::Continuous); self.col_names.push(String::new());
        for row in &mut self.coeffs { row.push(0.0); }
        self.col_num() - 1
    }
    pub fn add_row(&mut self) -> usize {
        self.row_lo.push(-INF); self.row_hi.push(INF); self.row_names.push(String::new());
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
        self.col_type.remove(i); self.col_names.remove(i);
        for row in &mut self.coeffs { row.remove(i); }
    }
    pub fn erase_row(&mut self, i: usize) {
        self.row_lo.remove(i); self.row_hi.remove(i);
        self.coeffs.remove(i); self.row_names.remove(i);
    }
    pub fn set_col_name(&mut self, c: usize, n: &str) { self.col_names[c] = n.to_string(); }
    pub fn col_name(&self, c: usize) -> &str { &self.col_names[c] }
    pub fn col_by_name(&self, n: &str) -> Option<usize> { self.col_names.iter().position(|x| x == n) }
    pub fn set_row_name(&mut self, r: usize, n: &str) { self.row_names[r] = n.to_string(); }
    pub fn row_name(&self, r: usize) -> &str { &self.row_names[r] }
    pub fn row_by_name(&self, n: &str) -> Option<usize> { self.row_names.iter().position(|x| x == n) }
    pub fn set_coeff(&mut self, r: usize, c: usize, v: f64) { self.coeffs[r][c] = v; }
    pub fn coeff(&self, r: usize, c: usize) -> f64 { self.coeffs[r][c] }
    pub fn set_row_coeffs(&mut self, r: usize, coeffs: &[(usize, f64)]) {
        for v in &mut self.coeffs[r] { *v = 0.0; }
        for &(c, v) in coeffs { self.coeffs[r][c] = v; }
    }
    pub fn row_coeffs(&self, r: usize) -> Vec<(usize, f64)> {
        self.coeffs[r].iter().enumerate().filter(|(_, v)| **v != 0.0).map(|(c, v)| (c, *v)).collect()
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
    pub fn set_sense(&mut self, s: Sense) { self.sense = s; }
    pub fn sense(&self) -> Sense { self.sense }
    pub fn set_col_type(&mut self, i: usize, t: ColType) { self.col_type[i] = t; }
    pub fn col_type(&self, i: usize) -> ColType { self.col_type[i] }
    pub fn integer_cols(&self) -> Vec<usize> {
        (0..self.col_num()).filter(|&i| self.col_type[i] == ColType::Integer).collect()
    }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn set_message_level(&mut self, l: MessageLevel) { self.message_level = l; }
    pub fn primal(&self, i: usize) -> f64 { self.primal.get(i).copied().unwrap_or(0.0) }
    pub fn primal_value(&self) -> f64 { self.primal_value }
    /// Name->index maps as in original (_col_names_ref/_row_names_ref).
    pub fn col_names_ref(&self) -> HashMap<String, usize> {
        self.col_names.iter().enumerate().filter(|(_, n)| !n.is_empty())
            .map(|(i, n)| (n.clone(), i)).collect()
    }
    pub fn row_names_ref(&self) -> HashMap<String, usize> {
        self.row_names.iter().enumerate().filter(|(_, n)| !n.is_empty())
            .map(|(i, n)| (n.clone(), i)).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mip_model() {
        let mut m = CbcMip::new();
        let x = m.add_col(); let y = m.add_col();
        m.set_col_type(x, ColType::Integer);
        m.set_col_name(x, "x");
        assert_eq!(m.col_by_name("x"), Some(x));
        assert_eq!(m.integer_cols(), vec![x]);
        let r = m.add_row_with(1.0, &[(x, 1.0), (y, 1.0)], INF);
        assert_eq!(m.coeff(r, y), 1.0);
        m.erase_row(r);
        assert_eq!(m.row_num(), 0);
    }
}
