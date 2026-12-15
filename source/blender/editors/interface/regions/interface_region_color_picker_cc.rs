//! Color-picker popup region: RGB/HSV(HSL) conversion with hue-preserving
//! compat variants, linear/perceptual slider state without numerical
//! drift while editing, hex field, hide/reveal of slider sets, tooltips
//! and block layout plan over stand-ins. RNA/color-management execution
//! is recorded as actions; perceptual space uses the sRGB transfer curve
//! as the stand-in for the color-picking role.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_color_picker.cc";
pub const ORIGINAL_LINES: u32 = 1227;
pub const STATUS: &str = "written-partial: live RNA property access, OCIO color management, recents persistence, block/button creation";

pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const RETURN_OK: i32 = 1;
pub const RETURN_CANCEL: i32 = 2;
pub const RETURN_UPDATE: i32 = 3;

pub fn picker_total_w(ui_scale: f32) -> f32 {
    180.0 * ui_scale
}
pub fn picker_bar(ui_scale: f32, pixelsize: f32) -> f32 {
    8.0 * ui_scale + 6.0 * pixelsize
}
pub fn picker_space(ui_scale: f32) -> f32 {
    8.0 * ui_scale
}
pub fn picker_w(ui_scale: f32, pixelsize: f32) -> f32 {
    picker_total_w(ui_scale) - picker_bar(ui_scale, pixelsize) - picker_space(ui_scale)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickerType {
    Rgb = 0,
    #[default]
    Hsv = 1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickerSpace {
    Linear = 0,
    #[default]
    Perceptual = 1,
}
pub fn picker_type_from_name(name: &str) -> PickerType {
    if name == "RGB" {
        PickerType::Rgb
    } else {
        PickerType::Hsv
    }
}
pub fn picker_type_name(t: PickerType) -> &'static str {
    match t {
        PickerType::Hsv => "HSV",
        PickerType::Rgb => "RGB",
    }
}
pub fn picker_space_name(s: PickerSpace) -> &'static str {
    match s {
        PickerSpace::Linear => "LINEAR",
        PickerSpace::Perceptual => "PERCEPTUAL",
    }
}
pub fn picker_space_from_name(name: &str) -> PickerSpace {
    if name == "LINEAR" {
        PickerSpace::Linear
    } else {
        PickerSpace::Perceptual
    }
}

/// Persisted picker preferences (recents "color_picker" section stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorPickerPrefs {
    pub picker_type: PickerType,
    pub space: PickerSpace,
}
impl Default for ColorPickerPrefs {
    fn default() -> Self {
        Self {
            picker_type: picker_type_from_name(""),
            space: picker_space_from_name(""),
        }
    }
}
impl ColorPickerPrefs {
    pub fn from_recents(type_name: &str, space_name: &str) -> Self {
        Self {
            picker_type: picker_type_from_name(type_name),
            space: picker_space_from_name(space_name),
        }
    }
    pub fn to_recents(&self) -> (&'static str, &'static str) {
        (picker_type_name(self.picker_type), picker_space_name(self.space))
    }
}

/// User preference for the picker widget shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UserPickerShape {
    #[default]
    CircleHsv,
    CircleHsl,
    SquareSv,
    SquareHs,
    SquareHv,
}
impl UserPickerShape {
    pub fn is_hsl(&self) -> bool {
        *self == UserPickerShape::CircleHsl
    }
    pub fn is_square(&self) -> bool {
        matches!(self, Self::SquareSv | Self::SquareHs | Self::SquareHv)
    }
    pub fn third_channel_name(&self) -> &'static str {
        if self.is_hsl() {
            "Lightness"
        } else {
            "Value"
        }
    }
}

/// Snap near-0 / near-1 channels exactly (conversion rounding cleanup).
pub fn color_picker_rgb_round(rgb: &mut [f32; 3]) {
    for v in rgb.iter_mut() {
        if v.abs() < 5e-5 {
            *v = 0.0;
        } else if (1.0 - *v).abs() < 5e-5 {
            *v = 1.0;
        }
    }
}

