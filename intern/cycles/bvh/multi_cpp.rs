//! Rust port of `intern/cycles/bvh/multi.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/multi.cpp";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// Sub-BVH stand-in receiving forwarded geometry replacement.
#[derive(Clone, Debug, PartialEq)]
pub struct SubBvh {
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
    pub replace_count: usize,
}

/// Multi BVH: construction stores params/geometry/objects; replacing
/// geometry forwards the new lists to every sub-BVH.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhMulti {
    pub top_level: bool,
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
    pub sub_bvhs: Vec<SubBvh>,
}

impl BvhMulti {
    pub fn new(top_level: bool, geometry: Vec<u32>, objects: Vec<u32>, sub_count: usize) -> Self {
        let sub_bvhs = (0..sub_count)
            .map(|_| SubBvh { geometry: geometry.clone(), objects: objects.clone(), replace_count: 0 })
            .collect();
        Self { top_level, geometry, objects, sub_bvhs }
    }
    pub fn replace_geometry(&mut self, geometry: Vec<u32>, objects: Vec<u32>) {
        for sub in &mut self.sub_bvhs {
            sub.geometry = geometry.clone();
            sub.objects = objects.clone();
            sub.replace_count += 1;
        }
        self.geometry = geometry;
        self.objects = objects;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replace_forwards_to_all_subs() {
        let mut m = BvhMulti::new(true, vec![1], vec![1], 3);
        m.replace_geometry(vec![9], vec![8, 7]);
        assert!(m.sub_bvhs.iter().all(|s| s.geometry == vec![9] && s.replace_count == 1));
    }
}
