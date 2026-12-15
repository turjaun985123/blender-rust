//! Rust mirror of upstream `intern/cycles/scene/devicescene.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/devicescene.cpp";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

pub const MEM_GLOBAL: u32 = 1 << 0;
pub const MEM_FLAG_PER_DEVICE: u32 = 1 << 1;
pub const MEM_FLAG_NO_HOST_FALLBACK: u32 = 1 << 2;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceVector<T> {
    pub name: &'static str, pub mem_flags: u32, pub data: Vec<T>,
    pub modified: bool, pub need_realloc: bool,
}
impl<T> DeviceVector<T> {
    pub fn new(name: &'static str) -> Self {
        Self { name, mem_flags: MEM_GLOBAL, data: Vec::new(), modified: false, need_realloc: false }
    }
    pub fn with_flags(name: &'static str, extra: u32) -> Self {
        Self { mem_flags: MEM_GLOBAL | extra, ..Self::new(name) }
    }
    pub fn alloc(&mut self, n: usize) -> &mut Vec<T> where T: Default + Clone {
        self.need_realloc = self.data.len() != n;
        self.data.resize(n, T::default());
        self.modified = true;
        &mut self.data
    }
    pub fn copy_to_device(&mut self) -> bool { let m = self.modified; self.modified = false; m }
    pub fn copy_to_device_if_modified(&mut self) -> bool { self.copy_to_device() }
    pub fn size(&self) -> usize { self.data.len() }
}
macro_rules! device_scene {
    ($($field:ident: $ty:ty = $name:literal),+ $(,)?) => {
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct DeviceScene {
            $(pub $field: DeviceVector<$ty>,)+
            pub data: KernelData,
        }
        impl DeviceScene {
            pub fn new() -> Self {
                Self { $($field: DeviceVector::new($name),)+ data: KernelData::default() }
            }
            pub fn vector_names(&self) -> Vec<&'static str> { vec![$($name),+] }
        }
    };
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelData {
    pub background_transparent: bool, pub background_surface_shader: i32,
    pub bake_use: bool, pub camera_fov: f32, pub film_exposure: f32,
    pub integrator_seed: i32, pub image_mip_bias: f32,
}
pub type Int4 = [i32; 4];
pub type PackedUint3 = [u32; 3];
pub type PackedFloat3 = [f32; 3];
pub type Float2 = [f32; 2];
pub type Float4 = [f32; 4];
pub type Uchar4 = [u8; 4];
pub type Quaternion = [f32; 4];
pub type Transform = [[f32; 4]; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelCurve { pub first_key: i32, pub num_keys: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelCurveSegment { pub k0: i32, pub k1: i32, pub shader: i32, pub curve_id: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelObject { pub prim_offset: u32, pub shader: i32, pub flag: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DecomposedTransform { pub translate: [f32; 3], pub rotate: Quaternion, pub scale: [f32; 3] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttributeMap { pub id: i32, pub offset: i32, pub element: i32, pub data_type: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedNormal { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedSphericalHarmonicsRest { pub coeffs: [f32; 8] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelLightDistribution { pub index: i32, pub pdf: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelLight { pub shader: i32, pub prim: i32, pub object: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelLightTreeNode { pub left: i32, pub right: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelLightTreeEmitter { pub index: i32, pub pdf: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelParticle { pub index: i32, pub object: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelShader { pub flags: i32, pub pass_id: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelOctreeNode { pub child_offset: i32, pub value: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelOctreeRoot { pub node_offset: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelImageTexture { pub image_info_id: u32, pub tile_descriptor_offset: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelImageUdim { pub tile: i32, pub image_texture_id: i32 }
device_scene! {
    bvh_nodes: Int4 = "bvh_nodes", bvh_leaf_nodes: Int4 = "bvh_leaf_nodes",
    object_node: i32 = "object_node", prim_type: i32 = "prim_type",
    prim_visibility: u32 = "prim_visibility", prim_index: i32 = "prim_index",
    prim_object: i32 = "prim_object", prim_time: Float2 = "prim_time",
    tri_shader: u32 = "tri_shader", tri_vindex: PackedUint3 = "tri_vindex",
    tri_verts: PackedFloat3 = "tri_verts",
    curves: KernelCurve = "curves", curve_keys: Float4 = "curve_keys",
    curve_segments: KernelCurveSegment = "curve_segments",
    points: Float4 = "points", points_shader: u32 = "points_shader",
    objects: KernelObject = "objects", object_motion_pass: Transform = "object_motion_pass",
    object_motion: DecomposedTransform = "object_motion",
    object_flag: u32 = "object_flag", object_prim_offset: u32 = "object_prim_offset",
    camera_motion: DecomposedTransform = "camera_motion",
    attributes_map: AttributeMap = "attributes_map",
    attributes_float: f32 = "attributes_float",
    attributes_float2: Float2 = "attributes_float2",
    attributes_float3: PackedFloat3 = "attributes_float3",
    attributes_float4: Float4 = "attributes_float4",
    attributes_uchar4: Uchar4 = "attributes_uchar4",
    attributes_normal: PackedNormal = "attributes_normal",
    attributes_quaternion: Quaternion = "attributes_quaternion",
    attributes_spherical_harmonics_rest: PackedSphericalHarmonicsRest = "attributes_spherical_harmonics_rest",
    light_distribution: KernelLightDistribution = "light_distribution",
    lights: KernelLight = "lights",
    light_background_marginal_cdf: Float2 = "light_background_marginal_cdf",
    light_background_conditional_cdf: Float2 = "light_background_conditional_cdf",
    light_tree_nodes: KernelLightTreeNode = "light_tree_nodes",
    light_tree_emitters: KernelLightTreeEmitter = "light_tree_emitters",
    light_to_tree: u32 = "light_to_tree",
    object_lookup_offset: u32 = "object_lookup_offset",
    triangle_to_tree: u32 = "triangle_to_tree",
    particles: KernelParticle = "particles",
    svm_nodes: i32 = "svm_nodes", shaders: KernelShader = "shaders",
    lookup_table: f32 = "lookup_table",
    sample_pattern_lut: f32 = "sample_pattern_lut",
    ies_lights: f32 = "ies",
    volume_tree_nodes: KernelOctreeNode = "volume_tree_nodes",
    volume_tree_roots: KernelOctreeRoot = "volume_tree_roots",
    volume_tree_root_ids: i32 = "volume_tree_root_ids",
    volume_step_size: f32 = "volume_step_size",
    image_textures: KernelImageTexture = "image_textures",
    image_texture_tile_descriptors: u32 = "image_texture_tile_descriptors",
    image_texture_tile_access_state: u8 = "image_texture_tile_access_state",
    image_texture_udims: KernelImageUdim = "image_texture_udims"
}

impl DeviceScene {
    /// Constructor plan: all vectors global; tile descriptors/access state are
    /// per-device without host fallback; kernel data zeroed.
    pub fn construct() -> Self {
        let mut d = Self::new();
        let extra = MEM_FLAG_PER_DEVICE | MEM_FLAG_NO_HOST_FALLBACK;
        d.image_texture_tile_descriptors = DeviceVector::with_flags("image_texture_tile_descriptors", extra);
        d.image_texture_tile_access_state = DeviceVector::with_flags("image_texture_tile_access_state", extra);
        d.data = KernelData::default();
        d
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn construct_flags() {
        let d = DeviceScene::construct();
        assert_eq!(d.bvh_nodes.mem_flags, MEM_GLOBAL);
        assert!(d.image_texture_tile_descriptors.mem_flags & MEM_FLAG_PER_DEVICE != 0);
        assert!(d.image_texture_tile_access_state.mem_flags & MEM_FLAG_NO_HOST_FALLBACK != 0);
        let mut v: DeviceVector<i32> = DeviceVector::new("x");
        v.alloc(3);
        assert_eq!(v.size(), 3);
        assert!(v.copy_to_device_if_modified());
        assert!(!v.copy_to_device_if_modified());
    }
}
