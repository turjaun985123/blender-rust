//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_base.cc`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression; the original only defines two constants.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lp_base.cc";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";
/// `LpBase::Value`.
pub type Value = f64;
/// `LpBase::INF` — positive infinity, for unbounded bounds.
pub const INF: Value = Value::INFINITY;
/// `LpBase::NaN` — quiet not-a-number.
pub const NAN: Value = Value::NAN;
/// Grouping mirroring `lemon::LpBase` constants.
pub struct LpBase;
impl LpBase {
    pub const INF: Value = INF;
    pub const NAN: Value = NAN;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants() {
        assert!(INF.is_infinite() && INF > 0.0);
        assert!(NAN.is_nan() && LpBase::NAN.is_nan());
        assert_eq!(LpBase::INF, INF);
    }
}
