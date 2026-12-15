//! Rust port of `intern/cycles/device/hiprt/device_impl.h`: the
//! HIP-RT device declaration — context, function table, scene, and
//! the instance-mapping buffers passed to traversal.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hiprt/device_impl.h";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "HIPDevice";
pub const FORWARD_DECLS: [&str; 6] =
    ["Mesh", "Hair", "PointCloud", "Geometry", "Object", "BVHHIPRT"];

/// Intersection filter functions in the HIP-RT function table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterFunction {
    Closest = 0,
    Shadows,
    Local,
    Volume,
}

impl FilterFunction {
    pub const COUNT: usize = 4;
    pub fn all() -> [Self; 4] {
        [Self::Closest, Self::Shadows, Self::Local, Self::Volume]
    }
}

/// Primitive kinds with their own BLAS preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveType {
    Triangle = 0,
    Curve,
    MotionTriangle,
    Point,
}

impl PrimitiveType {
    pub const COUNT: usize = 4;
    /// Curves, points and motion triangles are custom primitives
    /// described by AABB lists; plain triangles use a triangle mesh.
    pub fn is_custom(&self) -> bool {
        *self != Self::Triangle
    }
}

pub const OPERATIONS: [&str; 12] = [
    "is_supported",
    "get_bvh_layout_mask",
    "gpu_queue_create",
    "compile_kernel_get_common_cflags",
    "compile_kernel",
    "load_kernels",
    "const_copy_to",
    "build_bvh",
    "release_bvh",
    "prepare_triangle_blas",
    "prepare_curve_blas",
    "prepare_point_blas",
];

/// Sizes of the scene buffers the device owns. The mapping buffers
/// exist because HIP-RT instance ids need not match Cycles object
/// ids when a geometry has no BLAS.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneBuffers {
    pub prim_visibility: usize,
    pub instance_transform_matrix: usize,
    pub transform_headers: usize,
    pub user_instance_id: usize,
    pub hiprt_blas_ptr: usize,
    pub blas_ptr: usize,
}

impl SceneBuffers {
    pub fn total_elements(&self) -> usize {
        self.prim_visibility
            + self.instance_transform_matrix
            + self.transform_headers
            + self.user_instance_id
            + self.hiprt_blas_ptr
            + self.blas_ptr
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Device descriptor mirroring the header's members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HiprtDevice {
    pub hiprt_context: u64,
    pub hiprt_module: u64,
    pub scene: u64,
    pub functions_table: u64,
    pub global_stack_count: i32,
    pub scratch_buffer_size: usize,
    pub stale_bvh_count: usize,
    pub use_motion_blur: bool,
    pub buffers: SceneBuffers,
}

impl HiprtDevice {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get_hiprt_context(&self) -> u64 {
        self.hiprt_context
    }
    pub fn is_initialised(&self) -> bool {
        self.hiprt_context != 0 && self.functions_table != 0
    }
    /// Function-table dimensions: primitive types by filter functions.
    pub fn function_table_size() -> (usize, usize) {
        (PrimitiveType::COUNT, FilterFunction::COUNT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor() {
        let mut device = HiprtDevice::new();
        assert!(!device.is_initialised());
        device.hiprt_context = 1;
        device.functions_table = 2;
        assert!(device.is_initialised());
        assert_eq!(device.get_hiprt_context(), 1);
        assert_eq!(HiprtDevice::function_table_size(), (4, 4));
        assert!(!PrimitiveType::Triangle.is_custom());
        assert!(PrimitiveType::MotionTriangle.is_custom());
        assert_eq!(FilterFunction::all().len(), 4);
        device.buffers.prim_visibility = 3;
        device.buffers.blas_ptr = 4;
        assert_eq!(device.buffers.total_elements(), 7);
        device.buffers.clear();
        assert_eq!(device.buffers.total_elements(), 0);
    }
}
