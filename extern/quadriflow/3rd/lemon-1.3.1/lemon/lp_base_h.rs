//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_base.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! Common LP/MIP solver interface: `LpBase` (columns, rows, bounds,
//! objective, sense, names, coefficients), linear `Expr`/`DualExpr` and
//! `Constr` algebra, and the `LpSolver`/`MipSolver` result interfaces
//! as traits a backend implements. This port keeps the problem data in
//! `LpBase` itself (upstream delegates storage to the backend through
//! protected virtual hooks; the public behaviour is the same).
//! Unported (named in STATUS): MPS/LP file read/write bodies (only the
//! `UnsupportedFormatError` surface), C++ iterator internals
//! (`InsertIterator`/`ExprIterator` become Rust iterators), and the
//! expression-template operator overload set beyond `+ - *` scaling.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_base.h";
pub const ORIGINAL_LINES: u32 = 2147;
pub const STATUS: &str =
    "written-partial: MPS/LP file IO bodies, C++ iterator internals, full expression-template operators";

use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

pub type Value = f64;
pub const INF: Value = Value::INFINITY;
pub const NAN: Value = Value::NAN;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveExitStatus { Solved = 0, Unsolved = 1 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense { Min, Max }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageLevel { Nothing, Error, Warning, Normal, Verbose }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Undefined = 0, Infeasible = 1, Feasible = 2, Optimal = 3, Unbounded = 4 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStatus { Basic, Free, Lower, Upper, Fixed }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColTypes { Real = 0, Integer = 1 }

macro_rules! item {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub i32);
        impl $name {
            pub const INVALID: Self = Self(-1);
            pub fn id(self) -> i32 { self.0 }
            pub fn is_valid(self) -> bool { self.0 >= 0 }
        }
        impl Default for $name { fn default() -> Self { Self::INVALID } }
    };
}
item!(Col);
item!(Row);

/// Error for reading/writing an unsupported problem file format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedFormatError { pub format: String }
impl fmt::Display for UnsupportedFormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsupported LP file format: {}", self.format)
    }
}
impl std::error::Error for UnsupportedFormatError {}

// ------------------------------------------------------------- expressions
/// Sparse linear expression over columns (`LpBase::Expr`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Expr { coeffs: BTreeMap<i32, Value>, constant: Value }
impl Expr {
    pub fn new() -> Self { Self::default() }
    pub fn constant(c: Value) -> Self { Self { coeffs: BTreeMap::new(), constant: c } }
    pub fn term(col: Col, coeff: Value) -> Self {
        let mut e = Self::new();
        e.add_term(col, coeff);
        e
    }
    pub fn add_term(&mut self, col: Col, coeff: Value) {
        let entry = self.coeffs.entry(col.0).or_insert(0.0);
        *entry += coeff;
        if *entry == 0.0 { self.coeffs.remove(&col.0); }
    }
    pub fn coeff(&self, col: Col) -> Value { self.coeffs.get(&col.0).copied().unwrap_or(0.0) }
    pub fn constant_term(&self) -> Value { self.constant }
    pub fn set_constant(&mut self, c: Value) { self.constant = c; }
    pub fn is_empty(&self) -> bool { self.coeffs.is_empty() }
    pub fn len(&self) -> usize { self.coeffs.len() }
    /// Coefficient iterator (`CoeffIt`/`ConstCoeffIt` equivalent).
    pub fn coeffs(&self) -> impl Iterator<Item = (Col, Value)> + '_ {
        self.coeffs.iter().map(|(&id, &v)| (Col(id), v))
    }
    pub fn evaluate(&self, values: &dyn Fn(Col) -> Value) -> Value {
        self.constant + self.coeffs.iter().map(|(&id, &v)| v * values(Col(id))).sum::<Value>()
    }
    pub fn scale(mut self, factor: Value) -> Self {
        for v in self.coeffs.values_mut() { *v *= factor; }
        self.constant *= factor;
        self
    }
}
impl From<Col> for Expr { fn from(c: Col) -> Expr { Expr::term(c, 1.0) } }
impl From<Value> for Expr { fn from(v: Value) -> Expr { Expr::constant(v) } }
impl Add for Expr {
    type Output = Expr;
    fn add(mut self, rhs: Expr) -> Expr {
        for (col, v) in rhs.coeffs() { self.add_term(col, v); }
        self.constant += rhs.constant;
        self
    }
}
impl Sub for Expr {
    type Output = Expr;
    fn sub(self, rhs: Expr) -> Expr { self + rhs.scale(-1.0) }
}
impl Neg for Expr {
    type Output = Expr;
    fn neg(self) -> Expr { self.scale(-1.0) }
}
impl Mul<Value> for Expr {
    type Output = Expr;
    fn mul(self, factor: Value) -> Expr { self.scale(factor) }
}

