//! Rust mirror of upstream `intern/cycles/scene/geometry_bvh.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/geometry_bvh.cpp";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: BVH construction/refit as plan records";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn empty() -> Self {
        Self { min: Float3::splat(f32::MAX), max: Float3::splat(f32::MIN) }
    }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y), self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y), self.max.z.max(p.z));
    }
    pub fn grow(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
}
pub const DEVICE_CURVE_DATA_MODIFIED: u32 = 1 << 0;
pub const DEVICE_MESH_DATA_MODIFIED: u32 = 1 << 1;
pub const DEVICE_POINT_DATA_MODIFIED: u32 = 1 << 2;
pub const ATTR_FLOAT_MODIFIED: u32 = 1 << 3;
pub const ATTR_FLOAT2_MODIFIED: u32 = 1 << 4;
pub const ATTR_FLOAT3_MODIFIED: u32 = 1 << 5;
pub const ATTR_FLOAT4_MODIFIED: u32 = 1 << 6;
pub const ATTR_UCHAR4_MODIFIED: u32 = 1 << 7;
pub const ATTR_NORMAL_MODIFIED: u32 = 1 << 8;
pub const ATTR_QUATERNION_MODIFIED: u32 = 1 << 9;
pub const ATTR_SPHERICAL_HARMONICS_REST_MODIFIED: u32 = 1 << 10;
pub const CURVE_DATA_NEED_REALLOC: u32 = 1 << 11;
pub const MESH_DATA_NEED_REALLOC: u32 = 1 << 12;
pub const POINT_DATA_NEED_REALLOC: u32 = 1 << 13;
pub const ATTR_FLOAT_NEEDS_REALLOC: u32 = 1 << 14;
pub const ATTR_FLOAT2_NEEDS_REALLOC: u32 = 1 << 15;
pub const ATTR_FLOAT3_NEEDS_REALLOC: u32 = 1 << 16;
pub const ATTR_FLOAT4_NEEDS_REALLOC: u32 = 1 << 17;
pub const ATTR_UCHAR4_NEEDS_REALLOC: u32 = 1 << 18;
pub const ATTR_NORMAL_NEEDS_REALLOC: u32 = 1 << 19;
pub const ATTR_QUATERNION_NEEDS_REALLOC: u32 = 1 << 20;
pub const ATTR_SPHERICAL_HARMONICS_REST_NEEDS_REALLOC: u32 = 1 << 21;
pub const ATTRS_NEED_REALLOC: u32 = ATTR_FLOAT_NEEDS_REALLOC | ATTR_FLOAT2_NEEDS_REALLOC
    | ATTR_FLOAT3_NEEDS_REALLOC | ATTR_FLOAT4_NEEDS_REALLOC | ATTR_UCHAR4_NEEDS_REALLOC
    | ATTR_NORMAL_NEEDS_REALLOC | ATTR_QUATERNION_NEEDS_REALLOC
    | ATTR_SPHERICAL_HARMONICS_REST_NEEDS_REALLOC;
