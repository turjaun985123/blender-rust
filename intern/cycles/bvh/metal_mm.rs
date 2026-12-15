//! Rust port of `intern/cycles/bvh/metal.mm` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/metal.mm";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Recorded construction of the Metal BVH implementation object.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhMetal {
    pub top_level: bool,
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
    pub device: u32,
}

impl BvhMetal {
    pub fn new(top_level: bool, geometry: Vec<u32>, objects: Vec<u32>, device: u32) -> Self {
        Self { top_level, geometry, objects, device }
    }
}

/// The whole translation unit: forward params/geometry/objects/device
/// into the Metal BVH constructor and return it.
pub fn bvh_metal_create(
    top_level: bool,
    geometry: Vec<u32>,
    objects: Vec<u32>,
    device: u32,
) -> BvhMetal {
    BvhMetal::new(top_level, geometry, objects, device)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_forwards_arguments() {
        let b = bvh_metal_create(true, vec![1, 2], vec![3], 7);
        assert_eq!(b.geometry, vec![1, 2]);
        assert_eq!(b.device, 7);
    }
}
