//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_object_types.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! `ObjectRuntime`: evaluated-object runtime data.
//! Omissions: pointer payloads (data_eval, geometry set, sculpt
//! session, temp mesh/curve) are presence flags / ids.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_object_types.hh";
pub const ORIGINAL_LINES: u32 = 151;
pub const STATUS: &str = "written-partial";


pub type Mat4 = [[f32; 4]; 4];
pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds3 { pub min: [f32; 3], pub max: [f32; 3] }
impl Bounds3 {
    pub fn center(&self) -> [f32; 3] {
        [(self.min[0]+self.max[0])/2.0, (self.min[1]+self.max[1])/2.0, (self.min[2]+self.max[2])/2.0]
    }
    pub fn dimensions(&self) -> [f32; 3] {
        [self.max[0]-self.min[0], self.max[1]-self.min[1], self.max[2]-self.min[2]]
    }
}
#[derive(Clone, Debug)]
pub struct ObjectRuntime {
    pub object_to_world: Mat4,
    pub world_to_object: Mat4,
    pub last_data_mask: u64,
    pub last_need_mapping: bool,
    pub is_draw_dupli_reference_tmp_object: bool,
    pub parent_display_origin: [f32; 3],
    pub select_id: i32,
    pub is_data_eval_owned: bool,
    pub bounds_eval: Option<Bounds3>,
    pub has_data_orig: bool,
    pub has_data_eval: bool,
    pub has_geometry_set_eval: bool,
    pub contained_geometry_types: u16,
    pub has_object_as_temp_mesh: bool,
    pub has_pose_backup: bool,
    pub pose_bones_generation_count: u64,
    pub has_object_as_temp_curve: bool,
    pub has_curve_cache: bool,
    pub local_collections_bits: u16,
    pub crazyspace_deform_imats: Vec<[[f32; 3]; 3]>,
    pub crazyspace_deform_cos: Vec<[f32; 3]>,
    pub last_update_transform: u64,
    pub last_update_geometry: u64,
    pub last_update_shading: u64,
    pub has_sculpt_session: bool,
}
impl Default for ObjectRuntime {
    fn default() -> Self {
        Self { object_to_world: mat4_identity(), world_to_object: mat4_identity(),
            last_data_mask: 0, last_need_mapping: false,
            is_draw_dupli_reference_tmp_object: false, parent_display_origin: [0.0; 3],
            select_id: -1, is_data_eval_owned: false, bounds_eval: None,
            has_data_orig: false, has_data_eval: false, has_geometry_set_eval: false,
            contained_geometry_types: 0, has_object_as_temp_mesh: false,
            has_pose_backup: false, pose_bones_generation_count: 0,
            has_object_as_temp_curve: false, has_curve_cache: false,
            local_collections_bits: 0, crazyspace_deform_imats: Vec::new(),
            crazyspace_deform_cos: Vec::new(), last_update_transform: 0,
            last_update_geometry: 0, last_update_shading: 0, has_sculpt_session: false }
    }
}
impl ObjectRuntime {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn contains_geometry_type(&self, type_bit: u16) -> bool {
        self.contained_geometry_types & type_bit != 0
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn defaults() {
    let rt = ObjectRuntime::default();
    assert_eq!(rt.select_id, -1);
    assert_eq!(rt.object_to_world[0][0], 1.0);
} }
