//! Rust port of `intern/cycles/device/metal/bvh.h`: the Metal BVH
//! class declaration — acceleration-structure handles and the
//! BLAS/TLAS build entry points.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/bvh.h";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "BVH";
/// Acceleration structures need macOS 11; per-component motion
/// interpolation needs macOS 15.
pub const ACCEL_STRUCT_MIN_MACOS: (u32, u32) = (11, 0);
pub const PCMI_MIN_MACOS: (u32, u32) = (15, 0);

pub const OPERATIONS: [&str; 7] = [
    "build",
    "build_BLAS",
    "build_BLAS_mesh",
    "build_BLAS_hair",
    "build_BLAS_pointcloud",
    "build_TLAS",
    "set_accel_struct",
];

/// BVH descriptor mirroring the header's members. Handles are
/// stand-in ids; 0 means no structure built yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BvhMetal {
    pub accel_struct: u64,
    pub null_blas: u64,
    pub blas_array: Vec<u64>,
    pub unique_blas_array: Vec<u64>,
    pub device_id: i32,
    pub motion_blur: bool,
    pub use_pcmi: bool,
    pub extended_limits: bool,
    pub geometry_count: usize,
    pub object_count: usize,
}

impl BvhMetal {
    pub fn new(device_id: i32, geometry_count: usize, object_count: usize) -> Self {
        Self { device_id, geometry_count, object_count, ..Self::default() }
    }
    pub fn set_accel_struct(&mut self, new_accel_struct: u64) {
        self.accel_struct = new_accel_struct;
    }
    pub fn is_built(&self) -> bool {
        self.accel_struct != 0
    }
    /// A TLAS build needs one BLAS slot per object, with the null
    /// BLAS standing in for geometries without one.
    pub fn blas_slots_needed(&self) -> usize {
        self.object_count
    }
    pub fn unique_blas_count(&self) -> usize {
        self.unique_blas_array.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut bvh = BvhMetal::new(0, 3, 5);
        assert!(!bvh.is_built());
        bvh.set_accel_struct(9);
        assert!(bvh.is_built());
        assert_eq!(bvh.blas_slots_needed(), 5);
        bvh.unique_blas_array = vec![1, 2];
        assert_eq!(bvh.unique_blas_count(), 2);
        assert_eq!(OPERATIONS.len(), 7);
        assert_eq!(ACCEL_STRUCT_MIN_MACOS, (11, 0));
    }
}