pub fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == rgb[0] {
        ((rgb[1] - rgb[2]) / delta).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] {
        ((rgb[2] - rgb[0]) / delta + 2.0) / 6.0
    } else {
        ((rgb[0] - rgb[1]) / delta + 4.0) / 6.0
    };
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    [hue, sat, max]
}
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let h = hsv[0].rem_euclid(1.0) * 6.0;
    let c = hsv[2] * hsv[1];
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = hsv[2] - c;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + m, g + m, b + m]
}
pub fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let delta = max - min;
    let lightness = (max + min) * 0.5;
    let hue = rgb_to_hsv(rgb)[0];
    let sat = if delta == 0.0 {
        0.0
    } else if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    [hue, sat, lightness]
}
pub fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let c = (1.0 - (2.0 * hsl[2] - 1.0).abs()) * hsl[1];
    let h = hsl[0].rem_euclid(1.0) * 6.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = hsl[2] - c * 0.5;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + m, g + m, b + m]
}

pub fn color_picker_rgb_to_hsv(shape: UserPickerShape, rgb: [f32; 3]) -> [f32; 3] {
    if shape.is_hsl() {
        rgb_to_hsl(rgb)
    } else {
        rgb_to_hsv(rgb)
    }
}
pub fn color_picker_hsv_to_rgb(shape: UserPickerShape, hsv: [f32; 3]) -> [f32; 3] {
    if shape.is_hsl() {
        hsl_to_rgb(hsv)
    } else {
        hsv_to_rgb(hsv)
    }
}
/// Compat conversion: preserve previous hue (and saturation) when the new
/// color is achromatic/black so sliders do not jump.
pub fn color_picker_rgb_to_hsv_compat(
    shape: UserPickerShape,
    rgb: [f32; 3],
    previous: [f32; 3],
) -> [f32; 3] {
    let mut out = color_picker_rgb_to_hsv(shape, rgb);
    if out[1] == 0.0 {
        out[0] = previous[0];
    }
    if out[2] == 0.0 {
        out[0] = previous[0];
        out[1] = previous[1];
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PropSubtype {
    #[default]
    None,
    Color,
    ColorGamma,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorButtonInfo {
    pub subtype: PropSubtype,
    pub array_len: usize,
    pub block_is_gamma_picker: bool,
}
pub fn button_is_color_gamma(info: &ColorButtonInfo) -> bool {
    info.subtype == PropSubtype::ColorGamma || info.block_is_gamma_picker
}
pub fn button_color_has_alpha(info: &ColorButtonInfo) -> bool {
    matches!(info.subtype, PropSubtype::Color | PropSubtype::ColorGamma) && info.array_len == 4
}

/// sRGB transfer as perceptual stand-in.
pub fn linear_to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}
pub fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
pub fn scene_linear_to_perceptual_space(is_gamma: bool, rgb: &mut [f32; 3]) {
    if !is_gamma {
        for v in rgb.iter_mut() {
            *v = linear_to_srgb(*v);
        }
        color_picker_rgb_round(rgb);
    }
}
pub fn perceptual_to_scene_linear_space(is_gamma: bool, rgb: &mut [f32; 3]) {
    if !is_gamma {
        for v in rgb.iter_mut() {
            *v = srgb_to_linear(*v);
        }
        color_picker_rgb_round(rgb);
    }
}

/// Full picker state mirroring `ColorPicker`.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorPicker {
    pub rgb_perceptual_slider: [f32; 3],
    pub hsv_perceptual_slider: [f32; 3],
    pub hsv_linear_slider: [f32; 3],
    pub hsv_perceptual: [f32; 3],
    pub hsv_perceptual_init: [f32; 3],
    pub hexcol: String,
    pub has_alpha: bool,
    pub is_init: bool,
    pub shape: UserPickerShape,
}
impl Default for ColorPicker {
    fn default() -> Self {
        Self {
            rgb_perceptual_slider: [0.0; 3],
            hsv_perceptual_slider: [0.0; 3],
            hsv_linear_slider: [0.0; 3],
            hsv_perceptual: [0.0; 3],
            hsv_perceptual_init: [0.0; 3],
            hexcol: String::new(),
            has_alpha: false,
            is_init: false,
            shape: UserPickerShape::default(),
        }
    }
}

/// `color_picker_update_from_rgb_linear`: refresh all slider spaces,
/// skipping the set currently being edited to avoid numerical drift.
pub fn color_picker_update_from_rgb_linear(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    is_editing_sliders: bool,
    rgb_scene_linear: [f32; 3],
) {
    let editing = |t: PickerType, s: PickerSpace| {
        is_editing_sliders && prefs.picker_type == t && prefs.space == s
    };
    if !cp.is_init || !editing(PickerType::Rgb, PickerSpace::Perceptual) {
        cp.rgb_perceptual_slider = rgb_scene_linear;
        scene_linear_to_perceptual_space(is_gamma, &mut cp.rgb_perceptual_slider);
    }
    if !cp.is_init {
        cp.hsv_perceptual_slider =
            color_picker_rgb_to_hsv(cp.shape, cp.rgb_perceptual_slider);
    } else if !editing(PickerType::Hsv, PickerSpace::Perceptual) {
        cp.hsv_perceptual_slider = color_picker_rgb_to_hsv_compat(
            cp.shape,
            cp.rgb_perceptual_slider,
            cp.hsv_perceptual_slider,
        );
    }
    if !cp.is_init {
        cp.hsv_linear_slider = color_picker_rgb_to_hsv(cp.shape, rgb_scene_linear);
    } else if !editing(PickerType::Hsv, PickerSpace::Linear) {
        cp.hsv_linear_slider =
            color_picker_rgb_to_hsv_compat(cp.shape, rgb_scene_linear, cp.hsv_linear_slider);
    }
    color_picker_rgb_round(&mut cp.rgb_perceptual_slider);
    color_picker_rgb_round(&mut cp.hsv_perceptual_slider);
    color_picker_rgb_round(&mut cp.hsv_linear_slider);

    let mut perceptual = rgb_scene_linear;
    scene_linear_to_perceptual_space(is_gamma, &mut perceptual);
    if !cp.is_init {
        cp.hsv_perceptual = color_picker_rgb_to_hsv(cp.shape, perceptual);
        cp.hsv_perceptual_init = cp.hsv_perceptual;
    } else {
        cp.hsv_perceptual =
            color_picker_rgb_to_hsv_compat(cp.shape, perceptual, cp.hsv_perceptual);
    }
    cp.is_init = true;
}

/// Value pushed back to the originating button from the picker widget.
pub fn button_hsv_set(cp: &ColorPicker) -> [f32; 3] {
    color_picker_hsv_to_rgb(cp.shape, cp.hsv_perceptual)
}

pub fn rgba_float_to_uchar(rgba: [f32; 4]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = (rgba[i].clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out
}
/// Hex string in sRGB space (`#RRGGBB` or `#RRGGBBAA`).
pub fn format_hex(rgba_scene_linear: [f32; 4], is_gamma: bool, has_alpha: bool) -> String {
    let mut rgba = rgba_scene_linear;
    if !is_gamma {
        let mut rgb = [rgba[0], rgba[1], rgba[2]];
        scene_linear_to_perceptual_space(false, &mut rgb);
        rgba[..3].copy_from_slice(&rgb);
    }
    let b = rgba_float_to_uchar(rgba);
    if has_alpha {
        format!("#{:02X}{:02X}{:02X}{:02X}", b[0], b[1], b[2], b[3])
    } else {
        format!("#{:02X}{:02X}{:02X}", b[0], b[1], b[2])
    }
}
/// Parse `#RGB`, `#RRGGBB`, `#RRGGBBAA` (alpha preserved when absent).
pub fn hex_to_rgba(text: &str, current: [f32; 4]) -> Option<[f32; 4]> {
    let s = text.trim().trim_start_matches('#');
    let parse = |h: &str| u8::from_str_radix(h, 16).ok().map(|v| v as f32 / 255.0);
    match s.len() {
        3 => Some([
            parse(&s[0..1].repeat(2))?,
            parse(&s[1..2].repeat(2))?,
            parse(&s[2..3].repeat(2))?,
            current[3],
        ]),
        6 => Some([
            parse(&s[0..2])?,
            parse(&s[2..4])?,
            parse(&s[4..6])?,
            current[3],
        ]),
        8 => Some([
            parse(&s[0..2])?,
            parse(&s[2..4])?,
            parse(&s[4..6])?,
            parse(&s[6..8])?,
        ]),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PickerAction {
    SetButtonRgba { button_id: usize, rgba: [f32; 4] },
    DisableUndo(usize),
    SetHexText(String),
    UpdateButton(usize),
    SetMenuretval(i32),
    WriteRnaRgba([f32; 4]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerButtonKind {
    NumSlider,
    Text,
    Row,
    HsvCircle,
    HsvCube,
    Label,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PickerButton {
    pub id: usize,
    pub kind: PickerButtonKind,
    pub callback: &'static str,
    pub rna_index: i32,
    pub has_rna: bool,
    pub hidden: bool,
    pub shares_picker: bool,
}

/// `update_color_picker_buts_rgba`: refresh state, push RGBA to RNA
/// buttons (undo disabled), rewrite hex field, update all shared buttons.
pub fn update_color_picker_buts_rgba(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    is_editing_sliders: bool,
    rgba_scene_linear: [f32; 4],
    buttons: &[PickerButton],
) -> Vec<PickerAction> {
    color_picker_update_from_rgb_linear(
        cp,
        prefs,
        is_gamma,
        is_editing_sliders,
        [rgba_scene_linear[0], rgba_scene_linear[1], rgba_scene_linear[2]],
    );
    cp.hexcol = format_hex(rgba_scene_linear, is_gamma, cp.has_alpha);
    let mut actions = Vec::new();
    for bt in buttons {
        if !bt.shares_picker {
            continue;
        }
        if bt.has_rna {
            actions.push(PickerAction::SetButtonRgba {
                button_id: bt.id,
                rgba: rgba_scene_linear,
            });
            actions.push(PickerAction::DisableUndo(bt.id));
        } else if bt.kind == PickerButtonKind::Text {
            actions.push(PickerAction::SetHexText(cp.hexcol.clone()));
        }
        actions.push(PickerAction::UpdateButton(bt.id));
    }
    actions
}

fn finish_update(mut actions: Vec<PickerAction>, has_popup: bool) -> Vec<PickerAction> {
    if has_popup {
        actions.push(PickerAction::SetMenuretval(RETURN_UPDATE));
    }
    actions
}

pub fn colorpicker_rgba_update_cb(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    rgba: [f32; 4],
    buttons: &[PickerButton],
    has_popup: bool,
) -> Vec<PickerAction> {
    finish_update(
        update_color_picker_buts_rgba(cp, prefs, is_gamma, false, rgba, buttons),
        has_popup,
    )
}

pub fn colorpicker_hsv_perceptual_slider_update_cb(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    current_rgba: [f32; 4],
    buttons: &[PickerButton],
    has_popup: bool,
) -> Vec<PickerAction> {
    cp.rgb_perceptual_slider = color_picker_hsv_to_rgb(cp.shape, cp.hsv_perceptual_slider);
    let mut rgba = current_rgba;
    rgba[..3].copy_from_slice(&cp.rgb_perceptual_slider);
    let mut rgb = [rgba[0], rgba[1], rgba[2]];
    perceptual_to_scene_linear_space(is_gamma, &mut rgb);
    rgba[..3].copy_from_slice(&rgb);
    let mut actions = vec![PickerAction::WriteRnaRgba(rgba)];
    actions.extend(update_color_picker_buts_rgba(cp, prefs, is_gamma, true, rgba, buttons));
    finish_update(actions, has_popup)
}

pub fn colorpicker_hsv_linear_slider_update_cb(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    current_rgba: [f32; 4],
    buttons: &[PickerButton],
    has_popup: bool,
) -> Vec<PickerAction> {
    let mut rgba = current_rgba;
    let rgb = color_picker_hsv_to_rgb(cp.shape, cp.hsv_linear_slider);
    rgba[..3].copy_from_slice(&rgb);
    let mut actions = vec![PickerAction::WriteRnaRgba(rgba)];
    actions.extend(update_color_picker_buts_rgba(cp, prefs, is_gamma, true, rgba, buttons));
    finish_update(actions, has_popup)
}

pub fn colorpicker_rgb_perceptual_slider_update_cb(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    current_rgba: [f32; 4],
    buttons: &[PickerButton],
    has_popup: bool,
) -> Vec<PickerAction> {
    let mut rgba = current_rgba;
    rgba[..3].copy_from_slice(&cp.rgb_perceptual_slider);
    let mut rgb = [rgba[0], rgba[1], rgba[2]];
    perceptual_to_scene_linear_space(is_gamma, &mut rgb);
    rgba[..3].copy_from_slice(&rgb);
    cp.hsv_perceptual_slider = color_picker_rgb_to_hsv(cp.shape, cp.rgb_perceptual_slider);
    let mut actions = vec![PickerAction::WriteRnaRgba(rgba)];
    actions.extend(update_color_picker_buts_rgba(cp, prefs, is_gamma, true, rgba, buttons));
    finish_update(actions, has_popup)
}

pub fn colorpicker_hex_rna_cb(
    cp: &mut ColorPicker,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    hex_text: &str,
    current_rgba: [f32; 4],
    buttons: &[PickerButton],
    has_popup: bool,
) -> Vec<PickerAction> {
    let mut rgba = current_rgba;
    if let Some(parsed) = hex_to_rgba(hex_text, current_rgba) {
        rgba = parsed;
        if !is_gamma {
            let mut rgb = [rgba[0], rgba[1], rgba[2]];
            perceptual_to_scene_linear_space(false, &mut rgb);
            rgba[..3].copy_from_slice(&rgb);
        }
    }
    let mut actions = vec![PickerAction::WriteRnaRgba(rgba)];
    actions.extend(update_color_picker_buts_rgba(cp, prefs, is_gamma, false, rgba, buttons));
    finish_update(actions, has_popup)
}

/// Closing without change cancels (so undo is not pushed).
pub fn popup_close_cb(cp: &ColorPicker) -> i32 {
    debug_assert!(cp.is_init);
    if cp.hsv_perceptual == cp.hsv_perceptual_init {
        RETURN_CANCEL
    } else {
        RETURN_OK
    }
}

/// Effective space: gamma pickers force Linear for RGB, Perceptual for HSV.
pub fn effective_space(prefs: ColorPickerPrefs, is_gamma: bool) -> PickerSpace {
    if is_gamma {
        match prefs.picker_type {
            PickerType::Rgb => PickerSpace::Linear,
            PickerType::Hsv => PickerSpace::Perceptual,
        }
    } else {
        prefs.space
    }
}

/// `colorpicker_hide_reveal`: show exactly one slider set for the current
/// type/space; circle/square and alpha are always shown.
pub fn colorpicker_hide_reveal(
    buttons: &mut [PickerButton],
    prefs: ColorPickerPrefs,
    is_gamma: bool,
) {
    let space = effective_space(prefs, is_gamma);
    for bt in buttons.iter_mut() {
        bt.hidden = match bt.callback {
            // RNA RGB sliders (alpha index 3 always shown).
            "colorpicker_rgba_update_cb" if bt.kind == PickerButtonKind::NumSlider => {
                bt.rna_index != 3
                    && !(prefs.picker_type == PickerType::Rgb && space == PickerSpace::Linear)
            }
            "colorpicker_rgb_perceptual_slider_update_cb" => {
                !(prefs.picker_type == PickerType::Rgb && space == PickerSpace::Perceptual)
            }
            "colorpicker_hsv_linear_slider_update_cb" => {
                !(prefs.picker_type == PickerType::Hsv && space == PickerSpace::Linear)
            }
            "colorpicker_hsv_perceptual_slider_update_cb" => {
                !(prefs.picker_type == PickerType::Hsv && space == PickerSpace::Perceptual)
            }
            _ => false,
        };
    }
}

pub fn colorpicker_update_type_space_cb(
    buttons: &mut [PickerButton],
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    rgba: [f32; 4],
    cp: &mut ColorPicker,
) -> Vec<PickerAction> {
    colorpicker_hide_reveal(buttons, prefs, is_gamma);
    update_color_picker_buts_rgba(cp, prefs, is_gamma, false, rgba, buttons)
}

/// (area tooltip, slider tooltip) per picker shape.
pub fn colorpicker_tooltips(shape: UserPickerShape) -> (&'static str, &'static str) {
    match shape {
        UserPickerShape::CircleHsl => ("Hue / Saturation", "Lightness"),
        UserPickerShape::CircleHsv => ("Hue / Saturation", "Value"),
        UserPickerShape::SquareSv => ("Saturation / Value", "Hue"),
        UserPickerShape::SquareHs => ("Hue / Saturation", "Value"),
        UserPickerShape::SquareHv => ("Hue / Value", "Saturation"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientType {
    Sv,
    Hs,
    Hv,
    VAlt,
    LAlt,
}
pub fn square_gradient(shape: UserPickerShape) -> Option<GradientType> {
    match shape {
        UserPickerShape::SquareSv => Some(GradientType::Sv),
        UserPickerShape::SquareHs => Some(GradientType::Hs),
        UserPickerShape::SquareHv => Some(GradientType::Hv),
        _ => None,
    }
}
pub fn circle_slider_gradient(shape: UserPickerShape) -> GradientType {
    if shape.is_hsl() {
        GradientType::LAlt
    } else {
        GradientType::VAlt
    }
}

/// Layout plan for `block_colorpicker`, top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct PickerLayoutRow {
    pub label: String,
    pub kind: PickerButtonKind,
    pub callback: &'static str,
    pub width: i32,
    pub y: i32,
    pub rna_index: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PickerLayout {
    pub rows: Vec<PickerLayoutRow>,
    pub picker_width: i32,
    pub hex_label_width: i32,
    pub hex_text_width: i32,
    pub hex_max_len: i32,
    pub softmax: f32,
}

/// Build the picker block layout: shape widget, space rows (non-gamma),
/// RGB/HSV rows, three slider sets (hide/reveal picks one), optional
/// alpha, hex field with optional eyedropper offset.
#[allow(clippy::too_many_arguments)]
pub fn block_colorpicker_layout(
    shape: UserPickerShape,
    is_gamma: bool,
    has_alpha: bool,
    show_picker: bool,
    ui_scale: f32,
    softmin: f32,
    softmax_in: f32,
) -> PickerLayout {
    let picker_width = picker_total_w(ui_scale) as i32;
    let softmax = if softmax_in == f32::MAX { 1.0 } else { softmax_in };
    let _ = softmin;
    let mut rows = Vec::new();
    let mut push = |rows: &mut Vec<PickerLayoutRow>, label: &str, kind, callback, width, y, idx| {
        rows.push(PickerLayoutRow {
            label: label.to_string(),
            kind,
            callback,
            width,
            y,
            rna_index: idx,
        });
    };
    if shape.is_square() {
        push(&mut rows, "", PickerButtonKind::HsvCube, "colorpicker_rgba_update_cb", picker_width, 0, -1);
    } else {
        push(&mut rows, "", PickerButtonKind::HsvCircle, "colorpicker_rgba_update_cb", picker_width, 0, -1);
    }
    let mut yco = -UI_UNIT_Y / 2;
    if !is_gamma {
        yco -= UI_UNIT_Y;
        push(&mut rows, "Linear", PickerButtonKind::Row, "colorpicker_update_type_space_cb", picker_width / 2, yco, -1);
        push(&mut rows, "Perceptual", PickerButtonKind::Row, "colorpicker_update_type_space_cb", picker_width / 2, yco, -1);
        yco -= UI_UNIT_X / 2;
    }
    yco -= UI_UNIT_Y;
    push(&mut rows, "RGB", PickerButtonKind::Row, "colorpicker_update_type_space_cb", picker_width / 2, yco, -1);
    push(
        &mut rows,
        if shape.is_hsl() { "HSL" } else { "HSV" },
        PickerButtonKind::Row,
        "colorpicker_update_type_space_cb",
        picker_width / 2,
        yco,
        -1,
    );
    let slider_yco = yco - (1.1 * UI_UNIT_Y as f32) as i32;
    let third = shape.third_channel_name();
    let sets: [(&str, [&str; 3]); 4] = [
        ("colorpicker_rgba_update_cb", ["Red:", "Green:", "Blue:"]),
        (
            "colorpicker_hsv_linear_slider_update_cb",
            ["Hue:", "Saturation:", third],
        ),
        (
            "colorpicker_rgb_perceptual_slider_update_cb",
            ["Red:", "Green:", "Blue:"],
        ),
        (
            "colorpicker_hsv_perceptual_slider_update_cb",
            ["Hue:", "Saturation:", third],
        ),
    ];
    for (set_idx, (callback, labels)) in sets.iter().enumerate() {
        if is_gamma && set_idx >= 2 {
            continue; // perceptual sets only for non-gamma
        }
        let mut y = slider_yco;
        for (i, label) in labels.iter().enumerate() {
            push(&mut rows, label, PickerButtonKind::NumSlider, callback, picker_width, y, i as i32);
            y -= UI_UNIT_Y;
        }
        yco = y + UI_UNIT_Y;
    }
    if has_alpha {
        yco -= UI_UNIT_Y;
        push(&mut rows, "Alpha:", PickerButtonKind::NumSlider, "colorpicker_rgba_update_cb", picker_width, yco, 3);
    }
    let hex_y = yco - (1.5 * UI_UNIT_Y as f32) as i32;
    let label_width = (picker_width as f32 * 0.15) as i32;
    let eyedropper_offset = if show_picker { (UI_UNIT_X as f32 * 1.25) as i32 } else { 0 };
    let text_width = picker_width - label_width - eyedropper_offset;
    push(&mut rows, "Hex", PickerButtonKind::Label, "", label_width, hex_y, -1);
    push(&mut rows, "", PickerButtonKind::Text, "colorpicker_hex_rna_cb", text_width, hex_y, -1);
    PickerLayout {
        rows,
        picker_width,
        hex_label_width: label_width,
        hex_text_width: text_width,
        hex_max_len: if has_alpha { 10 } else { 8 },
        softmax,
    }
}

/// `block_func_COLOR` / create: initialize picker from RGBA, alpha forced
/// to 1 when the property has no alpha channel.
pub fn block_colorpicker_create(
    shape: UserPickerShape,
    prefs: ColorPickerPrefs,
    is_gamma: bool,
    mut rgba: [f32; 4],
    has_alpha: bool,
) -> ColorPicker {
    if !has_alpha {
        rgba[3] = 1.0;
    }
    let mut cp = ColorPicker {
        shape,
        has_alpha,
        ..Default::default()
    };
    color_picker_update_from_rgb_linear(
        &mut cp,
        prefs,
        is_gamma,
        false,
        [rgba[0], rgba[1], rgba[2]],
    );
    cp.hexcol = format_hex(rgba, is_gamma, has_alpha);
    cp
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-4)
    }
    #[test]
    fn hsv_hsl_round_trip() {
        for rgb in [[1.0, 0.0, 0.0], [0.2, 0.5, 0.9], [0.5, 0.5, 0.5], [0.0, 0.0, 0.0]] {
            assert!(close(hsv_to_rgb(rgb_to_hsv(rgb)), rgb), "{rgb:?}");
            assert!(close(hsl_to_rgb(rgb_to_hsl(rgb)), rgb), "{rgb:?}");
        }
    }
    #[test]
    fn compat_preserves_hue() {
        let prev = [0.33, 0.8, 0.5];
        let out = color_picker_rgb_to_hsv_compat(
            UserPickerShape::CircleHsv,
            [0.0, 0.0, 0.0],
            prev,
        );
        assert_eq!(out[0], 0.33);
        assert_eq!(out[1], 0.8);
    }
    #[test]
    fn hex_round_trip_and_alpha_preserve() {
        let s = format_hex([1.0, 0.0, 0.0, 1.0], true, false);
        assert_eq!(s, "#FF0000");
        assert_eq!(hex_to_rgba("#FF0000", [0.0, 0.0, 0.0, 0.25]).unwrap()[3], 0.25);
        assert_eq!(hex_to_rgba("#F00", [0.0; 4]).unwrap()[0], 1.0);
        assert!(hex_to_rgba("#GGGGGG", [0.0; 4]).is_none());
    }
    #[test]
    fn editing_sliders_no_drift() {
        let prefs = ColorPickerPrefs { picker_type: PickerType::Hsv, space: PickerSpace::Perceptual };
        let mut cp = block_colorpicker_create(
            UserPickerShape::CircleHsv,
            prefs,
            false,
            [0.5, 0.2, 0.1, 1.0],
            false,
        );
        cp.hsv_perceptual_slider = [0.1, 0.2, 0.3];
        color_picker_update_from_rgb_linear(&mut cp, prefs, false, true, [0.5, 0.2, 0.1]);
        assert_eq!(cp.hsv_perceptual_slider, [0.1, 0.2, 0.3]);
    }
    #[test]
    fn hide_reveal_one_set() {
        let mut buttons = vec![
            PickerButton { id: 1, kind: PickerButtonKind::NumSlider, callback: "colorpicker_rgba_update_cb", rna_index: 0, has_rna: true, hidden: false, shares_picker: true },
            PickerButton { id: 2, kind: PickerButtonKind::NumSlider, callback: "colorpicker_rgba_update_cb", rna_index: 3, has_rna: true, hidden: false, shares_picker: true },
            PickerButton { id: 3, kind: PickerButtonKind::NumSlider, callback: "colorpicker_hsv_perceptual_slider_update_cb", rna_index: 0, has_rna: false, hidden: false, shares_picker: true },
        ];
        let prefs = ColorPickerPrefs { picker_type: PickerType::Rgb, space: PickerSpace::Linear };
        colorpicker_hide_reveal(&mut buttons, prefs, false);
        assert!(!buttons[0].hidden);
        assert!(!buttons[1].hidden); // alpha always
        assert!(buttons[2].hidden);
    }
    #[test]
    fn layout_and_close_cancel() {
        let layout = block_colorpicker_layout(
            UserPickerShape::CircleHsl,
            false,
            true,
            true,
            1.0,
            0.0,
            f32::MAX,
        );
        assert_eq!(layout.softmax, 1.0);
        assert_eq!(layout.hex_max_len, 10);
        assert!(layout.rows.iter().any(|r| r.label == "Lightness:"));
        let cp = block_colorpicker_create(
            UserPickerShape::CircleHsv,
            ColorPickerPrefs::default(),
            false,
            [1.0, 0.0, 0.0, 1.0],
            false,
        );
        assert_eq!(popup_close_cb(&cp), RETURN_CANCEL);
    }
}