/// Sparse linear expression over rows (dual side).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DualExpr { coeffs: BTreeMap<i32, Value>, constant: Value }
impl DualExpr {
    pub fn new() -> Self { Self::default() }
    pub fn term(row: Row, coeff: Value) -> Self {
        let mut e = Self::new();
        e.add_term(row, coeff);
        e
    }
    pub fn add_term(&mut self, row: Row, coeff: Value) {
        let entry = self.coeffs.entry(row.0).or_insert(0.0);
        *entry += coeff;
        if *entry == 0.0 { self.coeffs.remove(&row.0); }
    }
    pub fn coeff(&self, row: Row) -> Value { self.coeffs.get(&row.0).copied().unwrap_or(0.0) }
    pub fn constant_term(&self) -> Value { self.constant }
    pub fn coeffs(&self) -> impl Iterator<Item = (Row, Value)> + '_ {
        self.coeffs.iter().map(|(&id, &v)| (Row(id), v))
    }
    pub fn evaluate(&self, values: &dyn Fn(Row) -> Value) -> Value {
        self.constant + self.coeffs.iter().map(|(&id, &v)| v * values(Row(id))).sum::<Value>()
    }
}
impl From<Row> for DualExpr { fn from(r: Row) -> DualExpr { DualExpr::term(r, 1.0) } }

/// A constraint: `lower <= expr <= upper` (`LpBase::Constr`).
#[derive(Debug, Clone, PartialEq)]
pub struct Constr { pub expr: Expr, pub lower: Value, pub upper: Value }
impl Constr {
    pub fn new(expr: Expr, lower: Value, upper: Value) -> Self { Self { expr, lower, upper } }
    pub fn equality(expr: Expr, value: Value) -> Self { Self::new(expr, value, value) }
    pub fn at_most(expr: Expr, upper: Value) -> Self { Self::new(expr, -INF, upper) }
    pub fn at_least(expr: Expr, lower: Value) -> Self { Self::new(expr, lower, INF) }
    pub fn satisfied_by(&self, values: &dyn Fn(Col) -> Value, tol: Value) -> bool {
        let v = self.expr.evaluate(values);
        v >= self.lower - tol && v <= self.upper + tol
    }
}

// ------------------------------------------------------------------ LpBase
#[derive(Debug, Clone)]
struct ColData { lower: Value, upper: Value, obj: Value, name: String, alive: bool }
#[derive(Debug, Clone)]
struct RowData {
    lower: Value, upper: Value, name: String, alive: bool,
    coeffs: BTreeMap<i32, Value>,
}

