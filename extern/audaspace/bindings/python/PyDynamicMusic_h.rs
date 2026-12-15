//! Declaration of the Python DynamicMusic wrapper type.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyDynamicMusic.h` (33 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyDynamicMusic.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Python type name registered in the `aud` module.
pub const TYPE_NAME: &str = "aud.DynamicMusic";
pub const METHODS: &[&str] = &["addScene", "addTransition", "pause", "resume", "stop"];
pub const PROPERTIES: &[&str] = &["scene", "fadeTime", "volume", "position", "status"];
/// Wraps a shared DynamicMusic reference.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicMusicObject { pub reference_id: u64, pub initialized: bool }
impl DynamicMusicObject {
    /// `*_empty`: an object wrapping a null reference, filled in later.
    pub fn empty() -> Self { Self { reference_id: 0, initialized: false } }
    pub fn wrap(reference_id: u64) -> Self { Self { reference_id, initialized: reference_id != 0 } }
    pub fn is_empty(&self) -> bool { !self.initialized }
}
/// `checkDynamicMusic`: succeeds only for a non-empty object of this exact type.
pub fn check_dynamicmusic(type_name: &str, obj: &DynamicMusicObject) -> Result<u64, String> {
    if type_name != TYPE_NAME { return Err(format!("expected {TYPE_NAME}, got {type_name}")); }
    if obj.is_empty() { return Err("DynamicMusic object is empty".into()); }
    Ok(obj.reference_id)
}
/// `initializeDynamicMusic` / `addDynamicMusicToModule` bookkeeping.
#[derive(Debug, Default)]
pub struct DynamicMusicTypeState { pub ready: bool, pub added_to_module: bool }
impl DynamicMusicTypeState {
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
        assert!(DynamicMusicObject::empty().is_empty());
        assert_eq!(check_dynamicmusic(TYPE_NAME, &DynamicMusicObject::wrap(7)), Ok(7));
        assert!(check_dynamicmusic("aud.Other", &DynamicMusicObject::wrap(7)).is_err());
        let mut s = DynamicMusicTypeState::default();
        assert!(!s.add_to_module());
        assert!(s.initialize() && s.add_to_module());
    }
}
