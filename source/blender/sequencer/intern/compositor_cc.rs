//! Rust port of upstream Blender file `source/blender/sequencer/intern/compositor.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/compositor.cc";
pub const ORIGINAL_LINES: u32 = 419;
pub const STATUS: &str = "written-partial: GPU texture upload/OCIO conversion and node-group evaluation modelled as plans over image records; RNA reads modelled as property bags";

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
pub const SCE_COMPOSITOR_DEVICE_GPU: u32 = 1;

fn set_float_array<const N: usize>(props: &InputProps) -> [f32; N] {
    let mut out = [0.0; N];
    for (i, v) in props.float_array.iter().take(N).enumerate() {
        out[i] = *v;
    }
    out
}
fn set_int_array<const N: usize>(props: &InputProps) -> [i32; N] {
    let mut out = [0; N];
    for (i, v) in props.int_array.iter().take(N).enumerate() {
        out[i] = *v;
    }
    out
}

fn euler_xyz_to_quaternion(euler: [f32; 3]) -> [f32; 4] {
    let (sx, cx) = ((euler[0] * 0.5).sin(), (euler[0] * 0.5).cos());
    let (sy, cy) = ((euler[1] * 0.5).sin(), (euler[1] * 0.5).cos());
    let (sz, cz) = ((euler[2] * 0.5).sin(), (euler[2] * 0.5).cos());
    [cx * cy * cz + sx * sy * sz,
     sx * cy * cz - cx * sy * sz,
     cx * sy * cz + sx * cy * sz,
     cx * cy * sz - sx * sy * cz]
}

/// Fill a single-value result from the input's RNA "value" property.
/// Only inputs explicitly set to Value type contribute.
pub fn set_single_input_from_rna_value(
    props: &InputProps, socket_type: i16, dimensions: Option<i32>,
) -> Option<SingleValue> {
    if !props.is_value_type {
        return None;
    }
    Some(match socket_type {
        SOCK_FLOAT => SingleValue::Float(props.float_value),
        SOCK_VECTOR => match dimensions.unwrap_or(3) {
            2 => SingleValue::Float2(set_float_array::<2>(props)),
            3 => SingleValue::Float3(set_float_array::<3>(props)),
            4 => SingleValue::Float4(set_float_array::<4>(props)),
            _ => return None,
        },
        SOCK_RGBA => SingleValue::Color(set_float_array::<4>(props)),
        SOCK_BOOLEAN => SingleValue::Bool(props.bool_value),
        SOCK_INT => SingleValue::Int(props.int_value),
        SOCK_ROTATION => SingleValue::Rotation(
            euler_xyz_to_quaternion(set_float_array::<3>(props))),
        SOCK_MENU => SingleValue::Menu(props.int_value),
        SOCK_STRING => SingleValue::Text(props.string_value.clone()),
        SOCK_INT_VECTOR => match dimensions.unwrap_or(2) {
            2 => SingleValue::Int2(set_int_array::<2>(props)),
            3 => SingleValue::Int3(set_int_array::<3>(props)),
            _ => return None,
        },
        // Object/font pointers are passed through by name in this port.
        8 => SingleValue::Object(props.pointer_name.clone()),  // SOCK_OBJECT
        19 => SingleValue::Font(props.pointer_name.clone()),   // SOCK_FONT
        _ => return None,
    })
}

pub fn get_socket_dimension(socket: &InterfaceSocket) -> Option<i32> {
    if matches!(socket.socket_type, SOCK_VECTOR | SOCK_INT_VECTOR) {
        socket.dimensions
    } else {
        None
    }
}

/// Allocate a single-value result for an interface input and fill it.
/// Closures are built from their properties by the nodes system; here the
/// socket identifier stands in for the built closure.
pub fn set_input_result_from_rna(
    props: &InputProps, socket: &InterfaceSocket,
) -> Option<SingleValue> {
    if socket.socket_type == SOCK_CLOSURE {
        return Some(SingleValue::Closure(socket.identifier.clone()));
    }
    set_single_input_from_rna_value(props, socket.socket_type, get_socket_dimension(socket))
}

