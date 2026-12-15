//! Rust port of `intern/cycles/bvh/optix.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/optix.cpp";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

/// Recorded lifetime action for the OptiX BVH.
#[derive(Clone, Debug, PartialEq)]
pub enum OptixAction {
    AllocateDeviceOnly { name: String },
    /// Destruction is delayed: the device frees the acceleration
    /// structure later because rendering may still be using it.
    ReleaseBvhDelayed { device: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BvhOptixLifetime {
    pub device: u32,
    pub traversable_handle: u64,
    pub top_level: bool,
    pub actions: Vec<OptixAction>,
}

impl BvhOptixLifetime {
    pub fn new(top_level: bool, device: u32) -> Self {
        let as_name = if top_level { "optix tlas" } else { "optix blas" };
        Self {
            device,
            traversable_handle: 0,
            top_level,
            actions: vec![
                OptixAction::AllocateDeviceOnly { name: as_name.to_string() },
                OptixAction::AllocateDeviceOnly { name: "optix motion transform".to_string() },
            ],
        }
    }
    pub fn destroy(&mut self) {
        self.actions.push(OptixAction::ReleaseBvhDelayed { device: self.device });
        self.traversable_handle = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destroy_defers_to_device() {
        let mut b = BvhOptixLifetime::new(true, 2);
        b.traversable_handle = 99;
        b.destroy();
        assert_eq!(b.traversable_handle, 0);
        assert!(matches!(b.actions[2], OptixAction::ReleaseBvhDelayed { device: 2 }));
    }
}
