//! Rust port of `intern/cycles/device/multi/device.h`: the single factory
//! entry point that builds a device fanning work out over several
//! sub-devices. Forward-declared collaborators are name descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/multi/device.h";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

/// Types the header only forward-declares, in declaration order.
pub const FORWARD_DECLS: [&str; 4] = ["Device", "DeviceInfo", "Profiler", "Stats"];

/// Descriptor of the factory function declared by the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactoryDecl {
    pub name: &'static str,
    pub takes_headless: bool,
    pub returns_unique_device: bool,
}

/// The one declaration this header exports.
pub const DEVICE_MULTI_CREATE: FactoryDecl = FactoryDecl {
    name: "device_multi_create",
    takes_headless: true,
    returns_unique_device: true,
};

/// Stand-in for the `DeviceInfo` fields the factory actually reads: the
/// list of sub-device ids packed into the multi-device description.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MultiDeviceRequest {
    pub sub_device_ids: Vec<String>,
    pub headless: bool,
}

impl MultiDeviceRequest {
    pub fn new(sub_device_ids: Vec<String>, headless: bool) -> Self {
        Self { sub_device_ids, headless }
    }
    /// A multi device needs at least two members to be worth wrapping;
    /// a single id is served directly by that device's own factory.
    pub fn is_viable(&self) -> bool {
        self.sub_device_ids.len() >= 2
            && self.sub_device_ids.iter().all(|id| !id.trim().is_empty())
    }
    /// Duplicate ids would double-count one physical device.
    pub fn has_duplicates(&self) -> bool {
        let mut seen: Vec<&str> = Vec::new();
        for id in &self.sub_device_ids {
            if seen.contains(&id.as_str()) {
                return true;
            }
            seen.push(id.as_str());
        }
        false
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.is_viable() {
            return Err("multi device needs at least two named sub-devices");
        }
        if self.has_duplicates() {
            return Err("multi device sub-device ids must be unique");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viable_request_passes() {
        let r = MultiDeviceRequest::new(vec!["CUDA_0".into(), "CUDA_1".into()], true);
        assert!(r.validate().is_ok());
        assert_eq!(DEVICE_MULTI_CREATE.name, "device_multi_create");
    }
    #[test]
    fn single_and_duplicate_rejected() {
        assert!(MultiDeviceRequest::new(vec!["CUDA_0".into()], false).validate().is_err());
        let dup = MultiDeviceRequest::new(vec!["A".into(), "A".into()], false);
        assert!(dup.has_duplicates());
        assert!(dup.validate().is_err());
    }
}
