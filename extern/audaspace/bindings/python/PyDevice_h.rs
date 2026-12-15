//! Declaration of the Python Device wrapper type.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyDevice.h` (33 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyDevice.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Python type name registered in the `aud` module.
pub const TYPE_NAME: &str = "aud.Device";
pub const METHODS: &[&str] = &["play", "stopAll", "lock", "unlock"];
pub const PROPERTIES: &[&str] = &["type", "name", "rate", "channels", "format", "buffer_size", "volume", "listener_location", "listener_orientation", "listener_velocity", "distance_model", "doppler_factor", "speed_of_sound"];
/// Wraps a shared IDevice reference.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceObject { pub reference_id: u64, pub initialized: bool }
impl DeviceObject {
    /// `*_empty`: an object wrapping a null reference, filled in later.
    pub fn empty() -> Self { Self { reference_id: 0, initialized: false } }
    pub fn wrap(reference_id: u64) -> Self { Self { reference_id, initialized: reference_id != 0 } }
    pub fn is_empty(&self) -> bool { !self.initialized }
}
/// `checkDevice`: succeeds only for a non-empty object of this exact type.
pub fn check_device(type_name: &str, obj: &DeviceObject) -> Result<u64, String> {
    if type_name != TYPE_NAME { return Err(format!("expected {TYPE_NAME}, got {type_name}")); }
    if obj.is_empty() { return Err("Device object is empty".into()); }
    Ok(obj.reference_id)
}
/// `initializeDevice` / `addDeviceToModule` bookkeeping.
#[derive(Debug, Default)]
pub struct DeviceTypeState { pub ready: bool, pub added_to_module: bool }
impl DeviceTypeState {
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
        assert!(DeviceObject::empty().is_empty());
        assert_eq!(check_device(TYPE_NAME, &DeviceObject::wrap(7)), Ok(7));
        assert!(check_device("aud.Other", &DeviceObject::wrap(7)).is_err());
        let mut s = DeviceTypeState::default();
        assert!(!s.add_to_module());
        assert!(s.initialize() && s.add_to_module());
    }
}
