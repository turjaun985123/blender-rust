//! Declaration of the Python Source wrapper type.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PySource.h` (33 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PySource.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Python type name registered in the `aud` module.
pub const TYPE_NAME: &str = "aud.Source";
pub const METHODS: &[&str] = &[];
pub const PROPERTIES: &[&str] = &["azimuth", "elevation", "distance"];
/// Wraps a shared Source reference.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceObject { pub reference_id: u64, pub initialized: bool }
impl SourceObject {
    /// `*_empty`: an object wrapping a null reference, filled in later.
    pub fn empty() -> Self { Self { reference_id: 0, initialized: false } }
    pub fn wrap(reference_id: u64) -> Self { Self { reference_id, initialized: reference_id != 0 } }
    pub fn is_empty(&self) -> bool { !self.initialized }
}
/// `checkSource`: succeeds only for a non-empty object of this exact type.
pub fn check_source(type_name: &str, obj: &SourceObject) -> Result<u64, String> {
    if type_name != TYPE_NAME { return Err(format!("expected {TYPE_NAME}, got {type_name}")); }
    if obj.is_empty() { return Err("Source object is empty".into()); }
    Ok(obj.reference_id)
}
/// `initializeSource` / `addSourceToModule` bookkeeping.
#[derive(Debug, Default)]
pub struct SourceTypeState { pub ready: bool, pub added_to_module: bool }
impl SourceTypeState {
    pub fn initialize(&mut self) -> bool { self.ready = true; true }
    pub fn add_to_module(&mut self) -> bool {
        if !self.ready { return false; }
        self.added_to_module = true; true
    }
    pub fn has_method(&self, name: &str) -> bool { METHODS.contains(&name) }
    pub fn has_property(&self, name: &str) -> bool { PROPERTIES.contains(&name) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn empty_check_and_registration() {
        assert!(SourceObject::empty().is_empty());
        assert_eq!(check_source(TYPE_NAME, &SourceObject::wrap(7)), Ok(7));
        assert!(check_source("aud.Other", &SourceObject::wrap(7)).is_err());
        let mut s = SourceTypeState::default();
        assert!(!s.add_to_module());
        assert!(s.initialize() && s.add_to_module());
    }
}
