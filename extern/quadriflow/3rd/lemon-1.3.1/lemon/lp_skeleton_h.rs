//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_skeleton.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! A skeleton/template for implementing LP/MIP solver interfaces:
//! `SkeletonSolverBase` holds only column/row counters (starting at -1,
//! pre-incremented on add, reset to 0 by clear) and every other hook is
//! a no-op returning 0 / -1 / `Min` as in the original `.cc`.
//! `LpSkeleton`/`MipSkeleton` report `Solved`, zero values, `Undefined`
//! problem type and `Basic` status. Real backends replace these hooks.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_skeleton.h";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written";

pub type Value = f64;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SolveExitStatus { Solved = 0, Unsolved = 1 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Sense { Min, Max }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLevel { Nothing, Error, Warning, Normal, Verbose }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Undefined = 0, Infeasible = 1, Feasible = 2, Optimal = 3, Unbounded = 4 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStatus { Basic, Free, Lower, Upper, Fixed }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ColTypes { Real = 0, Integer = 1 }

/// `SkeletonSolverBase`: counters plus no-op solver hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkeletonSolverBase { col_num: i32, row_num: i32 }
impl Default for SkeletonSolverBase { fn default() -> Self { Self::new() } }
impl SkeletonSolverBase {
    pub fn new() -> Self { Self { col_num: -1, row_num: -1 } }
    pub fn col_num(&self) -> i32 { self.col_num }
    pub fn row_num(&self) -> i32 { self.row_num }
    pub fn add_col(&mut self) -> i32 { self.col_num += 1; self.col_num }
    pub fn add_row(&mut self) -> i32 { self.row_num += 1; self.row_num }
    /// Bounded-row overload: bounds/coefficients are ignored, as upstream.
    pub fn add_row_bounded(&mut self, _l: Value, _coeffs: &[(i32, Value)], _u: Value) -> i32 {
        self.add_row()
    }
    pub fn erase_col(&mut self, _i: i32) {}
    pub fn erase_row(&mut self, _i: i32) {}
    pub fn col_name(&self, _col: i32) -> String { String::new() }
    pub fn set_col_name(&mut self, _col: i32, _name: &str) {}
    pub fn col_by_name(&self, _name: &str) -> i32 { -1 }
    pub fn row_name(&self, _row: i32) -> String { String::new() }
    pub fn set_row_name(&mut self, _row: i32, _name: &str) {}
    pub fn row_by_name(&self, _name: &str) -> i32 { -1 }
    pub fn set_row_coeffs(&mut self, _i: i32, _coeffs: &[(i32, Value)]) {}
    pub fn row_coeffs(&self, _i: i32) -> Vec<(i32, Value)> { Vec::new() }
    pub fn set_col_coeffs(&mut self, _i: i32, _coeffs: &[(i32, Value)]) {}
    pub fn col_coeffs(&self, _i: i32) -> Vec<(i32, Value)> { Vec::new() }
    pub fn set_coeff(&mut self, _row: i32, _col: i32, _value: Value) {}
    pub fn coeff(&self, _row: i32, _col: i32) -> Value { 0.0 }
    pub fn set_col_lower_bound(&mut self, _i: i32, _v: Value) {}
    pub fn col_lower_bound(&self, _i: i32) -> Value { 0.0 }
    pub fn set_col_upper_bound(&mut self, _i: i32, _v: Value) {}
    pub fn col_upper_bound(&self, _i: i32) -> Value { 0.0 }
    pub fn set_row_lower_bound(&mut self, _i: i32, _v: Value) {}
    pub fn row_lower_bound(&self, _i: i32) -> Value { 0.0 }
    pub fn set_row_upper_bound(&mut self, _i: i32, _v: Value) {}
    pub fn row_upper_bound(&self, _i: i32) -> Value { 0.0 }
    pub fn set_obj_coeffs(&mut self, _coeffs: &[(i32, Value)]) {}
    pub fn obj_coeffs(&self) -> Vec<(i32, Value)> { Vec::new() }
    pub fn set_obj_coeff(&mut self, _i: i32, _v: Value) {}
    pub fn obj_coeff(&self, _i: i32) -> Value { 0.0 }
    pub fn set_sense(&mut self, _sense: Sense) {}
    pub fn sense(&self) -> Sense { Sense::Min }
    pub fn clear(&mut self) { self.row_num = 0; self.col_num = 0; }
    pub fn set_message_level(&mut self, _level: MessageLevel) {}
    pub fn write(&self, _file: &str, _format: &str) {}
}

/// `LpSkeleton`: LP skeleton solver (all results are the dummy values).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LpSkeleton { pub base: SkeletonSolverBase }
impl LpSkeleton {
    pub fn new() -> Self { Self::default() }
    pub fn solve(&mut self) -> SolveExitStatus { SolveExitStatus::Solved }
    pub fn primal(&self, _i: i32) -> Value { 0.0 }
    pub fn dual(&self, _i: i32) -> Value { 0.0 }
    pub fn primal_value(&self) -> Value { 0.0 }
    pub fn primal_ray(&self, _i: i32) -> Value { 0.0 }
    pub fn dual_ray(&self, _i: i32) -> Value { 0.0 }
    pub fn primal_type(&self) -> ProblemType { ProblemType::Undefined }
    pub fn dual_type(&self) -> ProblemType { ProblemType::Undefined }
    pub fn col_status(&self, _i: i32) -> VarStatus { VarStatus::Basic }
    pub fn row_status(&self, _i: i32) -> VarStatus { VarStatus::Basic }
    /// Upstream returns a null pointer; Rust returns `None`.
    pub fn new_solver(&self) -> Option<LpSkeleton> { None }
    pub fn clone_solver(&self) -> Option<LpSkeleton> { None }
    pub fn solver_name(&self) -> &'static str { "LpSkeleton" }
}

/// `MipSkeleton`: MIP skeleton solver.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MipSkeleton { pub base: SkeletonSolverBase }
impl MipSkeleton {
    pub fn new() -> Self { Self::default() }
    pub fn solve(&mut self) -> SolveExitStatus { SolveExitStatus::Solved }
    pub fn sol(&self, _i: i32) -> Value { 0.0 }
    pub fn sol_value(&self) -> Value { 0.0 }
    pub fn problem_type(&self) -> ProblemType { ProblemType::Undefined }
    pub fn col_type(&self, _i: i32) -> ColTypes { ColTypes::Real }
    pub fn set_col_type(&mut self, _i: i32, _t: ColTypes) {}
    pub fn new_solver(&self) -> Option<MipSkeleton> { None }
    pub fn clone_solver(&self) -> Option<MipSkeleton> { None }
    pub fn solver_name(&self) -> &'static str { "MipSkeleton" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skeleton_semantics() {
        let mut b = SkeletonSolverBase::new();
        assert_eq!(b.add_col(), 0);
        assert_eq!(b.add_col(), 1);
        assert_eq!(b.add_row_bounded(0.0, &[(0, 1.0)], 1.0), 0);
        assert_eq!(b.col_by_name("x"), -1);
        assert_eq!(b.coeff(0, 0), 0.0);
        assert_eq!(b.sense(), Sense::Min);
        b.clear();
        assert_eq!((b.col_num(), b.row_num()), (0, 0));
        let mut lp = LpSkeleton::new();
        assert_eq!(lp.solve(), SolveExitStatus::Solved);
        assert_eq!(lp.primal_type(), ProblemType::Undefined);
        assert_eq!(lp.col_status(0), VarStatus::Basic);
        assert!(lp.new_solver().is_none());
        let mut mip = MipSkeleton::new();
        assert_eq!(mip.solve(), SolveExitStatus::Solved);
        assert_eq!(mip.solver_name(), "MipSkeleton");
    }
}
