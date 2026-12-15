// Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_compositor.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_compositor.cc";
pub const ORIGINAL_LINES: u32 = 346;
pub const STATUS: &str = "written-partial: node-group evaluation/GPU context and mask rendering modelled as input-mapping plan plus caller-supplied evaluation; panel modelled as plan";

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
#[derive(Clone, Debug, Default, PartialEq)]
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

pub const SEQ_MODIFIER_TYPE_COMPOSITOR: u32 = 9;
pub const STRIP_MASK_INPUT_STRIP: u32 = 0;
pub const STRIP_MASK_INPUT_ID: u32 = 1;
pub const STRIP_MASK_TIME_RELATIVE: u32 = 0;
pub const STRIP_MASK_TIME_ABSOLUTE: u32 = 1;
pub const SEQ_COMP_MOD_NONE: u8 = 0;
pub const SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR: u8 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequencerCompositorModifierData {
    pub flag: u8,
    pub node_group: Option<String>,
    pub node_group_missing: bool,
    pub has_system_properties: bool,
    pub mask_input_type: u32,
    pub mask_time: u32,
    pub has_mask_strip: bool,
    pub has_mask_id: bool,
    pub mask_id_sfra: i32,
    pub input_values: Vec<(String, InputProps)>,
}
impl SequencerCompositorModifierData {
    pub fn is_mask_used(&self) -> bool {
        if self.mask_input_type == STRIP_MASK_INPUT_STRIP {
            self.has_mask_strip
        } else {
            self.has_mask_id
        }
    }
}

pub fn compositor_modifier_nodes_update_interface(
    data: &mut SequencerCompositorModifierData,
) -> bool {
    if !data.has_system_properties {
        data.has_system_properties = true;
    }
    if data.node_group.is_none() || data.node_group_missing {
        return false;
    }
    true
}

pub fn compositor_modifier_init_data(data: &mut SequencerCompositorModifierData) {
    data.node_group = None;
}

/// Where one interface input's value comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum InputSource {
    /// First socket: the strip image (must be color).
    Image,
    /// Second socket when a mask is used: the mask.
    Mask,
    RnaValue(Option<SingleValue>),
    Invalid,
}

pub fn map_modifier_inputs(
    sockets: &[InterfaceSocket], data: &SequencerCompositorModifierData,
) -> Vec<(String, InputSource)> {
    let is_mask_used = data.is_mask_used();
    sockets.iter().enumerate().map(|(i, socket)| {
        let source = if i == 0 {
            if socket.socket_type == SOCK_RGBA { InputSource::Image }
            else { InputSource::Invalid }
        } else if is_mask_used && i == 1 {
            if socket.socket_type == SOCK_RGBA { InputSource::Mask }
            else { InputSource::Invalid }
        } else if socket.valid_socket_type {
            let props = data.input_values.iter()
                .find(|(id, _)| id == &socket.identifier)
                .map(|(_, p)| p.clone())
                .unwrap_or_default();
            InputSource::RnaValue(rna_value(&props, socket))
        } else {
            InputSource::Invalid
        };
        (socket.identifier.clone(), source)
    }).collect()
}

fn rna_value(props: &InputProps, socket: &InterfaceSocket) -> Option<SingleValue> {
    if socket.socket_type == SOCK_CLOSURE {
        return Some(SingleValue::Closure(socket.identifier.clone()));
    }
    if !props.is_value_type {
        return None;
    }
    Some(match socket.socket_type {
        SOCK_FLOAT => SingleValue::Float(props.float_value),
        SOCK_RGBA => {
            let mut c = [0.0; 4];
            for (i, v) in props.float_array.iter().take(4).enumerate() { c[i] = *v; }
            SingleValue::Color(c)
        }
        SOCK_BOOLEAN => SingleValue::Bool(props.bool_value),
        SOCK_INT => SingleValue::Int(props.int_value),
        SOCK_STRING => SingleValue::Text(props.string_value.clone()),
        _ => return None,
    })
}

/// Frame index for mask-ID sampling.
pub fn mask_frame_index(
    data: &SequencerCompositorModifierData, timeline_frame: i32, strip_start: i32,
) -> i32 {
    if data.mask_time == STRIP_MASK_TIME_RELATIVE {
        data.mask_id_sfra + timeline_frame - strip_start
    } else {
        timeline_frame
    }
}

#[derive(Clone, Debug)]
pub struct CompositorModifierContext {
    pub output_size: (i32, i32),
    pub timeline_frame: i32,
    pub has_viewer: bool,
    pub owns_mask: bool,
    pub mask_allocated: bool,
}
impl CompositorModifierContext {
    pub fn compositing_domain(&self) -> (i32, i32) { self.output_size }
    pub fn free_resources(&mut self) {
        self.mask_allocated = false;
        self.owns_mask = false;
    }
}

/// Apply the modifier. No node group = no-op. `evaluate` stands in for
/// node-group evaluation, receiving the input mapping.
pub fn compositor_modifier_apply(
    data: &SequencerCompositorModifierData,
    sockets: &[InterfaceSocket],
    result: &mut SeqResult,
    evaluate: &dyn Fn(&[(String, InputSource)], &SeqResult) -> (ImBuf, [f32; 2]),
) {
    if data.node_group.is_none() {
        return;
    }
    let inputs = map_modifier_inputs(sockets, data);
    let (image, translation) = evaluate(&inputs, result);
    result.image = Some(image);
    result.translation[0] += translation[0];
    result.translation[1] += translation[1];
}

/// Panel plan: compositor nodes modifier UI for the modifier pointer.
pub fn modifier_panel_get_property_pointers() -> &'static str { "modifier" }
pub fn compositor_modifier_panel_draw() -> Vec<&'static str> {
    vec!["node_group", "inputs"]
}
pub fn compositor_modifier_register() -> u32 { SEQ_MODIFIER_TYPE_COMPOSITOR }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_apply: bool, pub has_panel_register: bool,
}
pub const SEQ_MODIFIER_TYPE_COMPOSITOR_INFO: TypeInfo = TypeInfo {
    idname: "Compositor", name: "Compositor",
    struct_name: "SequencerCompositorModifierData",
    has_init_data: true, has_apply: true, has_panel_register: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn socket(id: &str, ty: i16) -> InterfaceSocket {
        InterfaceSocket { identifier: id.into(), socket_type: ty,
                          dimensions: None, valid_socket_type: true }
    }
    #[test]
    fn image_then_mask_then_values() {
        let data = SequencerCompositorModifierData {
            node_group: Some("g".into()), has_mask_strip: true,
            ..Default::default()
        };
        let sockets = vec![socket("Image", SOCK_RGBA), socket("Mask", SOCK_RGBA),
                           socket("Gain", SOCK_FLOAT)];
        let mapped = map_modifier_inputs(&sockets, &data);
        assert_eq!(mapped[0].1, InputSource::Image);
        assert_eq!(mapped[1].1, InputSource::Mask);
        assert!(matches!(mapped[2].1, InputSource::RnaValue(_)));
    }
    #[test]
    fn no_group_no_op_and_mask_frames() {
        let data = SequencerCompositorModifierData::default();
        let mut result = SeqResult::default();
        compositor_modifier_apply(&data, &[], &mut result, &|_, _| panic!("no evaluate"));
        assert!(result.image.is_none());
        let mut data = SequencerCompositorModifierData {
            mask_id_sfra: 5, ..Default::default()
        };
        assert_eq!(mask_frame_index(&data, 20, 10), 15);
        data.mask_time = STRIP_MASK_TIME_ABSOLUTE;
        assert_eq!(mask_frame_index(&data, 20, 10), 20);
    }
}
