//! Color eyedropper (`UI_OT_eyedropper_color`): sample a color from
//! image/node/clip/3D-view editors (HDR-aware), window pixels or the
//! desktop, accumulate by dragging, convert between scene-linear and
//! display space depending on property subtype, restore on cancel.
//! Also Cryptomatte picking (view3d material/object, render and
//! image passes) for the cryptomatte node.
//!
//! Pixel sources and OCIO transforms are stand-ins (sRGB EOTF model);
//! sampling dispatch, accumulation and modal flow are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_color.cc";
pub const ORIGINAL_LINES: u32 = 725;
pub const STATUS: &str = "written-partial: OCIO display transform, viewport/cryptomatte sessions and pixel reads are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType { Image, Node, Clip, View3d, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertySubType { Color, ColorGamma, Other }

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
pub fn srgb_to_scene_linear_v3(col: [f32; 3]) -> [f32; 3] {
    [srgb_to_linear(col[0]), srgb_to_linear(col[1]), srgb_to_linear(col[2])]
}
pub fn scene_linear_to_display_v3(col: [f32; 3]) -> [f32; 3] {
    [linear_to_srgb(col[0]), linear_to_srgb(col[1]), linear_to_srgb(col[2])]
}

/// Pixel sources available at the cursor (stand-in query result).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SampleSources {
    pub space: SpaceType,
    pub image_color: Option<[f32; 3]>,
    pub node_color: Option<[f32; 3]>,
    pub clip_color: Option<[f32; 3]>,
    pub viewport_color: Option<[f32; 3]>,
    pub window_pixel: Option<[f32; 3]>,
    pub desktop_pixel: Option<[f32; 3]>,
}
impl Default for SpaceType { fn default() -> Self { Self::Other } }

/// `eyedropper_color_sample_fl`: HDR editor sources first (already
/// scene-linear), then window pixels (display -> linear), then
/// desktop cursor sample (sRGB -> linear).
pub fn eyedropper_color_sample_fl(sources: &SampleSources, has_viewport_session: bool)
    -> Option<[f32; 3]>
{
    let editor = match sources.space {
        SpaceType::Image => sources.image_color,
        SpaceType::Node => sources.node_color,
        SpaceType::Clip => sources.clip_color,
        SpaceType::View3d if has_viewport_session => sources.viewport_color,
        _ => None,
    };
    if let Some(col) = editor { return Some(col); }
    if let Some(col) = sources.window_pixel {
        return Some(srgb_to_scene_linear_v3(col));
    }
    if let Some(col) = sources.desktop_pixel {
        return Some(srgb_to_scene_linear_v3(col));
    }
    None
}

/// Cryptomatte pass-name helpers.
pub const CRYPTOMATTE_MATERIAL_SUFFIX: &str = "CryptoMaterial";
pub const CRYPTOMATTE_OBJECT_SUFFIX: &str = "CryptoObject";
pub fn cryptomatte_id_name(type_name: &str, object_name: &str, material_name: Option<&str>)
    -> Option<String>
{
    if type_name.ends_with(CRYPTOMATTE_MATERIAL_SUFFIX) {
        material_name.map(Into::into)
    } else if type_name.ends_with(CRYPTOMATTE_OBJECT_SUFFIX) {
        Some(object_name.to_string())
    } else {
        None
    }
}
/// Hash a name into a cryptomatte id color (deterministic stand-in
/// for the MurmurHash-based upstream encoding).
pub fn cryptomatte_hash_color(name: &str) -> [f32; 3] {
    let mut h: u32 = 0x9747_b28c;
    for b in name.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= h >> 15;
    }
    let f = |shift: u32| ((h >> shift) & 0xff) as f32 / 255.0;
    [f(0), f(8), f(16)]
}
/// Sample a render pass buffer at normalized position.
pub fn cryptomatte_sample_render(prefix: &str, layer_name: &str,
                                 pass_names: &[String], fpos: (f32, f32),
                                 rect: (i32, i32), buffer: &[f32]) -> Option<[f32; 3]> {
    // Pass name must start with "<layer>.<prefix>" (or just prefix).
    let expected = if layer_name.is_empty() { prefix.to_string() }
                   else { format!("{layer_name}.{prefix}") };
    if !pass_names.iter().any(|p| p.starts_with(&expected)) { return None; }
    let x = (fpos.0 * rect.0 as f32) as i32;
    let y = (fpos.1 * rect.1 as f32) as i32;
    if x < 0 || y < 0 || x >= rect.0 || y >= rect.1 { return None; }
    let offset = 4 * (y * rect.0 + x) as usize;
    if offset + 2 >= buffer.len() { return None; }
    Some([buffer[offset], buffer[offset + 1], buffer[offset + 2]])
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColorAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    SetPropertyColor { col: [f32; 4] },
    PropertyUpdate,
    DrawSampleText { xy: (i32, i32), text: String },
    WorkspaceStatus { confirm: bool, cancel: bool },
    UndoPush { name: String },
    ReportError { message: String },
}