/// Problem data and public interface shared by LP/MIP solvers.
#[derive(Debug, Clone)]
pub struct LpBase {
    cols: Vec<ColData>,
    rows: Vec<RowData>,
    free_cols: Vec<i32>,
    free_rows: Vec<i32>,
    sense: Sense,
    message_level: MessageLevel,
}
impl Default for LpBase { fn default() -> Self { Self::new() } }
impl LpBase {
    pub const INF: Value = INF;
    pub const NAN: Value = NAN;
    pub fn new() -> Self {
        Self { cols: Vec::new(), rows: Vec::new(), free_cols: Vec::new(),
               free_rows: Vec::new(), sense: Sense::Min,
               message_level: MessageLevel::Nothing }
    }
    pub fn add_col(&mut self) -> Col {
        let data = ColData { lower: 0.0, upper: INF, obj: 0.0,
                             name: String::new(), alive: true };
        if let Some(id) = self.free_cols.pop() {
            self.cols[id as usize] = data; Col(id)
        } else { self.cols.push(data); Col(self.cols.len() as i32 - 1) }
    }
    pub fn add_row(&mut self) -> Row {
        self.add_row_bounded(-INF, &Expr::new(), INF)
    }
    pub fn add_row_bounded(&mut self, lower: Value, expr: &Expr, upper: Value) -> Row {
        let coeffs = expr.coeffs.iter().map(|(&id, &v)| (id, v)).collect();
        let data = RowData { lower, upper, name: String::new(), alive: true, coeffs };
        if let Some(id) = self.free_rows.pop() {
            self.rows[id as usize] = data; Row(id)
        } else { self.rows.push(data); Row(self.rows.len() as i32 - 1) }
    }
    pub fn add_constr(&mut self, constr: &Constr) -> Row {
        // Constant term folds into the bounds.
        let c = constr.expr.constant_term();
        self.add_row_bounded(constr.lower - c, &constr.expr, constr.upper - c)
    }
    pub fn valid_col(&self, c: Col) -> bool {
        c.0 >= 0 && (c.0 as usize) < self.cols.len() && self.cols[c.0 as usize].alive
    }
    pub fn valid_row(&self, r: Row) -> bool {
        r.0 >= 0 && (r.0 as usize) < self.rows.len() && self.rows[r.0 as usize].alive
    }
    pub fn erase_col(&mut self, c: Col) {
        if self.valid_col(c) {
            self.cols[c.0 as usize].alive = false;
            self.free_cols.push(c.0);
            for row in &mut self.rows { row.coeffs.remove(&c.0); }
        }
    }
    pub fn erase_row(&mut self, r: Row) {
        if self.valid_row(r) {
            self.rows[r.0 as usize].alive = false;
            self.free_rows.push(r.0);
        }
    }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn cols(&self) -> impl Iterator<Item = Col> + '_ {
        self.cols.iter().enumerate().filter(|(_, d)| d.alive).map(|(i, _)| Col(i as i32))
    }
    pub fn rows(&self) -> impl Iterator<Item = Row> + '_ {
        self.rows.iter().enumerate().filter(|(_, d)| d.alive).map(|(i, _)| Row(i as i32))
    }
    pub fn col_count(&self) -> usize { self.cols().count() }
    pub fn row_count(&self) -> usize { self.rows().count() }

    pub fn set_col_lower_bound(&mut self, c: Col, v: Value) { self.cols[c.0 as usize].lower = v; }
    pub fn col_lower_bound(&self, c: Col) -> Value { self.cols[c.0 as usize].lower }
    pub fn set_col_upper_bound(&mut self, c: Col, v: Value) { self.cols[c.0 as usize].upper = v; }
    pub fn col_upper_bound(&self, c: Col) -> Value { self.cols[c.0 as usize].upper }
    pub fn set_row_lower_bound(&mut self, r: Row, v: Value) { self.rows[r.0 as usize].lower = v; }
    pub fn row_lower_bound(&self, r: Row) -> Value { self.rows[r.0 as usize].lower }
    pub fn set_row_upper_bound(&mut self, r: Row, v: Value) { self.rows[r.0 as usize].upper = v; }
    pub fn row_upper_bound(&self, r: Row) -> Value { self.rows[r.0 as usize].upper }

    pub fn set_coeff(&mut self, r: Row, c: Col, v: Value) {
        if v == 0.0 { self.rows[r.0 as usize].coeffs.remove(&c.0); }
        else { self.rows[r.0 as usize].coeffs.insert(c.0, v); }
    }
    pub fn coeff(&self, r: Row, c: Col) -> Value {
        self.rows[r.0 as usize].coeffs.get(&c.0).copied().unwrap_or(0.0)
    }
    pub fn set_row_coeffs(&mut self, r: Row, expr: &Expr) {
        self.rows[r.0 as usize].coeffs =
            expr.coeffs.iter().map(|(&id, &v)| (id, v)).collect();
    }
    pub fn row_coeffs(&self, r: Row) -> Expr {
        let mut e = Expr::new();
        for (&id, &v) in &self.rows[r.0 as usize].coeffs { e.add_term(Col(id), v); }
        e
    }
    pub fn set_col_coeffs(&mut self, c: Col, expr: &DualExpr) {
        for row in &mut self.rows { row.coeffs.remove(&c.0); }
        for (r, v) in expr.coeffs() { self.set_coeff(r, c, v); }
    }
    pub fn col_coeffs(&self, c: Col) -> DualExpr {
        let mut e = DualExpr::new();
        for r in self.rows() {
            let v = self.coeff(r, c);
            if v != 0.0 { e.add_term(r, v); }
        }
        e
    }
    pub fn set_obj_coeff(&mut self, c: Col, v: Value) { self.cols[c.0 as usize].obj = v; }
    pub fn obj_coeff(&self, c: Col) -> Value { self.cols[c.0 as usize].obj }
    pub fn set_obj_coeffs(&mut self, expr: &Expr) {
        for c in self.cols().collect::<Vec<_>>() { self.set_obj_coeff(c, expr.coeff(c)); }
    }
    pub fn obj_coeffs(&self) -> Expr {
        let mut e = Expr::new();
        for c in self.cols() {
            let v = self.obj_coeff(c);
            if v != 0.0 { e.add_term(c, v); }
        }
        e
    }
    pub fn set_sense(&mut self, sense: Sense) { self.sense = sense; }
    pub fn sense(&self) -> Sense { self.sense }
    pub fn min(&mut self, expr: &Expr) { self.set_sense(Sense::Min); self.set_obj_coeffs(expr); }
    pub fn max(&mut self, expr: &Expr) { self.set_sense(Sense::Max); self.set_obj_coeffs(expr); }
    pub fn set_message_level(&mut self, level: MessageLevel) { self.message_level = level; }
    pub fn message_level(&self) -> MessageLevel { self.message_level }

    pub fn set_col_name(&mut self, c: Col, name: &str) {
        self.cols[c.0 as usize].name = name.to_string();
    }
    pub fn col_name(&self, c: Col) -> &str { &self.cols[c.0 as usize].name }
    pub fn col_by_name(&self, name: &str) -> Col {
        self.cols().find(|&c| self.col_name(c) == name).unwrap_or(Col::INVALID)
    }
    pub fn set_row_name(&mut self, r: Row, name: &str) {
        self.rows[r.0 as usize].name = name.to_string();
    }
    pub fn row_name(&self, r: Row) -> &str { &self.rows[r.0 as usize].name }
    pub fn row_by_name(&self, name: &str) -> Row {
        self.rows().find(|&r| self.row_name(r) == name).unwrap_or(Row::INVALID)
    }
    /// File IO surface: formats are backend-provided upstream; without a
    /// backend every format is unsupported.
    pub fn write(&self, _file: &str, format: &str) -> Result<(), UnsupportedFormatError> {
        Err(UnsupportedFormatError { format: format.to_string() })
    }
    pub fn read(&mut self, _file: &str, format: &str) -> Result<(), UnsupportedFormatError> {
        Err(UnsupportedFormatError { format: format.to_string() })
    }
}