#[derive(Clone, Debug, Default)]
pub struct CompositorScene {
    pub compositor_precision: u32,
    pub compositor_device: u32,
    pub view_names: Vec<String>,
    pub sequencer_colorspace: String,
}
#[derive(Clone, Debug, Default)]
pub struct CompositorRenderData {
    pub scene: CompositorScene,
    pub view_id: i32,
    pub render: bool,
}

/// How an input image reaches the compositor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputPath {
    /// CPU: share linear float data directly.
    CpuSharedFloat,
    /// GPU: upload + OCIO colorspace conversion shader.
    GpuConvert,
    /// GPU fallback: ensure linear float, upload as-is.
    GpuUploadFloat,
}

#[derive(Clone, Debug)]
pub struct CompositorContext {
    pub render_data: CompositorRenderData,
    pub result_translation: [f32; 2],
    pub gpu_supported: bool,
    pub has_viewer: bool,
    pub linear_colorspace: String,
}
impl CompositorContext {
    pub fn new(render_data: CompositorRenderData) -> Self {
        Self { render_data, result_translation: [0.0, 0.0], gpu_supported: true,
               has_viewer: false, linear_colorspace: "Linear Rec.709".into() }
    }
    pub fn get_view_name(&self) -> &str {
        self.render_data.scene.view_names
            .get(self.render_data.view_id.max(0) as usize)
            .map_or("", String::as_str)
    }
    pub fn get_precision(&self) -> ResultPrecision {
        match self.render_data.scene.compositor_precision {
            SCE_COMPOSITOR_PRECISION_FULL => ResultPrecision::Full,
            _ if self.render_data.render => ResultPrecision::Full,
            _ => ResultPrecision::Half,
        }
    }
    pub fn use_gpu(&self) -> bool {
        self.gpu_supported
            && self.render_data.scene.compositor_device == SCE_COMPOSITOR_DEVICE_GPU
    }
    pub fn needed_viewer_output(&self) -> bool { !self.render_data.render }

    /// Plan + perform input creation: returns the path taken and the
    /// resulting linear-float image record.
    pub fn create_result_from_input(&self, input: &ImBuf) -> (InputPath, ImBuf) {
        let size = (input.x, input.y);
        if !self.use_gpu() {
            return (InputPath::CpuSharedFloat, to_linear_float(input));
        }
        let input_is_byte = !input.is_float();
        let needs_convert = input_is_byte || input.colorspace != self.linear_colorspace;
        if needs_convert {
            // Byte inputs are premultiplied during conversion upstream.
            let mut image = to_linear_float(input);
            image.x = size.0;
            image.y = size.1;
            (InputPath::GpuConvert, image)
        } else {
            (InputPath::GpuUploadFloat, input.clone())
        }
    }

    /// Write a compositor output into the target image record.
    /// `result` is either a single color or a full image with translation.
    pub fn write_output(&mut self, result: &CompositorResult, image: &mut ImBuf) {
        match result {
            CompositorResult::SingleColor(color) => {
                let mut filled = ImBuf::new_float(image.x, image.y);
                if let ImageData::Float(px) = &mut filled.data {
                    for p in px.chunks_exact_mut(4) {
                        p.copy_from_slice(color);
                    }
                }
                filled.colorspace = self.linear_colorspace.clone();
                *image = filled;
            }
            CompositorResult::Image { image: src, translation, min_alpha } => {
                self.result_translation = *translation;
                let mut out = src.clone();
                out.colorspace = self.linear_colorspace.clone();
                let _ = min_alpha; // decides RGB vs RGBA color mode upstream
                *image = out;
            }
            CompositorResult::Invalid => {}
        }
    }

