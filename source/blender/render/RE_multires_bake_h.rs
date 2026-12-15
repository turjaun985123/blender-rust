//! Conversion of `source/blender/render/RE_multires_bake.h`: multires
//! bake job description and its progress/stop reporting. The SubdivCCG
//! bake itself is a stand-in callback; job state and image bookkeeping
//! are real.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_multires_bake.h";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str =
    "written-partial: multires/SubdivCCG displacement and normal baking are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeType { Normals, Displacement, Ao, VectorDisplacement }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMarginType { AdjacentFaces, Extend }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeSpace { Camera, World, Object, Tangent }

#[derive(Clone, Debug)]
pub struct MultiresBakeRender {
    pub base_mesh_id: Option<i64>,
    pub multires_modifier_id: Option<i64>,
    pub bake_margin: i32,
    pub bake_margin_type: BakeMarginType,
    pub bake_type: BakeType,
    pub displacement_space: BakeSpace,
    /// Displacement vs the base mesh (true) or vs the bake-level
    /// multires subdivided to the final level (false).
    pub use_low_resolution_mesh: bool,
    /// Material-aligned image ids (per-face bake image), -1 = none.
    pub ob_image: Vec<i64>,
    /// Deduplicated set of images actually baked into.
    pub images: HashSet<i64>,
    pub num_total_objects: i32,
    pub num_baked_objects: i32,
    pub stop: bool,
    pub do_update: bool,
    pub progress: f32,
}
impl Default for MultiresBakeRender {
    fn default() -> Self {
        MultiresBakeRender { base_mesh_id: None, multires_modifier_id: None,
            bake_margin: 0, bake_margin_type: BakeMarginType::AdjacentFaces,
            bake_type: BakeType::Normals,
            displacement_space: BakeSpace::Object,
            use_low_resolution_mesh: false, ob_image: Vec::new(),
            images: HashSet::new(), num_total_objects: 0,
            num_baked_objects: 0, stop: false, do_update: false,
            progress: 0.0 }
    }
}
impl MultiresBakeRender {
    pub fn is_ready(&self) -> bool {
        self.base_mesh_id.is_some() && self.multires_modifier_id.is_some()
    }
    /// Register a material's bake image; returns true if newly added to
    /// the deduplicated set.
    pub fn add_material_image(&mut self, material: usize, image_id: i64) -> bool {
        if material >= self.ob_image.len() {
            self.ob_image.resize(material + 1, -1);
        }
        self.ob_image[material] = image_id;
        image_id >= 0 && self.images.insert(image_id)
    }
    pub fn image_for_material(&self, material: usize) -> Option<i64> {
        self.ob_image.get(material).copied().filter(|id| *id >= 0)
    }
    fn refresh_progress(&mut self) {
        self.progress = if self.num_total_objects > 0 {
            self.num_baked_objects as f32 / self.num_total_objects as f32
        } else { 0.0 };
        self.do_update = true;
    }
    /// Bake every object through `bake_one`, honouring the stop flag
    /// between objects and reporting progress after each.
    pub fn bake_images(&mut self, mut bake_one: impl FnMut(&mut Self, i32) -> bool) -> bool {
        if !self.is_ready() { return false; }
        self.num_baked_objects = 0;
        self.refresh_progress();
        for i in 0..self.num_total_objects {
            if self.stop { return false; }
            if !bake_one(self, i) { return false; }
            self.num_baked_objects += 1;
            self.refresh_progress();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn images_deduplicate_across_materials() {
        let mut b = MultiresBakeRender::default();
        assert!(b.add_material_image(0, 42));
        assert!(!b.add_material_image(1, 42));
        assert!(b.add_material_image(2, 43));
        assert_eq!(b.images.len(), 2);
        assert_eq!(b.image_for_material(1), Some(42));
        assert_eq!(b.image_for_material(9), None);
    }
    #[test]
    fn bake_stops_and_reports_progress() {
        let mut b = MultiresBakeRender { base_mesh_id: Some(1),
            multires_modifier_id: Some(2), num_total_objects: 4,
            ..Default::default() };
        let ok = b.bake_images(|job, i| { if i == 2 { job.stop = true; } true });
        assert!(!ok);
        assert_eq!(b.num_baked_objects, 3);
        assert!((b.progress - 0.75).abs() < 1e-6);
        let mut unready = MultiresBakeRender::default();
        assert!(!unready.bake_images(|_, _| true));
    }
}