// ------------------------------------------------------------ solver traits
/// Result interface an LP backend implements (`LpSolver`).
pub trait LpSolver {
    fn base(&self) -> &LpBase;
    fn base_mut(&mut self) -> &mut LpBase;
    fn solve(&mut self) -> SolveExitStatus;
    fn primal(&self, col: Col) -> Value;
    fn dual(&self, row: Row) -> Value;
    fn primal_value(&self) -> Value;
    fn dual_value(&self) -> Value {
        self.base().rows().map(|r| {
            let d = self.dual(r);
            let bound = if d > 0.0 { self.base().row_lower_bound(r) }
                        else { self.base().row_upper_bound(r) };
            if bound.is_finite() { d * bound } else { 0.0 }
        }).sum()
    }
    fn primal_ray(&self, col: Col) -> Value;
    fn dual_ray(&self, row: Row) -> Value;
    fn primal_type(&self) -> ProblemType;
    fn dual_type(&self) -> ProblemType;
    fn col_status(&self, col: Col) -> VarStatus;
    fn row_status(&self, row: Row) -> VarStatus;
    fn solver_name(&self) -> &'static str;
}

/// Result interface a MIP backend implements (`MipSolver`).
pub trait MipSolver {
    fn base(&self) -> &LpBase;
    fn base_mut(&mut self) -> &mut LpBase;
    fn solve(&mut self) -> SolveExitStatus;
    fn sol(&self, col: Col) -> Value;
    fn sol_value(&self) -> Value;
    fn problem_type(&self) -> ProblemType;
    fn col_type(&self, col: Col) -> ColTypes;
    fn set_col_type(&mut self, col: Col, col_type: ColTypes);
    fn solver_name(&self) -> &'static str;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expr_algebra() {
        let (x, y) = (Col(0), Col(1));
        let e = Expr::from(x) * 2.0 + Expr::from(y) - Expr::constant(3.0);
        assert_eq!(e.coeff(x), 2.0);
        assert_eq!(e.evaluate(&|c| if c == x { 4.0 } else { 1.0 }), 6.0);
        let c = Constr::at_most(e, 10.0);
        assert!(c.satisfied_by(&|_| 0.0, 1e-9));
    }
    #[test]
    fn problem_data() {
        let mut lp = LpBase::new();
        let x = lp.add_col();
        let y = lp.add_col();
        lp.set_col_name(x, "x");
        assert_eq!(lp.col_by_name("x"), x);
        assert_eq!(lp.col_by_name("nope"), Col::INVALID);
        let r = lp.add_constr(&Constr::at_most(
            Expr::from(x) + Expr::from(y), 5.0));
        assert_eq!(lp.coeff(r, y), 1.0);
        lp.min(&(Expr::from(x) * 3.0));
        assert_eq!(lp.sense(), Sense::Min);
        assert_eq!(lp.obj_coeff(x), 3.0);
        lp.erase_col(y);
        assert_eq!(lp.coeff(r, y), 0.0);
        assert_eq!(lp.col_count(), 1);
        assert!(lp.write("p.mps", "MPS").is_err());
    }
}
