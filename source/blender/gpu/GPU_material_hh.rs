//! Rust port of upstream Blender file `source/blender/gpu/GPU_material.hh`.
//! Upstream commit: 7d892b4e. Material descriptor: engines, flags, attributes/textures, node-stack values and link recording.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_material.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 739;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node-tree compilation, codegen execution and pass/shader creation omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MaterialEngine { #[default] Eevee = 0, Compositor = 1, Max = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MaterialStatus { #[default] Failed = 0, Queued = 1, Success = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MaterialOptimizationStatus {
    #[default] Skip = 0, Queued = 1, Success = 2,
}

/// Feature flags accumulated while walking a node tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialFlag(pub u32);
impl MaterialFlag {
    pub const NONE: Self = Self(0);
    pub const DIFFUSE: Self = Self(1 << 0);
    pub const SUBSURFACE: Self = Self(1 << 1);
    pub const GLOSSY: Self = Self(1 << 2);
    pub const REFRACT: Self = Self(1 << 3);
    pub const EMISSION: Self = Self(1 << 4);
    pub const TRANSPARENT: Self = Self(1 << 5);
    pub const HOLDOUT: Self = Self(1 << 6);
    pub const SHADERTORGBA: Self = Self(1 << 7);
    pub const AO: Self = Self(1 << 8);
    pub const COAT: Self = Self(1 << 9);
    pub const TRANSLUCENT: Self = Self(1 << 10);
    pub const RAYCAST: Self = Self(1 << 11);
    pub const LIGHTING: Self = Self(1 << 12);
    pub const LIGHTATTRIBUTE: Self = Self(1 << 13);
    pub const SHADOWOFFSET: Self = Self(1 << 14);
    pub const VOLUMESCATTER: Self = Self(1 << 16);
    pub const VOLUMEABSORPTION: Self = Self(1 << 17);
    pub const OBJECTINFO: Self = Self(1 << 18);
    pub const AOV: Self = Self(1 << 19);
    pub const BARYCENTRIC: Self = Self(1 << 20);
    pub const REFLECTIONMAYBECOLORED: Self = Self(1 << 21);
    pub const REFRACTIONMAYBECOLORED: Self = Self(1 << 22);
    pub const TRANSPARENTMAYBECOLORED: Self = Self(1 << 23);
    pub const ISDIFFUSEORGLOSSYRAY: Self = Self(1 << 24);
    pub const SCENETIME: Self = Self(1 << 25);
    pub const DIFFUSEROUGHNESS: Self = Self(1 << 26);
    pub const UPDATED: Self = Self(1 << 29);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
    pub fn remove(&mut self, other: Self) { self.0 &= !other.0; }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for MaterialFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for MaterialFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

/// Value kinds flowing between material nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GpuType {
    #[default]
    None = 0, Float, Vec2, Vec3, Vec4, Mat3, Mat4, Int, Int2, Int3, Int4,
    Bool, Tex1dArray, Tex2d, Tex2dArray, Tex3d, Closure, KernelGlobals,
    ShadingData, Attr,
}
pub const MAX_CONSTANT_DATA: usize = 16;
impl GpuType {
    /// Scalar elements, 0 for non-value kinds (upstream asserts there).
    pub fn element_count(self) -> usize {
        match self {
            Self::Float | Self::Int | Self::Bool => 1,
            Self::Vec2 | Self::Int2 => 2,
            Self::Vec3 | Self::Int3 => 3,
            Self::Vec4 | Self::Int4 => 4,
            Self::Mat3 => 9,
            Self::Mat4 => 16,
            _ => 0,
        }
    }
    pub fn float_from_element_count(count: usize) -> Self {
        match count {
            1 => Self::Float, 2 => Self::Vec2, 3 => Self::Vec3,
            4 => Self::Vec4, 9 => Self::Mat3, 16 => Self::Mat4,
            _ => Self::None,
        }
    }
    pub fn int_from_element_count(count: usize) -> Self {
        match count {
            1 => Self::Int, 2 => Self::Int2, 3 => Self::Int3, 4 => Self::Int4,
            _ => Self::None,
        }
    }
    pub fn is_texture(self) -> bool {
        matches!(self, Self::Tex1dArray | Self::Tex2d | Self::Tex2dArray | Self::Tex3d)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DefaultValue { #[default] Zero = 0, One = 1 }

#[derive(Clone, Debug, PartialEq)]
pub enum NodeStackValue {
    None, Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Mat3([[f32; 3]; 3]), Mat4([[f32; 4]; 4]),
    Int(i32), Int2([i32; 2]), Int3([i32; 3]), Int4([i32; 4]), Bool(bool),
}
impl NodeStackValue {
    pub fn default_for(ty: GpuType) -> Self {
        match ty {
            GpuType::Float => Self::Float(0.0),
            GpuType::Vec2 => Self::Vec2([0.0; 2]),
            GpuType::Vec3 => Self::Vec3([0.0; 3]),
            GpuType::Vec4 => Self::Vec4([0.0; 4]),
            GpuType::Mat3 => Self::Mat3([[0.0; 3]; 3]),
            GpuType::Mat4 => Self::Mat4([[0.0; 4]; 4]),
            GpuType::Int => Self::Int(0),
            GpuType::Int2 => Self::Int2([0; 2]),
            GpuType::Int3 => Self::Int3([0; 3]),
            GpuType::Int4 => Self::Int4([0; 4]),
            GpuType::Bool => Self::Bool(false),
            _ => Self::None,
        }
    }
    fn rgb(&self) -> Option<[f32; 3]> {
        match self {
            Self::Vec3(v) => Some(*v),
            Self::Vec4(v) => Some([v[0], v[1], v[2]]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeLinkId(pub u32);

/// One socket slot during graph conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeStack {
    pub ty: GpuType,
    pub value: NodeStackValue,
    pub link: Option<NodeLinkId>,
    pub has_input: bool,
    pub has_output: bool,
    pub socket_type: i16,
    pub end: bool,
}
impl Default for NodeStack {
    fn default() -> Self {
        Self { ty: GpuType::None, value: NodeStackValue::None, link: None,
               has_input: false, has_output: false, socket_type: 0, end: false }
    }
}
const NEAR_ZERO: f32 = 1e-5;
const NEAR_ONE: f32 = 1.0 - 1e-5;
fn saturate(f: f32) -> f32 { f.clamp(0.0, 1.0) }
impl NodeStack {
    pub fn new(ty: GpuType) -> Self {
        Self { ty, value: NodeStackValue::default_for(ty), ..Self::default() }
    }
    /// Linked sockets may carry any color; constants are checked.
    pub fn might_be_tinted(&self) -> bool {
        if self.link.is_some() { return true; }
        match self.value.rgb() {
            Some(v) => v[0] != v[1] || v[1] != v[2],
            None => true,
        }
    }
    pub fn socket_not_zero(&self) -> bool {
        if self.link.is_some() { return true; }
        match &self.value {
            NodeStackValue::Float(f) => saturate(*f) > NEAR_ZERO,
            NodeStackValue::Int(i) => *i != 0,
            NodeStackValue::Bool(b) => *b,
            _ => true,
        }
    }
    pub fn socket_not_one(&self) -> bool {
        if self.link.is_some() { return true; }
        match &self.value {
            NodeStackValue::Float(f) => saturate(*f) < NEAR_ONE,
            NodeStackValue::Int(i) => *i != 1,
            NodeStackValue::Bool(b) => !*b,
            _ => true,
        }
    }
    pub fn socket_not_black(&self) -> bool {
        if self.link.is_some() { return true; }
        match self.value.rgb() {
            Some(v) => v.iter().any(|c| saturate(*c) > NEAR_ZERO),
            None => true,
        }
    }
    pub fn socket_not_white(&self) -> bool {
        if self.link.is_some() { return true; }
        match self.value.rgb() {
            Some(v) => v.iter().any(|c| saturate(*c) < NEAR_ONE),
            None => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayerAttr {
    pub name: String,
    pub hash_code: u32,
    pub users: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialAttribute {
    pub attr_type: i32,
    pub name: String,
    pub input_name: String,
    pub gpu_type: GpuType,
    pub default_value: DefaultValue,
    pub id: i32,
    pub users: i32,
    pub is_default_color: bool,
    pub is_hair_length: bool,
    pub is_hair_intercept: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialTexture {
    pub image: Option<u32>,
    pub iuser_available: bool,
    pub has_colorband: bool,
    pub has_sky: bool,
    pub sampler_name: String,
    pub tiled_mapping_name: String,
    pub users: i32,
    pub sampler_state: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniformAttr {
    pub name: String,
    pub hash_code: u32,
    pub use_dupli: bool,
    pub id: i16,
    pub users: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniformAttrList {
    pub list: Vec<UniformAttr>,
    pub hash_code: u32,
}
impl UniformAttrList {
    pub fn count(&self) -> u32 { self.list.len() as u32 }
    pub fn copy_from(&mut self, src: &UniformAttrList) {
        self.list = src.list.clone();
        self.hash_code = src.hash_code;
    }
    pub fn free(&mut self) {
        self.list.clear();
        self.hash_code = 0;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphOutput {
    pub serialized: String,
    pub dependencies: Vec<String>,
}
impl GraphOutput {
    pub fn empty(&self) -> bool { self.serialized.is_empty() }
    pub fn serialized_or_default(&self, value: String) -> String {
        if self.serialized.is_empty() { value } else { self.serialized.clone() }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodegenOutput {
    pub attr_load: String,
    pub displacement: GraphOutput,
    pub surface: GraphOutput,
    pub volume: GraphOutput,
    pub thickness: GraphOutput,
    pub composite: GraphOutput,
    pub material_functions: Vec<GraphOutput>,
    pub create_info_name: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum WarningType { #[default] Error = 0, Warning = 1, Info = 2 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialError {
    pub node: Option<u32>,
    pub message: String,
    pub kind: WarningType,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaterialAction {
    FromNodeTree { name: String, engine: MaterialEngine, uuid: u64, deferred: bool },
    FromCallbacks { engine: MaterialEngine, uuid: u64 },
    FreeSingle,
    FreeList,
    MaterialsFreeAll,
    UniformBufferCreate { input_count: usize },
    Link { function: String, args: Vec<Option<NodeLinkId>> },
    StackLink { function: String, zone: Option<(i32, bool)> },
    OutputSurface(Option<NodeLinkId>),
    OutputVolume(Option<NodeLinkId>),
    OutputDisplacement(Option<NodeLinkId>),
    OutputThickness(Option<NodeLinkId>),
    OutputAov { link: Option<NodeLinkId>, hash: i32 },
    OutputComposite(Option<NodeLinkId>),
    SplitSubFunction { return_type: GpuType },
    Differentiate { function: String, filter_width: f32 },
}

/// Material under construction / compiled material descriptor.
#[derive(Clone, Debug)]
pub struct GpuMaterial {
    pub name: String,
    pub engine: MaterialEngine,
    pub uuid: u64,
    pub status: MaterialStatus,
    pub optimization_status: MaterialOptimizationStatus,
    pub compilation_timestamp: u64,
    pub flag: MaterialFlag,
    pub has_surface: bool,
    pub has_volume: bool,
    pub has_displacement: bool,
    pub pass_id: Option<u32>,
    pub shader_id: Option<u32>,
    pub material_id: Option<u32>,
    pub uniform_buffer: Option<u32>,
    pub attributes: Vec<MaterialAttribute>,
    pub textures: Vec<MaterialTexture>,
    pub layer_attributes: Vec<LayerAttr>,
    pub uniform_attributes: UniformAttrList,
    next_link: u32,
    pub actions: Vec<MaterialAction>,
}
impl GpuMaterial {
    pub fn from_nodetree(name: &str, engine: MaterialEngine, uuid: u64,
                         deferred_compilation: bool)
        -> (Self, Vec<MaterialError>) {
        let mut mat = Self::blank(name, engine, uuid);
        mat.status = if deferred_compilation {
            MaterialStatus::Queued
        } else {
            MaterialStatus::Success
        };
        mat.actions.push(MaterialAction::FromNodeTree {
            name: name.to_string(), engine, uuid, deferred: deferred_compilation });
        (mat, Vec::new())
    }
    pub fn from_callbacks(engine: MaterialEngine, uuid: u64) -> Self {
        let mut mat = Self::blank("", engine, uuid);
        mat.actions.push(MaterialAction::FromCallbacks { engine, uuid });
        mat
    }
    fn blank(name: &str, engine: MaterialEngine, uuid: u64) -> Self {
        Self {
            name: name.to_string(), engine, uuid,
            status: MaterialStatus::Failed,
            optimization_status: MaterialOptimizationStatus::Skip,
            compilation_timestamp: 0, flag: MaterialFlag::NONE,
            has_surface: false, has_volume: false, has_displacement: false,
            pass_id: None, shader_id: None, material_id: None,
            uniform_buffer: None, attributes: Vec::new(), textures: Vec::new(),
            layer_attributes: Vec::new(),
            uniform_attributes: UniformAttrList::default(),
            next_link: 1, actions: Vec::new(),
        }
    }
    pub fn free_single(&mut self) {
        self.pass_id = None;
        self.shader_id = None;
        self.actions.push(MaterialAction::FreeSingle);
    }
    pub fn status(&self) -> MaterialStatus { self.status }
    pub fn optimization_status(&self) -> MaterialOptimizationStatus {
        self.optimization_status
    }
    pub fn compilation_timestamp(&self) -> u64 { self.compilation_timestamp }
    pub fn uuid_get(&self) -> u64 { self.uuid }
    pub fn name_get(&self) -> &str { &self.name }
    pub fn uniform_buffer_create(&mut self, input_count: usize) {
        self.uniform_buffer = Some(1);
        self.actions.push(MaterialAction::UniformBufferCreate { input_count });
    }
    pub fn uniform_buffer_get(&self) -> Option<u32> { self.uniform_buffer }
    pub fn has_surface_output(&self) -> bool { self.has_surface }
    pub fn has_volume_output(&self) -> bool { self.has_volume }
    pub fn has_displacement_output(&self) -> bool { self.has_displacement }
    pub fn flag_set(&mut self, flag: MaterialFlag) { self.flag.insert(flag); }
    pub fn flag_get(&self, flag: MaterialFlag) -> bool { self.flag.contains(flag) }
    pub fn flag(&self) -> MaterialFlag { self.flag }

    fn new_link(&mut self) -> NodeLinkId {
        let id = NodeLinkId(self.next_link);
        self.next_link += 1;
        id
    }
    pub fn shading_data(&mut self) -> NodeLinkId { self.new_link() }
    pub fn kernel_globals(&mut self) -> NodeLinkId { self.new_link() }
    pub fn constant_floats(&mut self, _values: &[f32]) -> NodeLinkId { self.new_link() }
    pub fn uniform_floats(&mut self, _values: &[f32]) -> NodeLinkId { self.new_link() }
    pub fn constant_ints(&mut self, _values: &[i32]) -> NodeLinkId { self.new_link() }
    pub fn uniform_ints(&mut self, _values: &[i32]) -> NodeLinkId { self.new_link() }
    pub fn constant_bool(&mut self, _value: bool) -> NodeLinkId { self.new_link() }
    pub fn uniform_bool(&mut self, _value: bool) -> NodeLinkId { self.new_link() }
    pub fn constant_stack(&mut self, _stack: &NodeStack) -> NodeLinkId { self.new_link() }
    pub fn uniform_stack(&mut self, _stack: &NodeStack) -> NodeLinkId { self.new_link() }
    pub fn attribute(&mut self, attr_type: i32, name: &str) -> NodeLinkId {
        self.attribute_with_default(attr_type, name, DefaultValue::Zero)
    }
    pub fn attribute_with_default(&mut self, attr_type: i32, name: &str,
                                  default_value: DefaultValue) -> NodeLinkId {
        if let Some(existing) = self.attributes.iter_mut().find(|a| a.name == name) {
            existing.users += 1;
        } else {
            let id = self.attributes.len() as i32;
            self.attributes.push(MaterialAttribute {
                attr_type, name: name.to_string(),
                input_name: format!("attr{id}"), gpu_type: GpuType::Vec4,
                default_value, id, users: 1,
                is_default_color: false, is_hair_length: false,
                is_hair_intercept: false,
            });
        }
        self.new_link()
    }
    pub fn attribute_default_color(&mut self) -> NodeLinkId {
        let link = self.attribute(0, "default_color");
        if let Some(a) = self.attributes.iter_mut().find(|a| a.name == "default_color") {
            a.is_default_color = true;
        }
        link
    }
    pub fn attribute_hair_length(&mut self) -> NodeLinkId {
        let link = self.attribute(0, "hair_length");
        if let Some(a) = self.attributes.iter_mut().find(|a| a.name == "hair_length") {
            a.is_hair_length = true;
        }
        link
    }
    pub fn attribute_hair_intercept(&mut self) -> NodeLinkId {
        let link = self.attribute(0, "hair_intercept");
        if let Some(a) = self.attributes.iter_mut().find(|a| a.name == "hair_intercept") {
            a.is_hair_intercept = true;
        }
        link
    }
    pub fn uniform_attribute(&mut self, name: &str, use_dupli: bool)
        -> (NodeLinkId, u32) {
        let hash = simple_hash(name);
        if let Some(existing) = self.uniform_attributes.list.iter_mut()
            .find(|a| a.name == name) {
            existing.users += 1;
        } else {
            let id = self.uniform_attributes.list.len() as i16;
            self.uniform_attributes.list.push(UniformAttr {
                name: name.to_string(), hash_code: hash, use_dupli, id, users: 1 });
        }
        (self.new_link(), hash)
    }
    pub fn layer_attribute(&mut self, name: &str) -> NodeLinkId {
        if let Some(existing) = self.layer_attributes.iter_mut().find(|a| a.name == name) {
            existing.users += 1;
        } else {
            self.layer_attributes.push(LayerAttr {
                name: name.to_string(), hash_code: simple_hash(name), users: 1 });
        }
        self.new_link()
    }
    pub fn image(&mut self, image: Option<u32>, sampler_state: u32) -> NodeLinkId {
        let sampler_name = format!("image{}", self.textures.len());
        self.textures.push(MaterialTexture {
            image, iuser_available: image.is_some(), sampler_name,
            users: 1, sampler_state, ..MaterialTexture::default() });
        self.new_link()
    }
    pub fn image_tiled(&mut self, image: Option<u32>, sampler_state: u32)
        -> (NodeLinkId, NodeLinkId) {
        let main = self.image(image, sampler_state);
        (main, self.new_link())
    }
    pub fn image_sky(&mut self, _width: i32, _height: i32, sampler_state: u32)
        -> NodeLinkId {
        let link = self.image(None, sampler_state);
        if let Some(tex) = self.textures.last_mut() { tex.has_sky = true; }
        link
    }
    pub fn color_band(&mut self, _size: i32) -> (NodeLinkId, usize) {
        let link = self.image(None, 0);
        if let Some(tex) = self.textures.last_mut() { tex.has_colorband = true; }
        (link, 0)
    }
    pub fn differentiate_float_function(&mut self, function: &str,
                                        filter_width: f32) -> NodeLinkId {
        self.actions.push(MaterialAction::Differentiate {
            function: function.to_string(), filter_width });
        self.new_link()
    }
    pub fn link(&mut self, function: &str, args: &[Option<NodeLinkId>]) -> bool {
        if function.is_empty() { return false; }
        self.actions.push(MaterialAction::Link {
            function: function.to_string(), args: args.to_vec() });
        true
    }
    pub fn stack_link(&mut self, function: &str,
                      _inputs: &[NodeStack], _outputs: &mut [NodeStack]) -> bool {
        if function.is_empty() { return false; }
        self.actions.push(MaterialAction::StackLink {
            function: function.to_string(), zone: None });
        true
    }
    pub fn stack_link_zone(&mut self, function: &str, zone_index: i32,
                           is_zone_end: bool, _in_count: i32, _out_count: i32) -> bool {
        if function.is_empty() { return false; }
        self.actions.push(MaterialAction::StackLink {
            function: function.to_string(), zone: Some((zone_index, is_zone_end)) });
        true
    }
    pub fn output_surface(&mut self, link: Option<NodeLinkId>) {
        self.has_surface = link.is_some();
        self.actions.push(MaterialAction::OutputSurface(link));
    }
    pub fn output_volume(&mut self, link: Option<NodeLinkId>) {
        self.has_volume = link.is_some();
        self.actions.push(MaterialAction::OutputVolume(link));
    }
    pub fn output_displacement(&mut self, link: Option<NodeLinkId>) {
        self.has_displacement = link.is_some();
        self.actions.push(MaterialAction::OutputDisplacement(link));
    }
    pub fn output_thickness(&mut self, link: Option<NodeLinkId>) {
        self.actions.push(MaterialAction::OutputThickness(link));
    }
    pub fn add_output_link_aov(&mut self, link: Option<NodeLinkId>, hash: i32) {
        self.flag_set(MaterialFlag::AOV);
        self.actions.push(MaterialAction::OutputAov { link, hash });
    }
    pub fn add_output_link_composite(&mut self, link: Option<NodeLinkId>) {
        self.actions.push(MaterialAction::OutputComposite(link));
    }
    pub fn split_sub_function(&mut self, return_type: GpuType,
                              _link: Option<NodeLinkId>) -> String {
        self.actions.push(MaterialAction::SplitSubFunction { return_type });
        format!("sub_function_{}", self.actions.len())
    }
}

fn simple_hash(name: &str) -> u32 {
    name.bytes().fold(5381u32, |h, b| h.wrapping_mul(33).wrapping_add(u32::from(b)))
}

/// Sort inputs for uniform-buffer packing (stable by name here; the
/// upstream sort keys on type alignment first).
pub fn uniform_inputs_sort(names: &mut [String]) { names.sort(); }

/// Look a socket up by identifier in a stack array.
pub fn node_get_input<'a>(inputs: &'a [NodeStack], identifiers: &[&str],
                          identifier: &str) -> Option<&'a NodeStack> {
    identifiers.iter().position(|id| *id == identifier)
        .and_then(|i| inputs.get(i))
}
pub fn node_get_output<'a>(outputs: &'a [NodeStack], identifiers: &[&str],
                           identifier: &str) -> Option<&'a NodeStack> {
    node_get_input(outputs, identifiers, identifier)
}
pub fn node_get_input_link(inputs: &[NodeStack], identifiers: &[&str],
                           identifier: &str) -> Option<NodeLinkId> {
    node_get_input(inputs, identifiers, identifier).and_then(|s| s.link)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stack_predicates() {
        let mut s = NodeStack::new(GpuType::Vec3);
        s.value = NodeStackValue::Vec3([1.0, 0.0, 0.0]);
        assert!(s.might_be_tinted());
        assert!(s.socket_not_black());
        assert!(s.socket_not_white());
        s.value = NodeStackValue::Vec3([0.5, 0.5, 0.5]);
        assert!(!s.might_be_tinted());
        let mut f = NodeStack::new(GpuType::Float);
        assert!(!f.socket_not_zero());
        assert!(f.socket_not_one());
        f.link = Some(NodeLinkId(1));
        assert!(f.socket_not_zero());
    }
    #[test]
    fn material_bookkeeping() {
        let (mut mat, errors) = GpuMaterial::from_nodetree(
            "m", MaterialEngine::Eevee, 42, true);
        assert!(errors.is_empty());
        assert_eq!(mat.status(), MaterialStatus::Queued);
        mat.attribute(1, "Col");
        mat.attribute(1, "Col");
        assert_eq!(mat.attributes.len(), 1);
        assert_eq!(mat.attributes[0].users, 2);
        let link = mat.constant_floats(&[1.0]);
        mat.output_surface(Some(link));
        assert!(mat.has_surface_output());
        mat.flag_set(MaterialFlag::DIFFUSE | MaterialFlag::EMISSION);
        assert!(mat.flag_get(MaterialFlag::EMISSION));
        assert_eq!(GpuType::Mat4.element_count(), 16);
        assert_eq!(GpuType::float_from_element_count(3), GpuType::Vec3);
    }
}
