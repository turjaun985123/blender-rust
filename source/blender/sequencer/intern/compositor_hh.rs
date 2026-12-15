//! Rust port of upstream Blender file `source/blender/sequencer/intern/compositor.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/compositor.hh";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written-partial: compositor Context base class modelled as a state record with the same decision methods";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}

// eNodeSocketDatatype values (DNA_node_types.h).
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_CLOSURE: i16 = 18;
pub const SOCK_INT_VECTOR: i16 = 24;

/// A single (non-image) compositor value.
#[derive(Clone, Debug, PartialEq)]
pub enum SingleValue {
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    Color([f32; 4]),
    Bool(bool),
    Int(i32),
    Int2([i32; 2]),
    Int3([i32; 3]),
    Rotation([f32; 4]), // quaternion wxyz
    Menu(i32),
    Text(String),
    Object(Option<String>),
    Font(Option<String>),
    Closure(String),
    Invalid,
}

/// Stand-in for an RNA property bag of one interface input.
#[derive(Clone, Debug, Default)]
pub struct InputProps {
    /// CompositorNodesInputType: only "Value" inputs are read.
    pub is_value_type: bool,
    pub float_value: f32,
    pub float_array: Vec<f32>,
    pub int_value: i32,
    pub int_array: Vec<i32>,
    pub bool_value: bool,
    pub string_value: String,
    pub pointer_name: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct InterfaceSocket {
    pub identifier: String,
    pub socket_type: i16,
    /// Vector/int-vector dimension from socket data, when present.
    pub dimensions: Option<i32>,
    pub valid_socket_type: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultType { Color, Float, Vector, Int, Bool, Invalid }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultPrecision { Half, Full }

pub fn socket_result_type(socket_type: i16) -> ResultType {
    match socket_type {
        SOCK_RGBA => ResultType::Color,
        SOCK_FLOAT => ResultType::Float,
        SOCK_VECTOR | SOCK_ROTATION => ResultType::Vector,
        SOCK_INT | SOCK_MENU | SOCK_INT_VECTOR => ResultType::Int,
        SOCK_BOOLEAN => ResultType::Bool,
        _ => ResultType::Invalid,
    }
}

pub const SCE_COMPOSITOR_PRECISION_AUTO: u32 = 0;
pub const SCE_COMPOSITOR_PRECISION_FULL: u32 = 1;
pub const SCE_COMPOSITOR_DEVICE_CPU: u32 = 0;
pub const SCE_COMPOSITOR_DEVICE_GPU: u32 = 1;

#[derive(Clone, Debug, Default)]
pub struct CompositorScene {
    pub name: String,
    pub compositor_precision: u32,
    pub compositor_device: u32,
    pub view_names: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CompositorRenderData {
    pub scene: CompositorScene,
    pub strip_name: String,
    pub view_id: i32,
    pub render: bool,
    pub rectx: i32,
    pub recty: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideEffectOutputTypes { None, ViewerNode }

/// State of the sequencer compositor context; evaluation itself is the
/// compositor's, this carries the sequencer-specific decisions.
#[derive(Clone, Debug)]
pub struct CompositorContext {
    pub render_data: CompositorRenderData,
    pub result_translation: [f32; 2],
    pub gpu_supported: bool,
    pub has_viewer: bool,
}
impl CompositorContext {
    pub fn new(render_data: CompositorRenderData) -> Self {
        Self { render_data, result_translation: [0.0, 0.0],
               gpu_supported: true, has_viewer: false }
    }
    pub fn set_gpu_supported(&mut self, supported: bool) {
        self.gpu_supported = supported;
    }
    pub fn use_gpu(&self) -> bool {
        self.gpu_supported
            && self.render_data.scene.compositor_device == SCE_COMPOSITOR_DEVICE_GPU
    }
    pub fn needed_side_effect_output_types(&self) -> SideEffectOutputTypes {
        if !self.render_data.render {
            SideEffectOutputTypes::ViewerNode
        } else {
            SideEffectOutputTypes::None
        }
    }
    pub fn get_view_name(&self) -> &str {
        self.render_data.scene.view_names
            .get(self.render_data.view_id.max(0) as usize)
            .map_or("", String::as_str)
    }
    pub fn get_precision(&self) -> ResultPrecision {
        match self.render_data.scene.compositor_precision {
            SCE_COMPOSITOR_PRECISION_FULL => ResultPrecision::Full,
            // Auto: full for final renders, half otherwise.
            _ if self.render_data.render => ResultPrecision::Full,
            _ => ResultPrecision::Half,
        }
    }
    pub fn get_result_translation(&self) -> [f32; 2] {
        self.result_translation
    }
}

/// Declaration of the RNA-input filling helper (defined in compositor_cc).
pub type SetInputResultFromRna =
    fn(&InputProps, &InterfaceSocket) -> Option<SingleValue>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precision_and_gpu_decisions() {
        let mut ctx = CompositorContext::new(CompositorRenderData {
            scene: CompositorScene { compositor_device: SCE_COMPOSITOR_DEVICE_GPU,
                                     view_names: vec!["left".into()], ..Default::default() },
            render: false, ..Default::default()
        });
        assert!(ctx.use_gpu());
        assert_eq!(ctx.get_precision(), ResultPrecision::Half);
        assert_eq!(ctx.needed_side_effect_output_types(), SideEffectOutputTypes::ViewerNode);
        assert_eq!(ctx.get_view_name(), "left");
        ctx.set_gpu_supported(false);
        assert!(!ctx.use_gpu());
        ctx.render_data.render = true;
        assert_eq!(ctx.get_precision(), ResultPrecision::Full);
    }
}
