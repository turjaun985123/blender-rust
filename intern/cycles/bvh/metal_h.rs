//! Rust port of `intern/cycles/bvh/metal.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/metal.h";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// Parameters handed to the Metal BVH factory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MetalBvhRequest {
    pub top_level: bool,
    pub geometry_count: usize,
    pub object_count: usize,
    pub device: u32,
}

/// Result of the factory: an opaque BVH handle plus its flavour tag.
#[derive(Clone, Debug, PartialEq)]
pub struct MetalBvhHandle {
    pub id: u64,
    pub top_level: bool,
    pub device: u32,
}

/// Declaration of the Metal BVH creation entry point; the definition
/// lives in the Objective-C++ translation unit mirrored alongside.
pub fn bvh_metal_create(request: &MetalBvhRequest, next_id: u64) -> MetalBvhHandle {
    MetalBvhHandle { id: next_id, top_level: request.top_level, device: request.device }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn factory_echoes_request() {
        let req = MetalBvhRequest { top_level: true, geometry_count: 2, object_count: 3, device: 5 };
        let h = bvh_metal_create(&req, 42);
        assert_eq!(h.id, 42);
        assert!(h.top_level);
    }
}