pub const DEVICE_MESH_DATA_NEEDS_REALLOC: u32 = MESH_DATA_NEED_REALLOC | ATTRS_NEED_REALLOC;
pub const DEVICE_POINT_DATA_NEEDS_REALLOC: u32 = POINT_DATA_NEED_REALLOC | ATTRS_NEED_REALLOC;
pub const DEVICE_CURVE_DATA_NEEDS_REALLOC: u32 = CURVE_DATA_NEED_REALLOC | ATTRS_NEED_REALLOC;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GeometryType { #[default] Mesh = 0, Hair = 1, Volume = 2, PointCloud = 3,
    AreaLight = 4, BackgroundLight = 5, PointLight = 6, SpotLight = 7, SunLight = 8 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BvhLayout { #[default] Bvh2, Optix, MultiOptix, Metal, MultiOptixEmbree,
    MultiMetal, MultiMetalEmbree, Hiprt, MultiHiprt, MultiHiprtEmbree,
    EmbreeGpu, MultiEmbreeGpu, MultiEmbreeGpuEmbree }
impl BvhLayout {
    pub fn needs_own_bvh(self) -> bool { self != BvhLayout::Bvh2 }
    pub fn name(self) -> &'static str {
        match self { Self::Bvh2 => "bvh2", Self::Optix => "optix", Self::Metal => "metal",
                     Self::Hiprt => "hiprt", _ => "multi" }
    }
}
pub const GEOMETRY_NODE_TYPE: &str = "geometry_base";
pub const GEOMETRY_SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("motion_steps", "Motion Steps", "uint", "0"),
    ("use_motion_blur", "Use Motion Blur", "boolean", "false"),
    ("used_shaders", "Shaders", "node_array:Shader", "[]"),
];
pub const MAX_MOTION_STEPS: u32 = 129;
#[derive(Clone, Debug, PartialEq)]
pub struct Geometry {
    pub name: String, pub geometry_type: GeometryType,
    pub attribute_names: Vec<String>, pub voxel_attribute: bool,
    pub position: Vec<Float3>, pub position_motion: Vec<Vec<Float3>>,
    pub position_modified: bool, pub radius: Vec<f32>, pub radius_modified: bool,
    pub used_shaders: Vec<usize>, pub bounds: BoundBox,
    pub transform_applied: bool, pub transform_negative_scaled: bool,
    pub motion_steps: u32, pub use_motion_blur: bool,
    pub attr_map_offset: usize, pub prim_offset: usize,
    pub has_volume: bool, pub has_surface_bssrdf: bool,
    pub need_update_rebuild: bool, pub need_update_bvh_for_offset: bool,
    pub index: usize, pub modified: bool, pub num_prims: usize,
}
impl Default for Geometry {
    fn default() -> Self { Self { name: String::new(), geometry_type: GeometryType::Mesh,
        attribute_names: Vec::new(), voxel_attribute: false, position: Vec::new(),
        position_motion: Vec::new(), position_modified: false, radius: Vec::new(),
        radius_modified: false, used_shaders: Vec::new(), bounds: BoundBox::empty(),
        transform_applied: false, transform_negative_scaled: false, motion_steps: 0,
        use_motion_blur: false, attr_map_offset: 0, prim_offset: 0, has_volume: false,
        has_surface_bssrdf: false, need_update_rebuild: false,
        need_update_bvh_for_offset: false, index: 0, modified: true, num_prims: 0 } }
}
impl Geometry {
    pub fn is_mesh(&self) -> bool { self.geometry_type == GeometryType::Mesh }
    pub fn is_hair(&self) -> bool { self.geometry_type == GeometryType::Hair }
    pub fn is_pointcloud(&self) -> bool { self.geometry_type == GeometryType::PointCloud }
    pub fn is_volume(&self) -> bool { self.geometry_type == GeometryType::Volume }
    pub fn is_light(&self) -> bool {
        matches!(self.geometry_type, GeometryType::AreaLight | GeometryType::PointLight
                 | GeometryType::SpotLight | GeometryType::SunLight
                 | GeometryType::BackgroundLight)
    }
    pub fn is_instanced(&self) -> bool { !self.transform_applied || self.has_surface_bssrdf }
    pub fn need_build_bvh(&self, layout: BvhLayout) -> bool {
        self.is_instanced() || layout.needs_own_bvh()
    }
    pub fn has_voxel_attributes(&self) -> bool { self.voxel_attribute }
    pub fn motion_time(&self, step: u32) -> f32 {
        if self.motion_steps > 1 {
            2.0 * step as f32 / (self.motion_steps - 1) as f32 - 1.0
        } else { 0.0 }
    }
    pub fn motion_step(&self, time: f32) -> i32 {
        if self.motion_steps > 1 {
            let mut attr_step = 0i32;
            for step in 0..self.motion_steps {
                if self.motion_time(step) == time { return attr_step; }
                if step != self.motion_steps / 2 { attr_step += 1; }
            }
        }
        -1
    }
}
pub const GM_UV_PASS_NEEDED: u32 = 1 << 0;
pub const GM_MOTION_PASS_NEEDED: u32 = 1 << 1;
pub const GM_GEOMETRY_MODIFIED: u32 = 1 << 2;
pub const GM_OBJECT_MANAGER: u32 = 1 << 3;
pub const GM_MESH_ADDED: u32 = 1 << 4;
pub const GM_MESH_REMOVED: u32 = 1 << 5;
pub const GM_HAIR_ADDED: u32 = 1 << 6;
pub const GM_HAIR_REMOVED: u32 = 1 << 7;
pub const GM_SHADER_ATTRIBUTE_MODIFIED: u32 = 1 << 8;
pub const GM_SHADER_DISPLACEMENT_MODIFIED: u32 = 1 << 9;
pub const GM_TRANSFORM_MODIFIED: u32 = 1 << 10;
pub const GM_VISIBILITY_MODIFIED: u32 = 1 << 11;
pub const GM_POINT_ADDED: u32 = 1 << 12;
pub const GM_POINT_REMOVED: u32 = 1 << 13;
pub const GM_VOLUME_MODIFIED: u32 = 1 << 14;
pub const GM_GEOMETRY_ADDED: u32 = GM_MESH_ADDED | GM_HAIR_ADDED | GM_POINT_ADDED;
pub const GM_GEOMETRY_REMOVED: u32 = GM_MESH_REMOVED | GM_HAIR_REMOVED | GM_POINT_REMOVED;
pub const GM_UPDATE_ALL: u32 = !0;
pub const GM_UPDATE_NONE: u32 = 0;
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryManager { pub update_flags: u32, pub need_flags_update: bool }
impl Default for GeometryManager {
    fn default() -> Self { Self { update_flags: GM_UPDATE_ALL, need_flags_update: true } }
}