#[derive(Clone, Debug)]
pub struct Eyedropper {
    pub display: Option<String>,
    pub owner: String,
    pub prop: String,
    pub index: i32,
    pub is_undo: bool,
    pub is_set: bool,
    pub init_col: [f32; 3],
    pub accum_start: bool,
    pub accum_col: [f32; 3],
    pub accum_tot: i32,
    pub sample_text: String,
    pub is_cryptomatte: bool,
    pub actions: Vec<ColorAction>,
}

impl Eyedropper {
    /// Init validation: float array property, length >= 3, color subtype.
    pub fn init(owner: &str, prop: &str, subtype: PropertySubType, array_length: i32,
                editable: bool, current: [f32; 4], display_device: Option<&str>,
                is_cryptomatte: bool) -> Option<Self> {
        if !editable || array_length < 3
            || !matches!(subtype, PropertySubType::Color | PropertySubType::ColorGamma)
        {
            return None;
        }
        // Display transform only for gamma (display-referred) props.
        let display = if subtype == PropertySubType::Color {
            None
        } else {
            display_device.map(Into::into)
        };
        let mut init_col = [current[0], current[1], current[2]];
        if display.is_some() {
            init_col = srgb_to_scene_linear_v3(init_col);
        }
        Some(Self { display, owner: owner.into(), prop: prop.into(), index: 0,
            is_undo: false, is_set: false, init_col, accum_start: false,
            accum_col: [0.0; 3], accum_tot: 0, sample_text: String::new(),
            is_cryptomatte, actions: Vec::new() })
    }
    /// Init from `prop_data_path`; empty/unresolvable path fails.
    pub fn init_from_path(path: &str, resolved: Option<(&str, &str)>) -> Result<(), String> {
        if path.is_empty() { return Err(String::new()); }
        match resolved {
            Some(_) => Ok(()),
            None => Err(format!("Could not resolve path '{path}'")),
        }
    }

    /// Set sampled RGB, maintaining alpha; converts to display space
    /// when a display transform applies.
    pub fn color_set(&mut self, col: [f32; 3], current_alpha: f32) {
        let conv = if self.display.is_some() {
            scene_linear_to_display_v3(col)
        } else { col };
        self.actions.push(ColorAction::SetPropertyColor {
            col: [conv[0], conv[1], conv[2], current_alpha] });
        self.actions.push(ColorAction::PropertyUpdate);
        self.is_set = true;
    }
    pub fn sample(&mut self, sources: &SampleSources, current_alpha: f32) -> bool {
        let Some(col) = eyedropper_color_sample_fl(sources, true) else { return false };
        if self.accum_start {
            for i in 0..3 { self.accum_col[i] += col[i]; }
            self.accum_tot += 1;
            let n = self.accum_tot as f32;
            let avg = [self.accum_col[0] / n, self.accum_col[1] / n, self.accum_col[2] / n];
            self.color_set(avg, current_alpha);
        } else {
            self.color_set(col, current_alpha);
        }
        true
    }
    pub fn invoke(&mut self) -> OperatorStatus {
        self.actions.push(ColorAction::CursorModalSetEyedropper);
        self.actions.push(ColorAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    pub fn cancel(&mut self, current_alpha: f32) {
        if self.is_set {
            let init = self.init_col;
            self.color_set(init, current_alpha);
        }
        self.exit();
    }
    fn exit(&mut self) {
        self.actions.push(ColorAction::CursorModalRestore);
        self.actions.push(ColorAction::WorkspaceStatus { confirm: false, cancel: false });
    }
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_motion: bool,
                 sources: &SampleSources, current_alpha: f32) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(current_alpha); OperatorStatus::Cancelled }
            Some(2) => {
                self.sample(sources, current_alpha);
                self.exit();
                if self.is_undo {
                    self.actions.push(ColorAction::UndoPush { name: "Eyedropper".into() });
                }
                OperatorStatus::Finished
            }
            Some(3) => { // SAMPLE_BEGIN: start accumulating.
                self.accum_start = true;
                self.accum_col = [0.0; 3];
                self.accum_tot = 0;
                self.sample(sources, current_alpha);
                OperatorStatus::RunningModal
            }
            Some(4) => { // SAMPLE_RESET
                self.accum_start = false;
                self.accum_tot = 0;
                let init = self.init_col;
                self.color_set(init, current_alpha);
                OperatorStatus::RunningModal
            }
            _ if mouse_motion => {
                self.sample(sources, current_alpha);
                self.actions.push(ColorAction::WorkspaceStatus { confirm: true, cancel: true });
                OperatorStatus::RunningModal
            }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self, sources: &SampleSources, current_alpha: f32) -> OperatorStatus {
        if self.sample(sources, current_alpha) { OperatorStatus::Finished }
        else { OperatorStatus::Cancelled }
    }
}

