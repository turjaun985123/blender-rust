//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/cplex.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Header of the LEMON-CPLEX LP/MIP solver interface: the shared
//! environment handle, license error, and the common problem model
//! (columns, rows, coefficients, bounds, objective, names, column
//! types) with MPS/LP serialisation. The proprietary CPLEX C API
//! (`cpxenv`/`cpxlp`) has no Rust counterpart here; [`CplexEnv`] is a
//! reference-counted token and solving lives in `cplex_cc.rs`.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/cplex.h";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str =
    "written-partial: proprietary CPLEX C API handles (cpxenv/cpxlp) and license environment not ported; model/interface reimplemented";

use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

pub const INF: f64 = f64::INFINITY;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageLevel {
    Quiet,
    Normal,
    Verbose,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemType {
    Infeasible,
    Optimal,
    Unbounded,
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

/// License failure, mirroring `CplexEnv::LicenseError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenseError(pub String);
impl fmt::Display for LicenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CPLEX license error: {}", self.0)
    }
}
impl std::error::Error for LicenseError {}

struct EnvInner {
    id: u64,
    licensed: bool,
}

/// Reference-counted environment shared between solver instances.
#[derive(Clone)]
pub struct CplexEnv {
    inner: Rc<EnvInner>,
}
impl CplexEnv {
    pub fn new() -> Result<Self, LicenseError> {
        // No proprietary library is linked, so the environment is a
        // token; `licensed` records that the native solver may run.
        Ok(Self {
            inner: Rc::new(EnvInner {
                id: 1,
                licensed: true,
            }),
        })
    }
    pub fn env_id(&self) -> u64 {
        self.inner.id
    }
    pub fn is_licensed(&self) -> bool {
        self.inner.licensed
    }
    pub fn ref_count(&self) -> usize {
        Rc::strong_count(&self.inner)
    }
}
impl Default for CplexEnv {
    fn default() -> Self {
        Self::new().expect("environment")
    }
}
impl fmt::Debug for CplexEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CplexEnv(id={}, refs={})", self.env_id(), self.ref_count())
    }
}

