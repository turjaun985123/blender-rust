//! Rust port of `intern/cycles/bvh/hiprt.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/hiprt.h";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Axis-aligned box stand-in for custom-primitive bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Device-memory descriptor recorded instead of a real allocation.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceVectorDesc {
    pub name: &'static str,
    pub read_only: bool,
    pub element_count: usize,
}

impl DeviceVectorDesc {
    pub fn new(name: &'static str) -> Self {
        Self { name, read_only: true, element_count: 0 }
    }
    pub fn free(&mut self) {
        self.element_count = 0;
    }
}

/// HIPRT acceleration-structure state: geometry handle plus the three
/// read-only device buffers (custom bounds, triangle indices, vertices).
#[derive(Clone, Debug, PartialEq)]
pub struct BvhHiprt {
    pub top_level: bool,
    pub hiprt_geom: Option<u64>,
    pub has_triangle_mesh: bool,
    pub has_custom_prim_aabb: bool,
    pub custom_primitive_bound: DeviceVectorDesc,
    pub triangle_index: DeviceVectorDesc,
    pub vertex_data: DeviceVectorDesc,
    pub device: u32,
    pub released: bool,
}

impl BvhHiprt {
    pub fn new(top_level: bool, device: u32) -> Self {
        Self {
            top_level,
            hiprt_geom: None,
            has_triangle_mesh: false,
            has_custom_prim_aabb: false,
            custom_primitive_bound: DeviceVectorDesc::new("Custom Primitive Bound"),
            triangle_index: DeviceVectorDesc::new("HIPRT Triangle Index"),
            vertex_data: DeviceVectorDesc::new("vertex_data"),
            device,
            released: false,
        }
    }
    pub fn is_tlas(&self) -> bool {
        self.top_level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tlas_and_buffer_names() {
        let b = BvhHiprt::new(true, 3);
        assert!(b.is_tlas());
        assert_eq!(b.triangle_index.name, "HIPRT Triangle Index");
        assert!(b.custom_primitive_bound.read_only);
    }
}
