//! Rust port of `intern/cycles/bvh/optix.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/optix.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

/// Device-only memory block descriptor (acceleration-structure data or
/// motion-transform data), recorded instead of allocated.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceOnlyMemory {
    pub name: String,
    pub size: usize,
    pub host_visible: bool,
}

impl DeviceOnlyMemory {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), size: 0, host_visible: false }
    }
}

/// OptiX BVH state: traversable handle plus the two device buffers.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhOptix {
    pub device: u32,
    pub traversable_handle: u64,
    pub as_data: DeviceOnlyMemory,
    pub motion_transform_data: DeviceOnlyMemory,
    pub top_level: bool,
}

impl BvhOptix {
    pub fn new(top_level: bool, device: u32) -> Self {
        Self {
            device,
            traversable_handle: 0,
            as_data: DeviceOnlyMemory::new(if top_level { "optix tlas" } else { "optix blas" }),
            motion_transform_data: DeviceOnlyMemory::new("optix motion transform"),
            top_level,
        }
    }
    pub fn is_built(&self) -> bool {
        self.traversable_handle != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_names_follow_level() {
        assert_eq!(BvhOptix::new(true, 0).as_data.name, "optix tlas");
        assert_eq!(BvhOptix::new(false, 0).as_data.name, "optix blas");
        assert!(!BvhOptix::new(false, 0).is_built());
    }
}
