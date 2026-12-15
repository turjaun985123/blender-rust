//! Rust port of `intern/cycles/bvh/multi.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/multi.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// One sub-BVH inside a multi-device BVH.
#[derive(Clone, Debug, PartialEq)]
pub struct SubBvh {
    pub device: u32,
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
}

/// BVH that fans out to one sub-BVH per device.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhMulti {
    pub top_level: bool,
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
    pub sub_bvhs: Vec<SubBvh>,
}

impl BvhMulti {
    pub fn new(top_level: bool, geometry: Vec<u32>, objects: Vec<u32>) -> Self {
        Self { top_level, geometry, objects, sub_bvhs: Vec::new() }
    }
    pub fn add_sub_bvh(&mut self, device: u32) {
        self.sub_bvhs.push(SubBvh {
            device,
            geometry: self.geometry.clone(),
            objects: self.objects.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sub_bvhs_start_from_parent_lists() {
        let mut m = BvhMulti::new(false, vec![1], vec![2]);
        m.add_sub_bvh(0);
        m.add_sub_bvh(1);
        assert_eq!(m.sub_bvhs.len(), 2);
        assert_eq!(m.sub_bvhs[1].objects, vec![2]);
    }
}