    /// Viewer write realizes domain transforms first when needed; the
    /// realization is modelled by the `needs_realization` flag.
    pub fn write_viewer_impl(
        &mut self, result: &CompositorResult, image: &mut ImBuf,
        needs_realization: bool, realized: Option<&CompositorResult>,
    ) {
        if needs_realization {
            if let Some(realized) = realized {
                self.write_output(realized, image);
                return;
            }
        }
        self.write_output(result, image);
    }

    /// Write every output that should compute; returns identifiers written.
    pub fn write_outputs(
        &mut self,
        outputs: &[(String, CompositorResult, bool)],
        output_image: &mut ImBuf,
    ) -> Vec<String> {
        let mut written = Vec::new();
        for (identifier, result, should_compute) in outputs {
            if !should_compute { continue; }
            self.write_viewer_impl(result, output_image, false, None);
            written.push(identifier.clone());
        }
        written
    }

    /// Reference counts for group outputs: only the first color output is
    /// needed, and only for renders or when it doubles as the viewer.
    pub fn set_output_refcount(
        &self, outputs: &[(String, ResultType)],
    ) -> Vec<(String, i32)> {
        let use_group_output_as_viewer = !self.has_viewer && self.needed_viewer_output();
        let group_output_needed = self.render_data.render || use_group_output_as_viewer;
        outputs.iter().enumerate().map(|(i, (identifier, ty))| {
            let is_needed = group_output_needed && i == 0 && *ty == ResultType::Color;
            (identifier.clone(), if is_needed { 1 } else { 0 })
        }).collect()
    }
}

#[derive(Clone, Debug)]
pub enum CompositorResult {
    SingleColor([f32; 4]),
    Image { image: ImBuf, translation: [f32; 2], min_alpha: f32 },
    Invalid,
}

fn to_linear_float(input: &ImBuf) -> ImBuf {
    match &input.data {
        ImageData::Float(_) => input.clone(),
        ImageData::Byte(px) => {
            let mut image = ImBuf::new_float(input.x, input.y);
            if let ImageData::Float(dst) = &mut image.data {
                for (src, d) in px.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                    let a = src[3] as f32 / 255.0;
                    d[0] = src[0] as f32 / 255.0 * a;
                    d[1] = src[1] as f32 / 255.0 * a;
                    d[2] = src[2] as f32 / 255.0 * a;
                    d[3] = a;
                }
            }
            image
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rna_value_types() {
        let props = InputProps { is_value_type: true, float_value: 0.5,
                                 float_array: vec![1.0, 2.0], ..Default::default() };
        assert_eq!(set_single_input_from_rna_value(&props, SOCK_FLOAT, None),
                   Some(SingleValue::Float(0.5)));
        assert_eq!(set_single_input_from_rna_value(&props, SOCK_VECTOR, Some(2)),
                   Some(SingleValue::Float2([1.0, 2.0])));
        let not_value = InputProps { is_value_type: false, ..props.clone() };
        assert_eq!(set_single_input_from_rna_value(&not_value, SOCK_FLOAT, None), None);
    }
    #[test]
    fn refcount_first_color_only() {
        let mut ctx = CompositorContext::new(CompositorRenderData {
            render: true, ..Default::default()
        });
        let outputs = vec![("Image".to_string(), ResultType::Color),
                           ("Alpha".to_string(), ResultType::Float)];
        assert_eq!(ctx.set_output_refcount(&outputs),
                   vec![("Image".to_string(), 1), ("Alpha".to_string(), 0)]);
        ctx.has_viewer = true;
        ctx.render_data.render = false;
        assert_eq!(ctx.set_output_refcount(&outputs)[0].1, 0);
    }
    #[test]
    fn single_color_fill() {
        let mut ctx = CompositorContext::new(CompositorRenderData::default());
        let mut image = ImBuf::new_byte(2, 1);
        ctx.write_output(&CompositorResult::SingleColor([1.0, 0.0, 0.0, 1.0]), &mut image);
        assert!(image.is_float());
    }
}
