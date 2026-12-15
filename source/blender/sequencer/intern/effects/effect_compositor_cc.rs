// Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_compositor.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_compositor.cc";
pub const ORIGINAL_LINES: u32 = 344;
pub const STATUS: &str = "written-partial: node-group evaluation/GPU context modelled as an input-mapping plan plus caller-supplied evaluation; RNA property sync modelled as state";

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

pub const STRIP_TYPE_COMPOSITOR: u32 = 16;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompositorEffectVars {
    pub node_group: Option<String>,
    pub node_group_missing: bool,
    pub has_system_properties: bool,
    /// Exposed input values by socket identifier.
    pub input_values: Vec<(String, InputProps)>,
}

#[derive(Clone, Debug, Default)]
pub struct CompositorStrip {
    pub strip_type: u32,
    pub has_input1: bool,
    pub effectdata: Option<CompositorEffectVars>,
}
pub fn init_compositor_effect(strip: &mut CompositorStrip) {
    strip.effectdata = Some(CompositorEffectVars::default());
}
pub fn free_compositor_effect(strip: &mut CompositorStrip) {
    strip.effectdata = None;
}
pub fn copy_compositor_effect(dst: &mut CompositorStrip, src: &CompositorStrip) {
    dst.effectdata = src.effectdata.clone();
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { NoInput, DoEffect }
pub fn early_out_compositor(strip: &CompositorStrip) -> EarlyOut {
    if !strip.has_input1 { EarlyOut::NoInput } else { EarlyOut::DoEffect }
}

/// Where one interface input's value comes from during evaluation.
#[derive(Clone, Debug, PartialEq)]
pub enum InputSource {
    /// First float input: the effect fader factor.
    Factor(f32),
    /// First/second color input: strip input image 1/2.
    Image1,
    Image2,
    /// Exposed RNA property value.
    RnaValue(Option<SingleValue>),
    Invalid,
}

/// Map interface inputs to sources, in order, as upstream evaluation does.
pub fn map_effect_inputs(
    sockets: &[InterfaceSocket],
    vars: &CompositorEffectVars,
    factor: f32,
    has_input1: bool,
    has_input2: bool,
) -> Vec<(String, InputSource)> {
    let mut float_counter = 0;
    let mut color_counter = 0;
    sockets.iter().map(|socket| {
        let source = if socket.socket_type == SOCK_FLOAT && float_counter == 0 {
            float_counter += 1;
            InputSource::Factor(factor)
        } else if socket.socket_type == SOCK_RGBA && color_counter == 0 && has_input1 {
            color_counter += 1;
            InputSource::Image1
        } else if socket.socket_type == SOCK_RGBA && color_counter == 1 && has_input2 {
            color_counter += 1;
            InputSource::Image2
        } else if socket.valid_socket_type {
            let props = vars.input_values.iter()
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

#[derive(Clone, Debug)]
pub struct CompositorEffectContext {
    pub node_group: Option<String>,
    pub has_input1: bool,
    pub has_input2: bool,
    pub output_size: (i32, i32),
    pub factor: f32,
    pub has_viewer: bool,
    pub use_gpu: bool,
}
impl CompositorEffectContext {
    pub fn compositing_domain(&self) -> (i32, i32) { self.output_size }
}

/// Execute the effect. Without a node group the output is opaque black;
/// with one, `evaluate` stands in for node-group evaluation and returns
/// the output image plus result translation.
pub fn do_compositor_effect(
    context: &RenderData,
    strip: &CompositorStrip,
    fac: f32,
    src1: &SeqResult,
    src2: &SeqResult,
    evaluate: &dyn Fn(&[(String, InputSource)]) -> (ImBuf, [f32; 2]),
    sockets: &[InterfaceSocket],
) -> SeqResult {
    let vars = strip.effectdata.clone().unwrap_or_default();
    if vars.node_group.is_none() {
        let mut image = ImBuf::new_float(context.rectx, context.recty);
        if let ImageData::Float(px) = &mut image.data {
            for p in px.chunks_exact_mut(4) {
                p.copy_from_slice(&[0.0, 0.0, 0.0, 1.0]);
            }
        }
        return SeqResult { image: Some(image), is_opaque_before_transform: true,
                           translation: [0.0, 0.0] };
    }
    let inputs = map_effect_inputs(sockets, &vars, fac,
                                   src1.is_valid(), src2.is_valid());
    let (image, translation) = evaluate(&inputs);
    SeqResult {
        is_opaque_before_transform: !image.can_contain_alpha(),
        image: Some(image),
        translation,
    }
}

/// Sync exposed properties with the node group interface. Missing groups
/// keep existing values so they do not revert to defaults.
pub fn compositor_effect_nodes_update_interface(strip: &mut CompositorStrip) -> bool {
    if strip.strip_type != STRIP_TYPE_COMPOSITOR || strip.effectdata.is_none() {
        return false;
    }
    let vars = strip.effectdata.as_mut().unwrap();
    if !vars.has_system_properties {
        vars.has_system_properties = true;
    }
    if vars.node_group.is_none() || vars.node_group_missing {
        return false;
    }
    true // properties synced; sequencer strips tagged for update upstream
}

/// Which interface inputs are used/visible. Fader and image inputs are
/// treated as unknown so conditional usage is not inferred away;
/// `inferred` carries the nodes-system inference for the rest.
pub fn compositor_effect_nodes_input_usages(
    strip: &CompositorStrip,
    sockets: &[InterfaceSocket],
    num_image_inputs: i32,
    inferred: &[(bool, bool)],
) -> (Vec<bool>, Vec<bool>) {
    let vars = match &strip.effectdata {
        Some(v) if strip.strip_type == STRIP_TYPE_COMPOSITOR => v,
        _ => return (Vec::new(), Vec::new()),
    };
    if vars.node_group.is_none() || vars.node_group_missing || sockets.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut used = Vec::with_capacity(sockets.len());
    let mut visible = Vec::with_capacity(sockets.len());
    let mut float_counter = 0;
    let mut color_counter = 0;
    for (i, socket) in sockets.iter().enumerate() {
        let forced_unknown =
            if socket.socket_type == SOCK_FLOAT && float_counter == 0 {
                float_counter += 1;
                true
            } else if socket.socket_type == SOCK_RGBA && color_counter < num_image_inputs {
                color_counter += 1;
                true
            } else {
                false
            };
        if forced_unknown {
            used.push(true);
            visible.push(true);
        } else {
            let (u, v) = inferred.get(i).copied().unwrap_or((false, false));
            used.push(u);
            visible.push(v);
        }
    }
    (used, visible)
}

pub fn compositor_effect_get_handle() -> &'static str { "compositor" }

#[cfg(test)]
mod tests {
    use super::*;
    fn socket(id: &str, ty: i16) -> InterfaceSocket {
        InterfaceSocket { identifier: id.into(), socket_type: ty,
                          dimensions: None, valid_socket_type: true }
    }
    #[test]
    fn input_mapping_order() {
        let sockets = vec![socket("Factor", SOCK_FLOAT), socket("Image", SOCK_RGBA),
                           socket("Image2", SOCK_RGBA), socket("Gain", SOCK_FLOAT)];
        let vars = CompositorEffectVars {
            node_group: Some("g".into()),
            input_values: vec![("Gain".into(), InputProps {
                is_value_type: true, float_value: 2.0, ..Default::default() })],
            ..Default::default()
        };
        let mapped = map_effect_inputs(&sockets, &vars, 0.5, true, true);
        assert_eq!(mapped[0].1, InputSource::Factor(0.5));
        assert_eq!(mapped[1].1, InputSource::Image1);
        assert_eq!(mapped[2].1, InputSource::Image2);
        assert_eq!(mapped[3].1, InputSource::RnaValue(Some(SingleValue::Float(2.0))));
    }
    #[test]
    fn no_group_is_opaque_black() {
        let context = RenderData { rectx: 2, recty: 2, ..Default::default() };
        let strip = CompositorStrip { strip_type: STRIP_TYPE_COMPOSITOR,
            effectdata: Some(CompositorEffectVars::default()), ..Default::default() };
        let out = do_compositor_effect(&context, &strip, 1.0,
            &SeqResult::default(), &SeqResult::default(),
            &|_| panic!("must not evaluate"), &[]);
        assert!(out.is_opaque_before_transform);
        assert_eq!(early_out_compositor(&strip), EarlyOut::NoInput);
    }
}
