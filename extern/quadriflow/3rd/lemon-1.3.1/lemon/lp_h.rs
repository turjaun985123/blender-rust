//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lp.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! The original only aliases a default LP solver (`lemon::Lp`: GLPK,
//! CPLEX, SoPlex or CLP) and MIP solver (`lemon::Mip`: GLPK, CPLEX or
//! CBC) chosen by configure-time macros. Rust has no such configure
//! step here, so selection is data: enums name every backend the header
//! can pick and the `select_*` functions reproduce its order (configured
//! default wins if available, else first available in include order;
//! documentation builds show GLPK). No backend lives in this file,
//! exactly as in the original.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lp.h";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefaultLpSolver { Glpk, Cplex, Soplex, Clp }
impl DefaultLpSolver {
    pub fn type_name(self) -> &'static str {
        match self { Self::Glpk => "GlpkLp", Self::Cplex => "CplexLp",
                     Self::Soplex => "SoplexLp", Self::Clp => "ClpLp" }
    }
    pub fn header(self) -> &'static str {
        match self { Self::Glpk => "lemon/glpk.h", Self::Cplex => "lemon/cplex.h",
                     Self::Soplex => "lemon/soplex.h", Self::Clp => "lemon/clp.h" }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefaultMipSolver { Glpk, Cplex, Cbc }
impl DefaultMipSolver {
    pub fn type_name(self) -> &'static str {
        match self { Self::Glpk => "GlpkMip", Self::Cplex => "CplexMip", Self::Cbc => "CbcMip" }
    }
    pub fn header(self) -> &'static str {
        match self { Self::Glpk => "lemon/glpk.h", Self::Cplex => "lemon/cplex.h",
                     Self::Cbc => "lemon/cbc.h" }
    }
}
/// Mirrors the `LEMON_HAVE_*` config macros.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SolverAvailability {
    pub glpk: bool, pub cplex: bool, pub soplex: bool, pub clp: bool, pub cbc: bool,
}
pub fn select_default_lp(a: SolverAvailability, configured: Option<DefaultLpSolver>)
    -> Option<DefaultLpSolver> {
    if let Some(s) = configured {
        let present = match s { DefaultLpSolver::Glpk => a.glpk, DefaultLpSolver::Cplex => a.cplex,
            DefaultLpSolver::Soplex => a.soplex, DefaultLpSolver::Clp => a.clp };
        return present.then_some(s);
    }
    if a.glpk { Some(DefaultLpSolver::Glpk) } else if a.cplex { Some(DefaultLpSolver::Cplex) }
    else if a.soplex { Some(DefaultLpSolver::Soplex) } else if a.clp { Some(DefaultLpSolver::Clp) }
    else { None }
}
pub fn select_default_mip(a: SolverAvailability, configured: Option<DefaultMipSolver>)
    -> Option<DefaultMipSolver> {
    if let Some(s) = configured {
        let present = match s { DefaultMipSolver::Glpk => a.glpk,
            DefaultMipSolver::Cplex => a.cplex, DefaultMipSolver::Cbc => a.cbc };
        return present.then_some(s);
    }
    if a.glpk { Some(DefaultMipSolver::Glpk) } else if a.cplex { Some(DefaultMipSolver::Cplex) }
    else if a.cbc { Some(DefaultMipSolver::Cbc) } else { None }
}
/// Marker types for the aliased solver classes (implementations live in
/// their backend files).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct GlpkLp;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct CplexLp;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct SoplexLp;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct ClpLp;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct GlpkMip;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct CplexMip;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)] pub struct CbcMip;
/// Documentation-build defaults, as in the original `DOXYGEN` branch.
pub type Lp = GlpkLp;
pub type Mip = GlpkMip;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection() {
        let all = SolverAvailability { glpk: true, cplex: true, soplex: true, clp: true, cbc: true };
        assert_eq!(select_default_lp(all, None), Some(DefaultLpSolver::Glpk));
        assert_eq!(select_default_lp(all, Some(DefaultLpSolver::Clp)), Some(DefaultLpSolver::Clp));
        assert_eq!(select_default_mip(all, None), Some(DefaultMipSolver::Glpk));
        assert_eq!(select_default_lp(SolverAvailability::default(), None), None);
        assert_eq!(DefaultLpSolver::Soplex.type_name(), "SoplexLp");
        assert_eq!(DefaultMipSolver::Cbc.header(), "lemon/cbc.h");
    }
}
