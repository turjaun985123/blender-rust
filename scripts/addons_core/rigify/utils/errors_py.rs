//! Rigify metarig error type and mixin.
//! Original: scripts/addons_core/rigify/utils/errors.py (28 lines)
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/errors.py";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";
use std::fmt;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetarigError { pub message: String }
impl MetarigError {
    pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }
}
impl fmt::Display for MetarigError {
    // Python __str__ returns repr(message), i.e. quoted.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", self.message) }
}
impl std::error::Error for MetarigError {}
/// Strip ORG- prefix (local copy to avoid cross-module coupling in scaffold).
fn strip_org(name: &str) -> &str { name.strip_prefix("ORG-").unwrap_or(name) }
pub trait RaiseErrorMixin {
    fn base_bone(&self) -> Option<&str> { None }
    fn raise_error(&self, message: String) -> MetarigError {
        let msg = match self.base_bone() {
            Some(b) => format!("Bone '{}': {}", strip_org(b), message),
            None => message,
        };
        MetarigError::new(format!("RIGIFY ERROR: {}", msg))
    }
    fn raise_error_fmt(&self, args: fmt::Arguments<'_>) -> MetarigError {
        self.raise_error(format!("{}", args))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Rig;
    impl RaiseErrorMixin for Rig { fn base_bone(&self) -> Option<&str> { Some("ORG-arm.L") } }
    #[test] fn prefix() {
        assert_eq!(Rig.raise_error("bad".into()).message, "RIGIFY ERROR: Bone 'arm.L': bad");
        assert_eq!(format!("{}", MetarigError::new("x")), "\"x\"");
    }
}
