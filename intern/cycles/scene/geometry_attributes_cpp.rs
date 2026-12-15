//! Rust mirror of upstream `intern/cycles/scene/geometry_attributes.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/geometry_attributes.cpp";
pub const ORIGINAL_LINES: u32 = 811;
pub const STATUS: &str = "written-partial: SVM/OSL attribute packing as map/table plan records";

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

pub const ATTR_PRIM_TYPES: usize = 2;
pub const ATTR_ELEMENT_VOXEL: u32 = 1 << 7;
pub const NODE_ATTR_FLOAT: u8 = 0;
pub const NODE_ATTR_FLOAT2: u8 = 1;
pub const NODE_ATTR_FLOAT3: u8 = 2;
pub const NODE_ATTR_FLOAT4: u8 = 3;
pub const NODE_ATTR_RGBA: u8 = 4;
pub const NODE_ATTR_MATRIX: u8 = 5;
pub const NODE_ATTR_QUATERNION: u8 = 6;
pub const NODE_ATTR_SPHERICAL_HARMONICS_REST: u8 = 7;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypeDesc { #[default] Float, Color, Point, Vector, Normal, Matrix, Float2, Float4,
    Rgba, Quaternion, PackedSphericalHarmonicsRest }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttributeDescriptor { pub element: u32, pub ty: u8, pub offset: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeRequest {
    pub name: String, pub std: i32, pub ty: TypeDesc, pub desc: AttributeDescriptor,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderAttributes {
    pub by_name: Vec<String>, pub by_std: Vec<i32>,
    pub global_by_name: Vec<String>, pub global_by_std: Vec<i32>,
}
impl Geometry {
    pub fn need_attribute_std(&self, std: i32, global_std: &[i32],
                              shaders: &[ShaderAttributes]) -> bool {
        if std == 0 { return false; }
        if global_std.contains(&std) { return true; }
        self.used_shaders.iter().filter_map(|i| shaders.get(*i))
            .any(|s| s.by_std.contains(&std))
    }
    pub fn need_attribute_name(&self, name: &str, shaders: &[ShaderAttributes]) -> bool {
        if name.is_empty() { return false; }
        if shaders.iter().any(|s| s.global_by_name.iter().any(|n| n == name)) { return true; }
        self.used_shaders.iter().filter_map(|i| shaders.get(*i))
            .any(|s| s.by_name.iter().any(|n| n == name))
    }
    pub fn needed_attributes(&self, requests: &[Vec<AttributeRequest>])
        -> Vec<AttributeRequest> {
        let mut out: Vec<AttributeRequest> = Vec::new();
        for i in &self.used_shaders {
            if let Some(reqs) = requests.get(*i) {
                for r in reqs {
                    if !out.iter().any(|o| o.name == r.name && o.std == r.std) {
                        out.push(r.clone());
                    }
                }
            }
        }
        out
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttributeMap { pub id: u64, pub offset: u32, pub element: u16, pub ty: u8 }
pub fn node_attr_type(ty: TypeDesc) -> u8 {
    match ty {
        TypeDesc::Float => NODE_ATTR_FLOAT,
        TypeDesc::Matrix => NODE_ATTR_MATRIX,
        TypeDesc::Float2 => NODE_ATTR_FLOAT2,
        TypeDesc::Float4 => NODE_ATTR_FLOAT4,
        TypeDesc::Rgba => NODE_ATTR_RGBA,
        TypeDesc::Quaternion => NODE_ATTR_QUATERNION,
        TypeDesc::PackedSphericalHarmonicsRest => NODE_ATTR_SPHERICAL_HARMONICS_REST,
        _ => NODE_ATTR_FLOAT3,
    }
}
pub fn emit_attribute_map_entry(map: &mut [AttributeMap], index: usize, id: u64,
                                ty: TypeDesc, desc: &AttributeDescriptor) {
    if let Some(e) = map.get_mut(index) {
        e.id = id;
        e.element = desc.element as u16;
        e.offset = desc.offset.max(0) as u32;
        e.ty = node_attr_type(ty);
    }
}
pub fn emit_attribute_map_terminator(map: &mut [AttributeMap], index: usize,
                                     chain: bool, chain_link: u32) {
    for j in 0..ATTR_PRIM_TYPES {
        if let Some(e) = map.get_mut(index + j) {
            e.id = 0;
            e.element = chain as u16;
            e.offset = if chain { chain_link + j as u32 } else { 0 };
            e.ty = 0;
        }
    }
}
pub fn emit_attribute_mapping(map: &mut [AttributeMap], index: usize, id: u64,
                              req: &AttributeRequest) {
    emit_attribute_map_entry(map, index, id, req.ty, &req.desc);
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeTableBuilder<T: Clone + Default> {
    pub data: Vec<T>, pub offset: usize, pub size: usize, pub modified: bool,
}
impl<T: Clone + Default> AttributeTableBuilder<T> {
    pub fn reserve(&mut self, attr_size: usize) { self.size += attr_size; }
    pub fn alloc(&mut self) -> bool {
        let realloc = self.data.len() != self.size;
        self.data.resize(self.size, T::default());
        self.offset = 0;
        realloc
    }
    pub fn add(&mut self, attr_data: &[T], modified: bool) -> usize {
        let start = self.offset;
        for (k, v) in attr_data.iter().enumerate() {
            if let Some(slot) = self.data.get_mut(self.offset + k) { *slot = v.clone(); }
        }
        self.offset += attr_data.len();
        self.modified |= modified;
        start
    }
    pub fn copy_to_device_if_modified(&mut self) -> bool {
        let m = self.modified;
        self.modified = false;
        m
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SvmAttributePlan {
    pub attr_map: Vec<AttributeMap>, pub geom_offsets: Vec<usize>,
    pub object_offsets: Vec<usize>, pub need_realloc: bool,
}
impl GeometryManager {
    pub fn update_svm_attributes(&self, geom_attributes: &[Vec<AttributeRequest>],
        object_attributes: &[Vec<AttributeRequest>], object_geom_offset: &[usize],
        attribute_id: &dyn Fn(&AttributeRequest) -> u64, existing_size: usize)
        -> SvmAttributePlan {
        let mut plan = SvmAttributePlan::default();
        let mut size = 0usize;
        for reqs in geom_attributes {
            plan.geom_offsets.push(size);
            let extra = reqs.iter().filter(|r| r.std != 0
                && attribute_id(r) != r.std as u64).count();
            size += (reqs.len() + extra + 1) * ATTR_PRIM_TYPES;
        }
        for reqs in object_attributes {
            if reqs.is_empty() { plan.object_offsets.push(0); }
            else {
                plan.object_offsets.push(size);
                size += (reqs.len() + 1) * ATTR_PRIM_TYPES;
            }
        }
        plan.need_realloc = size != existing_size;
        plan.attr_map = vec![AttributeMap::default(); size];
        for (gi, reqs) in geom_attributes.iter().enumerate() {
            let mut index = plan.geom_offsets[gi];
            for req in reqs {
                let id = attribute_id(req);
                emit_attribute_mapping(&mut plan.attr_map, index, id, req);
                index += ATTR_PRIM_TYPES;
                if req.std != 0 && id != req.std as u64 {
                    emit_attribute_mapping(&mut plan.attr_map, index, req.std as u64, req);
                    index += ATTR_PRIM_TYPES;
                }
            }
            emit_attribute_map_terminator(&mut plan.attr_map, index, false, 0);
        }
        for (oi, reqs) in object_attributes.iter().enumerate() {
            if reqs.is_empty() { continue; }
            let mut index = plan.object_offsets[oi];
            for req in reqs {
                emit_attribute_mapping(&mut plan.attr_map, index, attribute_id(req), req);
                index += ATTR_PRIM_TYPES;
            }
            let link = object_geom_offset.get(oi).copied().unwrap_or(0) as u32;
            emit_attribute_map_terminator(&mut plan.attr_map, index, true, link);
        }
        plan
    }
    pub fn device_update_attributes(&self, geom_attributes: &[Vec<AttributeRequest>],
        object_attributes: &[Vec<AttributeRequest>], object_geom_offset: &[usize],
        attribute_id: &dyn Fn(&AttributeRequest) -> u64) -> SvmAttributePlan {
        self.update_svm_attributes(geom_attributes, object_attributes,
                                   object_geom_offset, attribute_id, 0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn map_emission() {
        let mgr = GeometryManager::default();
        let req = AttributeRequest { name: "uv".into(), std: 5, ty: TypeDesc::Float2,
            desc: AttributeDescriptor { element: 16, ty: 0, offset: 3 } };
        let plan = mgr.update_svm_attributes(&[vec![req]], &[vec![]], &[0],
                                             &|_| 99, 0);
        assert_eq!(plan.attr_map[0].id, 99);
        assert_eq!(plan.attr_map[0].ty, NODE_ATTR_FLOAT2);
        // duplicate standard-id entry follows
        assert_eq!(plan.attr_map[ATTR_PRIM_TYPES].id, 5);
        let mut b: AttributeTableBuilder<f32> = AttributeTableBuilder::default();
        b.reserve(3);
        assert!(b.alloc());
        assert_eq!(b.add(&[1.0, 2.0], true), 0);
        assert!(b.copy_to_device_if_modified());
    }
}
