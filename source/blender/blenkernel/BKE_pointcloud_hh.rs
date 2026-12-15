//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_pointcloud.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Point cloud data-block: positions/radii, bounds caches, resize,
//! material remap, batch-cache dirty tagging.
//! Omissions: attribute storage system and BVH cache payload.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_pointcloud.hh";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
pub const BKE_POINTCLOUD_BATCH_DIRTY_ALL: i32 = 0;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointCloudType { #[default] PointCloud, GaussianSplat }
#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds3 { pub min: [f32; 3], pub max: [f32; 3] }
#[derive(Clone, Debug, Default)]
pub struct PointCloudRuntime {
    pub bounds_cache: Option<Bounds3>,
    pub bounds_with_radius_cache: Option<Bounds3>,
    pub has_bake_materials: bool,
    pub has_bvh_cache: bool,
}
#[derive(Clone, Debug)]
pub struct PointCloud {
    pub name: String,
    pub cloud_type: PointCloudType,
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    pub material_indices: Vec<i32>,
    pub attributes: HashMap<String, usize>, // name -> element count
    pub runtime: PointCloudRuntime,
    pub batch_dirty_mode: Option<i32>,
}
impl PointCloud {
    pub fn new_no_attributes(cloud_type: PointCloudType, totpoint: usize) -> Self {
        Self { name: "PointCloud".into(), cloud_type,
            positions: vec![[0.0; 3]; totpoint], radii: vec![0.01; totpoint],
            material_indices: vec![0; totpoint], attributes: HashMap::new(),
            runtime: PointCloudRuntime::default(), batch_dirty_mode: None }
    }
    pub fn add(name: &str) -> Self {
        let mut pc = Self::new_no_attributes(PointCloudType::PointCloud, 0);
        pc.name = name.into(); pc
    }
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn translate(&mut self, translation: [f32; 3]) {
        for p in &mut self.positions { for i in 0..3 { p[i] += translation[i]; } }
        self.runtime.bounds_cache = None;
        self.runtime.bounds_with_radius_cache = None;
    }
    pub fn resize(&mut self, size: usize) {
        self.positions.resize(size, [0.0; 3]);
        self.radii.resize(size, 0.01);
        self.material_indices.resize(size, 0);
        for count in self.attributes.values_mut() { *count = size; }
        self.runtime.bounds_cache = None;
        self.runtime.bounds_with_radius_cache = None;
    }
    pub fn bounds(&mut self) -> Option<Bounds3> {
        if self.runtime.bounds_cache.is_none() {
            self.runtime.bounds_cache = self.compute_bounds(false);
        }
        self.runtime.bounds_cache
    }
    pub fn bounds_with_radius(&mut self) -> Option<Bounds3> {
        if self.runtime.bounds_with_radius_cache.is_none() {
            self.runtime.bounds_with_radius_cache = self.compute_bounds(true);
        }
        self.runtime.bounds_with_radius_cache
    }
    fn compute_bounds(&self, with_radius: bool) -> Option<Bounds3> {
        if self.positions.is_empty() { return None; }
        let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for (i, p) in self.positions.iter().enumerate() {
            let r = if with_radius { self.radii.get(i).copied().unwrap_or(0.0) } else { 0.0 };
            for a in 0..3 { mn[a] = mn[a].min(p[a] - r); mx[a] = mx[a].max(p[a] + r); }
        }
        Some(Bounds3 { min: mn, max: mx })
    }
    pub fn attribute_required(&self, name: &str) -> bool {
        matches!(name, "position" | "radius") || self.attributes.contains_key(name)
    }
    pub fn material_remap(&mut self, remap: &[u32]) {
        for m in &mut self.material_indices {
            if *m >= 0 {
                if let Some(new) = remap.get(*m as usize) { *m = *new as i32; }
            }
        }
    }
    pub fn copy_parameters(&self, dst: &mut PointCloud) {
        dst.cloud_type = self.cloud_type;
        dst.attributes = self.attributes.clone();
    }
    pub fn copy_for_eval(&self) -> PointCloud { self.clone() }
    pub fn nomain_to_pointcloud(&self, dst: &mut PointCloud) {
        dst.positions = self.positions.clone();
        dst.radii = self.radii.clone();
        dst.material_indices = self.material_indices.clone();
        self.copy_parameters(dst);
    }
    pub fn batch_cache_dirty_tag(&mut self, mode: i32) { self.batch_dirty_mode = Some(mode); }
    pub fn batch_cache_free(&mut self) { self.batch_dirty_mode = None; self.runtime.has_bvh_cache = false; }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn pointcloud_ops() {
    let mut pc = PointCloud::new_no_attributes(PointCloudType::PointCloud, 2);
    pc.positions = vec![[0.0; 3], [2.0, 0.0, 0.0]];
    pc.radii = vec![0.5, 0.5];
    assert_eq!(pc.bounds().unwrap().max[0], 2.0);
    assert_eq!(pc.bounds_with_radius().unwrap().max[0], 2.5);
    pc.translate([1.0, 0.0, 0.0]);
    assert_eq!(pc.bounds().unwrap().min[0], 1.0);
    pc.material_indices = vec![0, 1];
    pc.material_remap(&[5, 6]);
    assert_eq!(pc.material_indices, vec![5, 6]);
    pc.resize(3); assert_eq!(pc.totpoint(), 3);
} }