/// Common LP/MIP problem model (`CplexBase`).
#[derive(Clone, Debug)]
pub struct CplexBase {
    env: CplexEnv,
    col_lower: Vec<f64>,
    col_upper: Vec<f64>,
    col_obj: Vec<f64>,
    col_type: Vec<VarType>,
    col_name: Vec<String>,
    row_lower: Vec<f64>,
    row_upper: Vec<f64>,
    row_name: Vec<String>,
    /// Sparse coefficients keyed by (row, col).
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
        Self::with_env(CplexEnv::default())
    }
    pub fn with_env(env: CplexEnv) -> Self {
        Self {
            env,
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
    pub fn env(&self) -> &CplexEnv {
        &self.env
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
    /// Add a row `lower <= sum(coeff * x) <= upper`.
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
                } else if c > col {
                    Some(((r, c - 1), v))
                } else {
                    Some(((r, c), v))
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
                } else if r > row {
                    Some(((r - 1, c), v))
                } else {
                    Some(((r, c), v))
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
    pub fn col_coeffs(&self, col: usize) -> Vec<(usize, f64)> {
        let mut out: Vec<_> = self
            .coeffs
            .iter()
            .filter(|((_, c), _)| *c == col)
            .map(|((r, _), &v)| (*r, v))
            .collect();
        out.sort_unstable_by_key(|&(r, _)| r);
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
    pub fn set_row_lower_bound(&mut self, row: usize, value: f64) {
        if row < self.row_count() {
            self.row_lower[row] = value;
        }
    }
    pub fn row_lower_bound(&self, row: usize) -> f64 {
        self.row_lower.get(row).copied().unwrap_or(-INF)
    }
    pub fn set_row_upper_bound(&mut self, row: usize, value: f64) {
        if row < self.row_count() {
            self.row_upper[row] = value;
        }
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
        self.col_type
            .get(col)
            .copied()
            .unwrap_or(VarType::Continuous)
    }
    pub fn set_message_level(&mut self, level: MessageLevel) {
        self.message_level = level;
    }
    pub fn message_level(&self) -> MessageLevel {
        self.message_level
    }
    pub fn clear(&mut self) {
        let env = self.env.clone();
        *self = Self::with_env(env);
    }

    /// Serialise in MPS or LP format; `Err` for anything else
    /// (LEMON's `UnsupportedFormatError`).
    pub fn write(&self, format: &str) -> Result<String, String> {
        match format.to_ascii_uppercase().as_str() {
            "MPS" => Ok(self.write_mps()),
            "LP" => Ok(self.write_lp()),
            other => Err(format!("unsupported format: {other}")),
        }
    }
    fn write_mps(&self) -> String {
        let mut s = String::from("NAME\n");
        if self.sense == Sense::Max {
            s.push_str("OBJSENSE\n MAX\n");
        }
        s.push_str("ROWS\n N  OBJ\n");
        for r in 0..self.row_count() {
            let kind = if self.row_lower[r] == self.row_upper[r] {
                'E'
            } else if self.row_upper[r].is_finite() {
                'L'
            } else {
                'G'
            };
            s.push_str(&format!(" {kind}  {}\n", self.row_name[r]));
        }
        s.push_str("COLUMNS\n");
        for c in 0..self.col_count() {
            if self.col_obj[c] != 0.0 {
                s.push_str(&format!(
                    "    {} OBJ {}\n",
                    self.col_name[c], self.col_obj[c]
                ));
            }
            for (r, v) in self.col_coeffs(c) {
                s.push_str(&format!(
                    "    {} {} {}\n",
                    self.col_name[c], self.row_name[r], v
                ));
            }
        }
        s.push_str("RHS\n");
        for r in 0..self.row_count() {
            let rhs = if self.row_upper[r].is_finite() {
                self.row_upper[r]
            } else {
                self.row_lower[r]
            };
            if rhs != 0.0 && rhs.is_finite() {
                s.push_str(&format!("    RHS {} {}\n", self.row_name[r], rhs));
            }
        }
        s.push_str("BOUNDS\n");
        for c in 0..self.col_count() {
            if self.col_lower[c] != 0.0 {
                s.push_str(&format!(
                    " LO BND {} {}\n",
                    self.col_name[c], self.col_lower[c]
                ));
            }
            if self.col_upper[c].is_finite() {
                s.push_str(&format!(
                    " UP BND {} {}\n",
                    self.col_name[c], self.col_upper[c]
                ));
            }
        }
        s.push_str("ENDATA\n");
        s
    }
    fn write_lp(&self) -> String {
        let mut s = String::new();
        s.push_str(match self.sense {
            Sense::Min => "Minimize\n",
            Sense::Max => "Maximize\n",
        });
        let obj: Vec<String> = (0..self.col_count())
            .filter(|&c| self.col_obj[c] != 0.0)
            .map(|c| format!("{} {}", self.col_obj[c], self.col_name[c]))
            .collect();
        s.push_str(&format!(" obj: {}\n", obj.join(" + ")));
        s.push_str("Subject To\n");
        for r in 0..self.row_count() {
            let terms: Vec<String> = self
                .row_coeffs(r)
                .iter()
                .map(|&(c, v)| format!("{v} {}", self.col_name[c]))
                .collect();
            let expr = terms.join(" + ");
            if self.row_lower[r] == self.row_upper[r] {
                s.push_str(&format!(" {}: {expr} = {}\n", self.row_name[r], self.row_lower[r]));
            } else {
                if self.row_upper[r].is_finite() {
                    s.push_str(&format!(
                        " {}: {expr} <= {}\n",
                        self.row_name[r], self.row_upper[r]
                    ));
                }
                if self.row_lower[r].is_finite() {
                    s.push_str(&format!(
                        " {}_lo: {expr} >= {}\n",
                        self.row_name[r], self.row_lower[r]
                    ));
                }
            }
        }
        s.push_str("Bounds\n");
        for c in 0..self.col_count() {
            s.push_str(&format!(
                " {} <= {} <= {}\n",
                self.col_lower[c], self.col_name[c], self.col_upper[c]
            ));
        }
        let ints: Vec<&str> = (0..self.col_count())
            .filter(|&c| self.col_type[c] != VarType::Continuous)
            .map(|c| self.col_name[c].as_str())
            .collect();
        if !ints.is_empty() {
            s.push_str(&format!("General\n {}\n", ints.join(" ")));
        }
        s.push_str("End\n");
        s
    }
}

/// LP solver handle (implementation in `cplex_cc.rs`).
#[derive(Clone, Debug, Default)]
pub struct CplexLp {
    pub base: CplexBase,
}
impl CplexLp {
    pub fn new() -> Self {
        Self::default()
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
}

/// MIP solver handle (implementation in `cplex_cc.rs`).
#[derive(Clone, Debug, Default)]
pub struct CplexMip {
    pub base: CplexBase,
}
impl CplexMip {
    pub fn new() -> Self {
        Self::default()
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
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_editing_and_write() {
        let mut lp = CplexLp::new();
        let x = lp.base.add_col();
        let y = lp.base.add_col();
        lp.base.set_col_name(x, "x");
        lp.base.set_obj_coeff(x, 1.0);
        lp.base.set_obj_coeff(y, 2.0);
        lp.base.set_sense(Sense::Max);
        let r = lp.base.add_row_with(-INF, &[(x, 1.0), (y, 1.0)], 4.0);
        assert_eq!(lp.base.coeff(r, y), 1.0);
        assert_eq!(lp.base.col_by_name("x"), Some(x));
        let mps = lp.base.write("MPS").expect("mps");
        assert!(mps.contains("OBJSENSE") && mps.contains("ENDATA"));
        let text = lp.base.write("LP").expect("lp");
        assert!(text.contains("Maximize"));
        assert!(lp.base.write("XYZ").is_err());
        lp.base.erase_col(x);
        assert_eq!(lp.base.col_count(), 1);
        assert_eq!(lp.base.row_coeffs(r), vec![(0, 1.0)]);
        assert_eq!(lp.solver_name(), "CPLEX");
        assert!(lp.base.env().is_licensed());
    }
}
