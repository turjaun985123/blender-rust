//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/base.cc`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Basic non-inline globals: default tolerance epsilons per float width,
//! the INVALID sentinel, and the default timestamp format.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/base.cc";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";
/// `Tolerance<float>::def_epsilon`.
pub const DEF_EPSILON_F32: f32 = 1e-4;
/// `Tolerance<double>::def_epsilon`.
pub const DEF_EPSILON_F64: f64 = 1e-10;
/// `Tolerance<long double>::def_epsilon` (no f128 in std; kept as f64).
pub const DEF_EPSILON_LONG_DOUBLE: f64 = 1e-14;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatWidth { Single, Double, LongDouble }
pub fn def_epsilon(width: FloatWidth) -> f64 {
    match width {
        FloatWidth::Single => DEF_EPSILON_F32 as f64,
        FloatWidth::Double => DEF_EPSILON_F64,
        FloatWidth::LongDouble => DEF_EPSILON_LONG_DOUBLE,
    }
}
/// The `Invalid` sentinel type; `INVALID` is its sole value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Invalid;
pub const INVALID: Invalid = Invalid;
/// An item id that may be invalid, as LEMON graph items are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId { Valid(i32), Invalid }
impl ItemId {
    pub fn new(id: i32) -> Self { if id < 0 { ItemId::Invalid } else { ItemId::Valid(id) } }
    pub fn id(self) -> i32 { match self { ItemId::Valid(i) => i, ItemId::Invalid => -1 } }
    pub fn is_valid(self) -> bool { matches!(self, ItemId::Valid(_)) }
}
impl Default for ItemId { fn default() -> Self { ItemId::Invalid } }
impl PartialEq<Invalid> for ItemId {
    fn eq(&self, _: &Invalid) -> bool { !self.is_valid() }
}
/// `TimeStamp::Format`; the static `_format` defaults to `NORMAL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeStampFormat { #[default] Normal, Time, Date, Full }
/// Mutable process-wide defaults, replacing the C++ statics with an
/// explicit value the caller owns (no hidden global state).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaseGlobals {
    pub epsilon_f32: f32,
    pub epsilon_f64: f64,
    pub epsilon_long_double: f64,
    pub timestamp_format: TimeStampFormat,
}
impl Default for BaseGlobals {
    fn default() -> Self {
        Self { epsilon_f32: DEF_EPSILON_F32, epsilon_f64: DEF_EPSILON_F64,
               epsilon_long_double: DEF_EPSILON_LONG_DOUBLE,
               timestamp_format: TimeStampFormat::Normal }
    }
}
impl BaseGlobals {
    pub fn epsilon(&self, width: FloatWidth) -> f64 {
        match width {
            FloatWidth::Single => self.epsilon_f32 as f64,
            FloatWidth::Double => self.epsilon_f64,
            FloatWidth::LongDouble => self.epsilon_long_double,
        }
    }
    pub fn equal(&self, a: f64, b: f64) -> bool { (a - b).abs() <= self.epsilon_f64 }
    pub fn less(&self, a: f64, b: f64) -> bool { a < b - self.epsilon_f64 }
    pub fn positive(&self, a: f64) -> bool { a > self.epsilon_f64 }
    pub fn negative(&self, a: f64) -> bool { a < -self.epsilon_f64 }
    pub fn zero(&self, a: f64) -> bool { a.abs() <= self.epsilon_f64 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_original() {
        assert_eq!(DEF_EPSILON_F32, 1e-4);
        assert_eq!(def_epsilon(FloatWidth::Double), 1e-10);
        assert_eq!(def_epsilon(FloatWidth::LongDouble), 1e-14);
        assert_eq!(ItemId::default(), INVALID);
        assert_eq!(ItemId::new(3).id(), 3);
        let g = BaseGlobals::default();
        assert_eq!(g.timestamp_format, TimeStampFormat::Normal);
        assert!(g.equal(1.0, 1.0 + 1e-11) && g.zero(1e-12) && g.positive(1.0));
    }
}