pub fn eyedropper_poll(button_is_color: bool) -> bool { button_is_color }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
    pub properties: &'static [(&'static str, &'static str)],
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Eyedropper", idname: "UI_OT_eyedropper_color",
        description: "Sample a color from the Blender window to store in a property",
        invoke: "eyedropper_invoke", modal: "eyedropper_modal", cancel: "eyedropper_cancel",
        exec: "eyedropper_exec", poll: "eyedropper_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL",
        properties: &[("prop_data_path", "string")] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_dispatch_and_conversion() {
        let mut s = SampleSources { space: SpaceType::Image,
            image_color: Some([0.5, 0.25, 0.125]), window_pixel: Some([1.0, 1.0, 1.0]),
            ..Default::default() };
        assert_eq!(eyedropper_color_sample_fl(&s, true), Some([0.5, 0.25, 0.125]));
        s.space = SpaceType::Other;
        assert_eq!(eyedropper_color_sample_fl(&s, true), Some([1.0, 1.0, 1.0]));
        assert!((srgb_to_linear(linear_to_srgb(0.3)) - 0.3).abs() < 1e-5);
    }
    #[test]
    fn init_validation_and_accumulation() {
        assert!(Eyedropper::init("M", "color", PropertySubType::Other, 3, true,
                                 [0.0; 4], None, false).is_none());
        let mut eye = Eyedropper::init("M", "color", PropertySubType::Color, 4, true,
                                       [0.1, 0.2, 0.3, 1.0], Some("sRGB"), false).unwrap();
        assert!(eye.display.is_none());
        let src = |c: [f32; 3]| SampleSources { space: SpaceType::Node,
            node_color: Some(c), ..Default::default() };
        eye.modal(Some(3), false, &src([1.0, 0.0, 0.0]), 1.0);
        eye.modal(None, true, &src([0.0, 1.0, 0.0]), 1.0);
        let last = eye.actions.iter().rev().find_map(|a| match a {
            ColorAction::SetPropertyColor { col } => Some(*col), _ => None }).unwrap();
        assert_eq!(last, [0.5, 0.5, 0.0, 1.0]);
        eye.modal(Some(1), false, &src([0.0; 3]), 1.0);
        let restored = eye.actions.iter().rev().find_map(|a| match a {
            ColorAction::SetPropertyColor { col } => Some(*col), _ => None }).unwrap();
        assert_eq!(restored, [0.1, 0.2, 0.3, 1.0]);
    }
    #[test]
    fn cryptomatte_helpers() {
        assert_eq!(cryptomatte_id_name("ViewLayer.CryptoMaterial", "Cube", Some("Mat"))
                   .as_deref(), Some("Mat"));
        assert_eq!(cryptomatte_id_name("CryptoObject", "Cube", None).as_deref(), Some("Cube"));
        let buf = vec![0.1, 0.2, 0.3, 1.0, 0.4, 0.5, 0.6, 1.0];
        let col = cryptomatte_sample_render("CryptoObject", "ViewLayer",
            &["ViewLayer.CryptoObject".to_string()], (0.75, 0.0), (2, 1), &buf);
        assert_eq!(col, Some([0.4, 0.5, 0.6]));
        assert_ne!(cryptomatte_hash_color("Cube"), cryptomatte_hash_color("Sphere"));
    }
}
