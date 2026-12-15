//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/devices/DeviceManager.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/devices/DeviceManager.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 158;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dynamic plugin loading of device factories not ported; registry, priority selection and open/release bookkeeping ported";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

use std::collections::HashMap;
/// A registered playback/capture device factory.
#[derive(Clone, Debug)]
pub struct DeviceFactory {
    pub name: String, pub priority: i32, pub capture: bool, pub specs: Specs,
}
impl DeviceFactory {
    pub fn new(name: impl Into<String>, priority: i32, capture: bool) -> Self {
        Self { name: name.into(), priority, capture, specs: Specs::default() }
    }
}
/// An opened device instance.
#[derive(Clone, Debug)]
pub struct Device { pub factory_name: String, pub specs: Specs, pub is_3d: bool }
/// Registry of device factories; the highest-priority factory is default.
#[derive(Clone, Debug, Default)]
pub struct DeviceManager {
    factories: Vec<DeviceFactory>,
    current: Option<Device>,
    open_count: HashMap<String, usize>,
}
impl DeviceManager {
    pub fn new() -> Self { Self::default() }
    pub fn register_device(&mut self, factory: DeviceFactory) {
        if let Some(existing) = self.factories.iter_mut().find(|f| f.name == factory.name) {
            *existing = factory;
        } else { self.factories.push(factory); }
    }
    pub fn get_device_factory(&self, name: &str) -> Option<&DeviceFactory> {
        self.factories.iter().find(|f| f.name == name)
    }
    pub fn get_default_device_factory(&self) -> Option<&DeviceFactory> {
        self.factories.iter().filter(|f| !f.capture).max_by_key(|f| f.priority)
    }
    pub fn get_available_device_names(&self) -> Vec<&str> {
        self.factories.iter().filter(|f| !f.capture).map(|f| f.name.as_str()).collect()
    }
    pub fn get_available_capture_device_names(&self) -> Vec<&str> {
        self.factories.iter().filter(|f| f.capture).map(|f| f.name.as_str()).collect()
    }
    /// Open the named device and make it current; None if unregistered.
    pub fn open_device(&mut self, name: &str, specs: Specs) -> Option<&Device> {
        let factory = self.get_device_factory(name)?;
        let is_3d = factory.specs.channels > 2;
        *self.open_count.entry(name.to_string()).or_insert(0) += 1;
        self.current = Some(Device { factory_name: name.to_string(), specs, is_3d });
        self.current.as_ref()
    }
    pub fn open_default_device(&mut self, specs: Specs) -> Option<&Device> {
        let name = self.get_default_device_factory()?.name.clone();
        self.open_device(&name, specs)
    }
    pub fn set_device(&mut self, device: Device) { self.current = Some(device); }
    pub fn get_device(&self) -> Option<&Device> { self.current.as_ref() }
    /// The current device if it supports 3D (multichannel) playback.
    pub fn get_3d_device(&self) -> Option<&Device> {
        self.current.as_ref().filter(|d| d.is_3d)
    }
    pub fn release_device(&mut self) {
        if let Some(d) = self.current.take() {
            if let Some(c) = self.open_count.get_mut(&d.factory_name) {
                *c = c.saturating_sub(1);
            }
        }
    }
    pub fn open_count(&self, name: &str) -> usize { self.open_count.get(name).copied().unwrap_or(0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn priority_and_open() {
        let mut m = DeviceManager::new();
        m.register_device(DeviceFactory::new("Null", 0, false));
        m.register_device(DeviceFactory::new("SDL", 10, false));
        m.register_device(DeviceFactory::new("Mic", 5, true));
        assert_eq!(m.get_default_device_factory().unwrap().name, "SDL");
        assert_eq!(m.get_available_capture_device_names(), vec!["Mic"]);
        assert!(m.open_default_device(Specs::default()).is_some());
        m.release_device(); assert!(m.get_device().is_none());
    }
}
