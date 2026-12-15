//! Rust mirror of upstream `intern/cycles/scene/geometry.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/geometry.cpp";
pub const ORIGINAL_LINES: u32 = 1338;
pub const STATUS: &str = "written-partial: device update, displacement and OSL globals as plan records";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderInfo {
    pub has_displacement: bool, pub displacement_bump_only: bool,
    pub emission_sampling: bool, pub has_volume: bool, pub has_surface_bssrdf: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagUpdateEffects { pub light_mesh_rebuild: bool, pub emissive_mesh_modified: bool,
                              pub geometry_modified: bool }
impl Geometry {
    pub fn new(geometry_type: GeometryType) -> Self {
        Self { geometry_type, ..Default::default() }
    }
    pub fn clear(&mut self, preserve_shaders: bool) {
        if !preserve_shaders { self.used_shaders.clear(); }
        self.transform_applied = false;
        self.transform_negative_scaled = false;
        self.modified = true;
    }
    pub fn get_position(&self) -> Option<&[Float3]> {
        if self.position.is_empty() { None } else { Some(&self.position) }
    }
    pub fn get_position_for_write(&mut self) -> &mut Vec<Float3> {
        self.position_modified = true;
        self.modified = true;
        &mut self.position
    }
    pub fn tag_position_modified(&mut self) {
        self.position_modified = true; self.modified = true;
    }
    pub fn position_is_modified(&self) -> bool { self.position_modified }
    pub fn get_radius(&self) -> Option<&[f32]> {
        if self.radius.is_empty() { None } else { Some(&self.radius) }
    }
    pub fn get_radius_for_write(&mut self) -> &mut Vec<f32> {
        self.radius_modified = true; self.modified = true; &mut self.radius
    }
    pub fn tag_radius_modified(&mut self) { self.radius_modified = true; self.modified = true; }
    pub fn radius_is_modified(&self) -> bool { self.radius_modified }
    pub fn compute_bounds(&mut self) {
        self.bounds = BoundBox::empty();
        for p in &self.position { self.bounds.grow_point(*p); }
        for step in &self.position_motion {
            for p in step { self.bounds.grow_point(*p); }
        }
    }
    pub fn has_true_displacement(&self, shaders: &[ShaderInfo]) -> bool {
        self.used_shaders.iter().filter_map(|i| shaders.get(*i))
            .any(|s| s.has_displacement && !s.displacement_bump_only)
    }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && !self.position_motion.is_empty()
    }
    pub fn tag_update(&mut self, shaders: &[ShaderInfo], rebuild: bool) -> TagUpdateEffects {
        let mut fx = TagUpdateEffects { geometry_modified: true, ..Default::default() };
        if rebuild {
            self.need_update_rebuild = true;
            fx.light_mesh_rebuild = true;
        } else if self.used_shaders.iter().filter_map(|i| shaders.get(*i))
            .any(|s| s.emission_sampling) {
            fx.emissive_mesh_modified = true;
        }
        fx
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryUpdatePlan {
    pub device_flags: u32, pub prim_offsets: Vec<usize>, pub attr_map_offsets: Vec<usize>,
    pub total_prims: usize, pub displacement_images: Vec<usize>,
    pub volume_images: Vec<usize>, pub statistics: Vec<(String, usize)>,
}
impl GeometryManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self, flag: u32) { self.update_flags |= flag; }
    pub fn need_update(&self) -> bool { self.update_flags != GM_UPDATE_NONE }
    pub fn update_interactive_motion(&mut self, geoms: &mut [Geometry]) -> bool {
        let mut update = false;
        for g in geoms.iter_mut() {
            if g.position_motion.is_empty() { continue; }
            if g.position_motion[0] == g.position { continue; }
            g.position_motion[0] = g.position.clone();
            update = true;
        }
        if update { self.tag_update(GM_GEOMETRY_MODIFIED); }
        update
    }
    pub fn geom_calc_offset(&self, geoms: &mut [Geometry], layout: BvhLayout) -> usize {
        let mut prim = 0usize;
        let mut attr = 0usize;
        for (i, g) in geoms.iter_mut().enumerate() {
            g.index = i;
            g.prim_offset = prim;
            g.attr_map_offset = attr;
            if g.need_build_bvh(layout) { prim += g.num_prims; }
            attr += g.attribute_names.len() + 2; // entries + terminators
        }
        prim
    }
    pub fn device_update_preprocess(&mut self, geoms: &mut [Geometry],
                                    shaders: &[ShaderInfo]) -> GeometryUpdatePlan {
        let mut plan = GeometryUpdatePlan::default();
        for g in geoms.iter_mut() {
            g.has_volume = g.used_shaders.iter().filter_map(|i| shaders.get(*i))
                .any(|s| s.has_volume);
            g.has_surface_bssrdf = g.used_shaders.iter().filter_map(|i| shaders.get(*i))
                .any(|s| s.has_surface_bssrdf);
            if g.modified {
                plan.device_flags |= match g.geometry_type {
                    GeometryType::Hair => DEVICE_CURVE_DATA_MODIFIED,
                    GeometryType::PointCloud => DEVICE_POINT_DATA_MODIFIED,
                    _ => DEVICE_MESH_DATA_MODIFIED,
                };
            }
            if g.has_true_displacement(shaders) {
                plan.displacement_images.push(g.index);
            }
            if g.has_voxel_attributes() { plan.volume_images.push(g.index); }
        }
        plan.total_prims = self.geom_calc_offset(geoms, BvhLayout::Bvh2);
        plan.prim_offsets = geoms.iter().map(|g| g.prim_offset).collect();
        plan.attr_map_offsets = geoms.iter().map(|g| g.attr_map_offset).collect();
        plan
    }
    pub fn device_update(&mut self, geoms: &mut [Geometry], shaders: &[ShaderInfo])
        -> GeometryUpdatePlan {
        let plan = self.device_update_preprocess(geoms, shaders);
        for g in geoms.iter_mut() { g.modified = false; }
        self.update_flags = GM_UPDATE_NONE;
        self.need_flags_update = false;
        plan
    }
    pub fn device_free(&mut self, force_free: bool) {
        if force_free { self.update_flags = GM_UPDATE_ALL; }
        self.need_flags_update = true;
    }
    pub fn collect_statistics(&self, geoms: &[Geometry]) -> Vec<(String, usize)> {
        let count = |t: GeometryType| geoms.iter().filter(|g| g.geometry_type == t).count();
        vec![("meshes".into(), count(GeometryType::Mesh)),
             ("hair".into(), count(GeometryType::Hair)),
             ("pointclouds".into(), count(GeometryType::PointCloud)),
             ("volumes".into(), count(GeometryType::Volume)),
             ("prims".into(), geoms.iter().map(|g| g.num_prims).sum())]
    }
    pub fn displace(&self, geom: &Geometry, shaders: &[ShaderInfo]) -> bool {
        geom.has_true_displacement(shaders)
    }
    pub fn create_volume_mesh(&self, geom: &Geometry) -> bool { geom.is_volume() }
    pub fn update_osl_globals(&self, geoms: &[Geometry]) -> usize {
        geoms.iter().map(|g| g.attribute_names.len()).sum()
    }
}
pub fn update_device_flags_attribute(flags: &mut u32, kernel_type: i32, modified: bool, realloc: bool) {
    if modified { *flags |= 1u32 << (3 + kernel_type.max(0) as u32); }
    if realloc { *flags |= 1u32 << (14 + kernel_type.max(0) as u32); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn motion_and_offsets() {
        let mut g = Geometry::new(GeometryType::Mesh);
        g.motion_steps = 3;
        assert_eq!(g.motion_time(0), -1.0);
        assert_eq!(g.motion_step(-1.0), 0);
        assert_eq!(g.motion_step(0.0), 1);
        assert_eq!(g.motion_step(1.0), 1);
        let mut mgr = GeometryManager::new();
        let mut geoms = vec![Geometry { num_prims: 2, ..Default::default() },
                             Geometry { num_prims: 3, ..Default::default() }];
        let plan = mgr.device_update(&mut geoms, &[]);
        assert_eq!(plan.prim_offsets, vec![0, 2]);
        assert!(!mgr.need_update());
    }
}