pub const PATH_RAY_VISIBILITY_OBJECT_ALL: u32 = ((1 << 7) - 1) | (1 << 7);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BvhType { #[default] Static, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhParams {
    pub top_level: bool, pub use_spatial_split: bool, pub use_compact_structure: bool,
    pub layout: BvhLayout, pub use_unaligned_nodes: bool,
    pub num_motion_triangle_steps: u32, pub num_motion_curve_steps: u32,
    pub num_motion_point_steps: u32, pub bvh_type: BvhType, pub curve_subdivisions: u32,
}
impl Default for BvhParams {
    fn default() -> Self { Self { top_level: false, use_spatial_split: false,
        use_compact_structure: false, layout: BvhLayout::Bvh2, use_unaligned_nodes: false,
        num_motion_triangle_steps: 0, num_motion_curve_steps: 0, num_motion_point_steps: 0,
        bvh_type: BvhType::Static, curve_subdivisions: 0 } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneParams {
    pub bvh_layout: BvhLayout, pub use_bvh_spatial_split: bool,
    pub use_bvh_compact_structure: bool, pub use_bvh_unaligned_nodes: bool,
    pub num_bvh_time_steps: u32, pub bvh_type: BvhType, pub curve_subdivisions: u32,
}
impl Default for SceneParams {
    fn default() -> Self { Self { bvh_layout: BvhLayout::Bvh2, use_bvh_spatial_split: false,
        use_bvh_compact_structure: false, use_bvh_unaligned_nodes: false,
        num_bvh_time_steps: 0, bvh_type: BvhType::Static, curve_subdivisions: 0 } }
}
pub fn best_bvh_layout(requested: BvhLayout, supported_mask: u32) -> BvhLayout {
    if supported_mask & (1u32 << (requested as u32)) != 0 { requested } else { BvhLayout::Bvh2 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BvhBuildPlan {
    pub message: String, pub status: String, pub refit: bool, pub params: BvhParams,
    pub object_visibility: u32, pub object_shadow_catcher: bool,
}
impl Geometry {
    pub fn compute_bvh(&mut self, params: &SceneParams, layout_mask: u32,
                       have_curves: bool, has_existing_bvh: bool,
                       cancelled: bool, n: usize, total: usize) -> Option<BvhBuildPlan> {
        if cancelled { return None; }
        self.bounds = BoundBox::empty();
        for p in &self.position { self.bounds.grow_point(*p); }
        let layout = best_bvh_layout(params.bvh_layout, layout_mask);
        let plan = if self.need_build_bvh(layout) {
            let message = if self.name.is_empty() {
                format!("Updating Geometry BVH {}/{}", n + 1, total)
            } else {
                format!("Updating Geometry BVH {} {}/{}", self.name, n + 1, total)
            };
            let refit = has_existing_bvh && !self.need_update_rebuild
                && params.bvh_type == BvhType::Dynamic;
            Some(BvhBuildPlan { message,
                status: if refit { "Refitting BVH".into() } else { "Building BVH".into() },
                refit,
                params: BvhParams { top_level: false,
                    use_spatial_split: params.use_bvh_spatial_split,
                    use_compact_structure: params.use_bvh_compact_structure, layout,
                    use_unaligned_nodes: have_curves && params.use_bvh_unaligned_nodes,
                    num_motion_triangle_steps: params.num_bvh_time_steps,
                    num_motion_curve_steps: params.num_bvh_time_steps,
                    num_motion_point_steps: params.num_bvh_time_steps,
                    bvh_type: params.bvh_type, curve_subdivisions: params.curve_subdivisions },
                object_visibility: PATH_RAY_VISIBILITY_OBJECT_ALL,
                object_shadow_catcher: true })
        } else { None };
        self.need_update_rebuild = false;
        self.need_update_bvh_for_offset = false;
        plan
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedBvh {
    pub nodes: Vec<[i32; 4]>, pub leaf_nodes: Vec<[i32; 4]>, pub object_node: Vec<i32>,
    pub prim_type: Vec<i32>, pub prim_visibility: Vec<u32>, pub prim_index: Vec<i32>,
    pub prim_object: Vec<i32>, pub prim_time: Vec<[f32; 2]>, pub root_index: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneBvhPlan {
    pub params: BvhParams, pub can_refit: bool, pub root: i32,
    pub use_bvh_steps: bool, pub curve_subdivisions: u32, pub copy_arrays: Vec<&'static str>,
}
impl GeometryManager {
    pub fn device_update_bvh(&self, params: &SceneParams, layout_mask: u32,
                             have_curves: bool, has_existing_bvh: bool,
                             pack: &PackedBvh) -> SceneBvhPlan {
        let layout = best_bvh_layout(params.bvh_layout, layout_mask);
        let can_refit = has_existing_bvh && params.bvh_type == BvhType::Dynamic
            && matches!(layout, BvhLayout::Optix | BvhLayout::Metal);
        let has_bvh2 = layout == BvhLayout::Bvh2;
        let mut copy = Vec::new();
        if has_bvh2 {
            if !pack.nodes.is_empty() { copy.push("bvh_nodes"); }
            if !pack.leaf_nodes.is_empty() { copy.push("bvh_leaf_nodes"); }
            if !pack.object_node.is_empty() { copy.push("object_node"); }
            if !pack.prim_type.is_empty() { copy.push("prim_type"); }
            if !pack.prim_visibility.is_empty() { copy.push("prim_visibility"); }
            if !pack.prim_index.is_empty() { copy.push("prim_index"); }
            if !pack.prim_object.is_empty() { copy.push("prim_object"); }
            if !pack.prim_time.is_empty() { copy.push("prim_time"); }
        }
        SceneBvhPlan {
            params: BvhParams { top_level: true,
                use_spatial_split: params.use_bvh_spatial_split,
                use_compact_structure: false, layout,
                use_unaligned_nodes: have_curves && params.use_bvh_unaligned_nodes,
                num_motion_triangle_steps: params.num_bvh_time_steps,
                num_motion_curve_steps: params.num_bvh_time_steps,
                num_motion_point_steps: params.num_bvh_time_steps,
                bvh_type: params.bvh_type, curve_subdivisions: params.curve_subdivisions },
            can_refit,
            root: if has_bvh2 { pack.root_index } else { -1 },
            use_bvh_steps: params.num_bvh_time_steps != 0,
            curve_subdivisions: params.curve_subdivisions,
            copy_arrays: copy,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn build_and_refit_plans() {
        let mut g = Geometry::default();
        g.position = vec![Float3::default(), Float3::splat(1.0)];
        let params = SceneParams { bvh_type: BvhType::Dynamic, ..Default::default() };
        let plan = g.compute_bvh(&params, !0, false, true, false, 0, 1).unwrap();
        assert!(plan.refit && plan.object_shadow_catcher);
        assert_eq!(plan.object_visibility, PATH_RAY_VISIBILITY_OBJECT_ALL);
        let mgr = GeometryManager::default();
        let pack = PackedBvh { nodes: vec![[0; 4]], root_index: 0, ..Default::default() };
        let scene = mgr.device_update_bvh(&params, !0, false, false, &pack);
        assert_eq!(scene.root, 0);
        assert_eq!(scene.copy_arrays, vec!["bvh_nodes"]);
    }
}
