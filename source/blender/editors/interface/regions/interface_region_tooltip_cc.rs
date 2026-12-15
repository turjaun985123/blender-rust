// Tooltip region: field model, text/color/python field builders,
// sizing/wrapping geometry and placement over stand-in types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_tooltip.cc";
pub const ORIGINAL_LINES: u32 = 2075;
pub const STATUS: &str = "written-partial: GPU/text drawing, Python tool lookup, RNA/keymap introspection, image/clip/font preview decoding";

pub const TIP_SPACER: f32 = 0.3;
pub const TIP_PADDING_X: f32 = 1.95;
pub const TIP_PADDING_Y: f32 = 1.28;
pub const TIP_MAXWIDTH: i32 = 600;
pub const UI_POPUP_MARGIN: i32 = 10;
pub const UI_UNIT_Y: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipStyle {
    Normal,
    Header,
    Mono,
    Spacer,
    Image,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipColorId {
    Main,
    Value,
    Active,
    Normal,
    Dimmed,
    Alert,
}
pub const TIP_LC_MAX: usize = 6; // == Alert + 1, as statically asserted upstream

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipImageBackground {
    None,
    CheckerboardThemed,
    CheckerboardFixed,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipImage {
    pub width: i32,
    pub height: i32,
    pub background: TooltipImageBackground,
    pub border: bool,
    pub premultiplied: bool,
    pub text_color: bool,
    /// Stand-in pixel buffer (RGBA bytes), owned by the field.
    pub pixels: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TooltipField {
    pub text: String,
    pub text_suffix: String,
    pub x_pos: u32,
    pub lines: u32,
    pub style: TooltipStyle,
    pub color_id: TooltipColorId,
    pub image: Option<TooltipImage>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn contains_pt(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x < self.xmax && y >= self.ymin && y < self.ymax
    }
    pub fn inside(&self, outer: &RectI) -> bool {
        self.xmin >= outer.xmin
            && self.xmax <= outer.xmax
            && self.ymin >= outer.ymin
            && self.ymax <= outer.ymax
    }
    pub fn clamp_into(&mut self, outer: &RectI) {
        if self.xmin < outer.xmin {
            let d = outer.xmin - self.xmin;
            self.xmin += d;
            self.xmax += d;
        }
        if self.xmax > outer.xmax {
            let d = self.xmax - outer.xmax;
            self.xmin -= d;
            self.xmax -= d;
        }
        if self.ymin < outer.ymin {
            let d = outer.ymin - self.ymin;
            self.ymin += d;
            self.ymax += d;
        }
        if self.ymax > outer.ymax {
            let d = self.ymax - outer.ymax;
            self.ymin -= d;
            self.ymax -= d;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TooltipData {
    pub bbox: RectI,
    pub fields: Vec<TooltipField>,
    pub wrap_width: i32,
    pub toth: i32,
    pub lineh: i32,
}

pub fn tooltip_text_field_add(
    data: &mut TooltipData,
    text: impl Into<String>,
    suffix: impl Into<String>,
    style: TooltipStyle,
    color_id: TooltipColorId,
    is_pad: bool,
) {
    if is_pad {
        tooltip_text_field_add(
            data,
            "",
            "",
            TooltipStyle::Spacer,
            TooltipColorId::Normal,
            false,
        );
    }
    data.fields.push(TooltipField {
        text: text.into(),
        text_suffix: suffix.into(),
        x_pos: 0,
        lines: 1,
        style,
        color_id,
        image: None,
    });
}

pub fn tooltip_image_field_add(data: &mut TooltipData, image: TooltipImage) {
    data.fields.push(TooltipField {
        text: String::new(),
        text_suffix: String::new(),
        x_pos: 0,
        lines: 1,
        style: TooltipStyle::Image,
        color_id: TooltipColorId::Normal,
        image: Some(image),
    });
}

pub fn color_blend_f3_f3(dest: &mut [f32; 3], source: [f32; 3], fac: f32) {
    if fac != 0.0 {
        for i in 0..3 {
            dest[i] = (1.0 - fac) * dest[i] + fac * source[i];
        }
    }
}

/// The six line colors derived in the draw callback from theme colors.
pub fn tooltip_line_colors(
    text: [f32; 3],
    background: [f32; 3],
    info: [f32; 4],
    redalert: [f32; 4],
) -> [[f32; 3]; TIP_LC_MAX] {
    let main = text;
    let mut value = main;
    color_blend_f3_f3(&mut value, background, 0.2);
    let mut dimmed = main;
    color_blend_f3_f3(&mut dimmed, background, 0.5);
    let mut active = [info[0], info[1], info[2]];
    color_blend_f3_f3(&mut active, main, 1.0 - info[3]);
    let mut alert = [redalert[0], redalert[1], redalert[2]];
    color_blend_f3_f3(&mut alert, main, 1.0 - redalert[3]);
    // Order: Main, Value, Active, Normal, Dimmed, Alert.
    [main, value, active, main, dimmed, alert]
}

/// Abbreviate an operator python string: arrays longer than `limit`
/// elements collapse (stand-in for WM_operator_pystring_abbreviate).
pub fn tooltip_text_python_from_op(pystring: &str, limit: usize) -> String {
    // Find a bracketed list and truncate its element count.
    if let (Some(open), Some(close)) = (pystring.find('['), pystring.rfind(']')) {
        if close > open {
            let inner = &pystring[open + 1..close];
            let parts: Vec<&str> = inner.split(',').collect();
            if parts.len() > limit {
                return format!(
                    "{}[{}, ...]{}",
                    &pystring[..open],
                    parts[..limit].join(","),
                    &pystring[close + 1..]
                );
            }
        }
    }
    pystring.to_string()
}

#[derive(Clone, Debug)]
pub struct KeymapItemTip {
    pub description: Option<String>,
    pub name: String,
    pub shortcut: Option<String>,
    pub python: Option<String>,
}

/// `tooltip_data_append_from_keymap` over resolved stand-in items.
pub fn tooltip_data_append_from_keymap(
    data: &mut TooltipData,
    items: &[KeymapItemTip],
    show_python: bool,
) -> bool {
    let init_len = data.fields.len();
    for item in items {
        tooltip_text_field_add(
            data,
            item.description.clone().unwrap_or_else(|| item.name.clone()),
            "",
            TooltipStyle::Normal,
            TooltipColorId::Main,
            true,
        );
        tooltip_text_field_add(
            data,
            format!(
                "Shortcut: {}",
                item.shortcut.as_deref().unwrap_or("None")
            ),
            "",
            TooltipStyle::Normal,
            TooltipColorId::Value,
            false,
        );
        if show_python {
            if let Some(py) = &item.python {
                tooltip_text_field_add(
                    data,
                    format!("Python: {}", tooltip_text_python_from_op(py, 32)),
                    "",
                    TooltipStyle::Mono,
                    TooltipColorId::Dimmed,
                    false,
                );
            }
        }
    }
    data.fields.len() != init_len
}

/// `tooltip_with_period`: append '.' unless empty, already terminally
/// punctuated, or containing a bullet.
pub fn tooltip_with_period(tip: &str) -> String {
    if tip.is_empty() || tip.contains('\u{2022}') {
        return tip.to_string();
    }
    let last = tip.chars().last().unwrap();
    if matches!(last, '.' | '!' | '?' | ':' | ';' | ')' | ']' | '"' | '\'') {
        return tip.to_string();
    }
    format!("{tip}.")
}

#[derive(Clone, Debug, Default)]
pub struct ToolTipInput {
    pub optype_idname: Option<String>,
    pub has_opptr: bool,
    pub has_space_data: bool,
    pub tool_id: String,
    pub button_label_empty: bool,
    pub has_valid_context: bool,
    pub resolved_label: Option<String>,
    pub description: Option<String>,
    pub shortcut: Option<String>,
    pub python: Option<String>,
    pub show_python: bool,
    pub is_quick_tip: bool,
}

/// `tooltip_data_from_tool` decision logic (Python label resolution is
/// supplied as `resolved_label`).
pub fn tooltip_data_from_tool(input: &ToolTipInput) -> Option<TooltipData> {
    if input.optype_idname.as_deref() != Some("WM_OT_tool_set_by_id") {
        return None;
    }
    if !input.has_opptr || !input.has_space_data {
        return None;
    }
    let mut data = TooltipData::default();
    if input.button_label_empty {
        let (label, is_error) = if !input.has_valid_context {
            ("Unsupported context".to_string(), false)
        } else {
            match &input.resolved_label {
                Some(l) if !l.is_empty() => (l.clone(), false),
                Some(_) => (String::new(), false),
                None => ("Internal error!".to_string(), true),
            }
        };
        if !label.is_empty() {
            tooltip_text_field_add(
                &mut data,
                label,
                "",
                TooltipStyle::Normal,
                if is_error {
                    TooltipColorId::Alert
                } else {
                    TooltipColorId::Main
                },
                false,
            );
        }
    }
    if !input.is_quick_tip {
        if let Some(desc) = &input.description {
            let pad = !data.fields.is_empty();
            tooltip_text_field_add(
                &mut data,
                tooltip_with_period(desc),
                "",
                TooltipStyle::Normal,
                TooltipColorId::Main,
                pad,
            );
        }
        if let Some(shortcut) = &input.shortcut {
            tooltip_text_field_add(
                &mut data,
                format!("Shortcut: {shortcut}"),
                "",
                TooltipStyle::Normal,
                TooltipColorId::Value,
                false,
            );
        }
        if input.show_python {
            if let Some(py) = &input.python {
                tooltip_text_field_add(
                    &mut data,
                    format!("Python: {}", tooltip_text_python_from_op(py, 32)),
                    "",
                    TooltipStyle::Mono,
                    TooltipColorId::Dimmed,
                    false,
                );
            }
        }
    }
    if data.fields.is_empty() {
        None
    } else {
        Some(data)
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

fn float_to_uchar(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// `tooltip_color_string`.
pub fn tooltip_color_string(
    color: [f32; 4],
    title: &str,
    max_title_len: usize,
    show_alpha: bool,
    show_hex: bool,
) -> String {
    let align = max_title_len.saturating_sub(title.len());
    let pad = " ".repeat(align);
    if show_hex {
        let h: Vec<u8> = color.iter().map(|v| float_to_uchar(*v)).collect();
        if show_alpha {
            format!(
                "{title}:{pad} #{:02X}{:02X}{:02X}{:02X}",
                h[0], h[1], h[2], h[3]
            )
        } else {
            format!("{title}:{pad} #{:02X}{:02X}{:02X}", h[0], h[1], h[2])
        }
    } else if show_alpha {
        format!("{title}:{pad} {:.3}", color[3])
    } else {
        format!(
            "{title}:{pad} {:.3}  {:.3}  {:.3}",
            color[0], color[1], color[2]
        )
    }
}

/// `tooltip_color_field_add`: swatch image field plus mono rows.
/// Color-management conversions are supplied by the caller as the
/// already-converted scene-linear / display / sRGB triples.
pub fn tooltip_color_field_add(
    data: &mut TooltipData,
    scene_linear: [f32; 4],
    display: [f32; 4],
    srgb: [f32; 4],
    has_alpha: bool,
    is_gamma: bool,
    color_id: TooltipColorId,
    mono_text_width: impl Fn(&str) -> f32,
) {
    let hsv3 = rgb_to_hsv([srgb[0], srgb[1], srgb[2]]);
    let hsv = [hsv3[0], hsv3[1], hsv3[2], srgb[3]];
    let hex_title = "Hex";
    let rgb_title = if is_gamma { "sRGB" } else { "Display RGB" };
    let hsv_title = "HSV";
    let alpha_title = "Alpha";
    let max_title_len = [hex_title, rgb_title, hsv_title, alpha_title]
        .iter()
        .map(|t| t.len())
        .max()
        .unwrap_or(0);
    let hex_st = tooltip_color_string(srgb, hex_title, max_title_len, has_alpha, true);
    let rgba_st = tooltip_color_string(display, rgb_title, max_title_len, false, false);
    let hsv_st = tooltip_color_string(hsv, hsv_title, max_title_len, false, false);
    let alpha_st = tooltip_color_string(scene_linear, alpha_title, max_title_len, true, false);

    let w = mono_text_width(&hsv_st).max(1.0) as i32;
    let h = ((w as f32) / if has_alpha { 4.0 } else { 3.0 }).max(1.0) as i32;
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let fill = |pixels: &mut Vec<u8>, x0: i32, x1: i32, col: [f32; 4]| {
        for y in 0..h {
            for x in x0..x1.min(w) {
                let i = ((y * w + x) * 4) as usize;
                for c in 0..4 {
                    pixels[i + c] = float_to_uchar(col[c]);
                }
            }
        }
    };
    let background = if scene_linear[3] == 1.0 {
        fill(&mut pixels, 0, w, scene_linear);
        TooltipImageBackground::None
    } else {
        // Right half transparent color, left half solid.
        fill(&mut pixels, w / 2, w, scene_linear);
        let mut solid = scene_linear;
        solid[3] = 1.0;
        fill(&mut pixels, 0, w / 2, solid);
        TooltipImageBackground::CheckerboardFixed
    };
    tooltip_text_field_add(data, "", "", TooltipStyle::Spacer, color_id, false);
    tooltip_text_field_add(data, "", "", TooltipStyle::Spacer, color_id, false);
    tooltip_image_field_add(
        data,
        TooltipImage {
            width: w,
            height: h,
            background,
            border: true,
            premultiplied: false,
            text_color: false,
            pixels,
        },
    );
    tooltip_text_field_add(data, "", "", TooltipStyle::Spacer, color_id, false);
    for row in [rgba_st, hsv_st] {
        tooltip_text_field_add(data, row, "", TooltipStyle::Mono, color_id, false);
    }
    if has_alpha {
        tooltip_text_field_add(data, alpha_st, "", TooltipStyle::Mono, color_id, false);
    }
    tooltip_text_field_add(data, hex_st, "", TooltipStyle::Mono, color_id, false);
}

#[derive(Clone, Debug, Default)]
pub struct ButtonPythonInput {
    pub optype_python: Option<String>,
    pub rna_struct: String,
    pub rna_prop: String,
    pub rna_full_path: Option<String>,
    pub has_owner_id: bool,
}

/// `tooltip_uibut_python_add`.
pub fn tooltip_uibut_python_add(data: &mut TooltipData, input: &ButtonPythonInput) {
    if let Some(py) = &input.optype_python {
        tooltip_text_field_add(
            data,
            format!("Python: {}", tooltip_text_python_from_op(py, 32)),
            "",
            TooltipStyle::Mono,
            TooltipColorId::Dimmed,
            true,
        );
        return;
    }
    if !input.rna_struct.is_empty() {
        let text = if input.rna_prop.is_empty() {
            format!("Python: {}", input.rna_struct)
        } else {
            format!("Python: {}.{}", input.rna_struct, input.rna_prop)
        };
        let pad = !data.fields.is_empty();
        tooltip_text_field_add(
            data,
            text,
            "",
            TooltipStyle::Mono,
            TooltipColorId::Dimmed,
            pad,
        );
        if input.has_owner_id {
            tooltip_text_field_add(
                data,
                input.rna_full_path.clone().unwrap_or_default(),
                "",
                TooltipStyle::Mono,
                TooltipColorId::Dimmed,
                false,
            );
        }
    }
}

/// `tooltip_uibut_icon_add` (icon 0 = none, 1 = blank stand-ins).
pub fn tooltip_uibut_icon_add(
    data: &mut TooltipData,
    icon: i32,
    icon_preview: bool,
    icon_name: Option<&str>,
) {
    if icon == 0 || icon == 1 || icon_preview {
        return;
    }
    if let Some(name) = icon_name {
        let pad = !data.fields.is_empty();
        tooltip_text_field_add(
            data,
            format!("Icon: {name}"),
            "",
            TooltipStyle::Mono,
            TooltipColorId::Dimmed,
            pad,
        );
    }
}

#[derive(Clone, Debug, Default)]
pub struct ButtonTipInput {
    pub no_tooltip: bool,
    pub has_custom_func: bool,
    pub is_quick_tip: bool,
    pub header: Option<String>,
    pub header_suffix: Option<String>,
    pub description: Option<String>,
    pub disabled_hint: Option<String>,
    pub shortcut: Option<String>,
    pub python: Option<ButtonPythonInput>,
    pub icon: i32,
    pub icon_preview: bool,
    pub icon_name: Option<String>,
    pub show_python: bool,
    pub show_icon: bool,
}

/// Core of `tooltip_data_from_button_or_extra_icon`: header, body,
/// disabled hint, shortcut, python, icon fields in upstream order.
pub fn tooltip_data_from_button(input: &ButtonTipInput) -> Option<TooltipData> {
    if input.no_tooltip {
        return None;
    }
    let mut data = TooltipData::default();
    if let Some(header) = &input.header {
        tooltip_text_field_add(
            &mut data,
            header.clone(),
            input.header_suffix.clone().unwrap_or_default(),
            TooltipStyle::Header,
            TooltipColorId::Main,
            false,
        );
    }
    if !input.is_quick_tip {
        if let Some(desc) = &input.description {
            if !desc.is_empty() {
                let pad = !data.fields.is_empty();
                tooltip_text_field_add(
                    &mut data,
                    tooltip_with_period(desc),
                    "",
                    TooltipStyle::Normal,
                    TooltipColorId::Main,
                    pad,
                );
            }
        }
        if let Some(hint) = &input.disabled_hint {
            let pad = !data.fields.is_empty();
            tooltip_text_field_add(
                &mut data,
                hint.clone(),
                "",
                TooltipStyle::Normal,
                TooltipColorId::Alert,
                pad,
            );
        }
        if let Some(shortcut) = &input.shortcut {
            let pad = !data.fields.is_empty();
            tooltip_text_field_add(
                &mut data,
                format!("Shortcut: {shortcut}"),
                "",
                TooltipStyle::Normal,
                TooltipColorId::Value,
                pad,
            );
        }
        if input.show_python {
            if let Some(py) = &input.python {
                tooltip_uibut_python_add(&mut data, py);
            }
        }
        if input.show_icon {
            tooltip_uibut_icon_add(
                &mut data,
                input.icon,
                input.icon_preview,
                input.icon_name.as_deref(),
            );
        }
    }
    if data.fields.is_empty() {
        None
    } else {
        Some(data)
    }
}

#[derive(Clone, Debug, Default)]
pub struct GizmoTipInput {
    pub name: String,
    pub description: Option<String>,
    pub actions: Vec<KeymapItemTip>,
    pub show_python: bool,
}

/// `tooltip_data_from_gizmo`: name header + description + keymap actions.
pub fn tooltip_data_from_gizmo(input: &GizmoTipInput) -> Option<TooltipData> {
    let mut data = TooltipData::default();
    if !input.name.is_empty() {
        tooltip_text_field_add(
            &mut data,
            input.name.clone(),
            "",
            TooltipStyle::Header,
            TooltipColorId::Main,
            false,
        );
    }
    if let Some(desc) = &input.description {
        let pad = !data.fields.is_empty();
        tooltip_text_field_add(
            &mut data,
            tooltip_with_period(desc),
            "",
            TooltipStyle::Normal,
            TooltipColorId::Main,
            pad,
        );
    }
    tooltip_data_append_from_keymap(&mut data, &input.actions, input.show_python);
    if data.fields.is_empty() {
        None
    } else {
        Some(data)
    }
}

/// Word-wrap line count + widest line, typographical style stand-in.
/// `char_width` measures a string; long words hard-break at wrap width.
pub fn wrap_measure(text: &str, wrap_width: i32, char_width: impl Fn(&str) -> f32) -> (u32, i32) {
    if text.is_empty() {
        return (1, 0);
    }
    let mut lines = 1u32;
    let mut widest = 0i32;
    let mut cur = String::new();
    for word in text.split(' ') {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if char_width(&candidate) <= wrap_width as f32 || cur.is_empty() {
            cur = candidate;
        } else {
            widest = widest.max(char_width(&cur) as i32);
            lines += 1;
            cur = word.to_string();
        }
        // Hard limit: break over-long current line.
        while char_width(&cur) > wrap_width as f32 && cur.chars().count() > 1 {
            let mut cut = cur.len();
            while cut > 1 && char_width(&cur[..cut]) > wrap_width as f32 {
                cut -= cur[..cut].chars().last().map(|c| c.len_utf8()).unwrap_or(1);
            }
            widest = widest.max(char_width(&cur[..cut]) as i32);
            lines += 1;
            cur = cur[cut..].to_string();
        }
    }
    widest = widest.max(char_width(&cur) as i32);
    (lines, widest)
}

/// `tooltip_create_with_data` sizing: measure fields, set wrap/toth/
/// lineh, return content size (fontw, fonth).
pub fn tooltip_measure(
    data: &mut TooltipData,
    win_width: i32,
    line_height: i32,
    scale: f32,
    text_width: impl Fn(&str, bool) -> f32,
) -> (i32, i32) {
    let h = line_height;
    let pad_x = h as f32 * TIP_PADDING_X;
    data.wrap_width = ((TIP_MAXWIDTH as f32 * scale) as i32).min(win_width - pad_x as i32);
    let mut fontw = 0i32;
    let mut fonth = 0i32;
    for field in data.fields.iter_mut() {
        let mono = field.style == TooltipStyle::Mono;
        let mut w = 0i32;
        if !field.text.is_empty() {
            let (lines, widest) =
                wrap_measure(&field.text, data.wrap_width, |s| text_width(s, mono));
            field.lines = lines;
            field.x_pos = widest as u32;
            w = widest;
        } else {
            field.lines = 1;
        }
        if !field.text_suffix.is_empty() {
            let suffix_w =
                field.x_pos as i32 + text_width(": ", mono) as i32 + text_width(&field.text_suffix, mono) as i32;
            w = w.max(suffix_w);
        }
        fonth += h * field.lines as i32;
        if field.style == TooltipStyle::Spacer {
            fonth += (h as f32 * TIP_SPACER) as i32;
        }
        if field.style == TooltipStyle::Image {
            if let Some(img) = &field.image {
                fonth += img.height;
                w = w.max(img.width);
            }
        }
        fontw = fontw.max(w);
    }
    data.toth = fonth;
    data.lineh = h;
    (fontw, fonth)
}

/// `tooltip_create_with_data` placement: candidate rects around the
/// overlap rect (right, left, above, below), first fully inside the
/// clamp rect wins; otherwise clamp the right candidate. Without an
/// overlap rect, place at the cursor and clamp to the window.
pub fn tooltip_place(
    content: (i32, i32),
    line_height: i32,
    init_position: (i32, i32),
    overlap: Option<RectI>,
    win_size: (i32, i32),
    scale: f32,
) -> RectI {
    let h = line_height;
    let pad_x = h as f32 * TIP_PADDING_X;
    let pad_y = h as f32 * TIP_PADDING_Y;
    let (fontw, fonth) = content;
    let mut rect = RectI {
        xmin: (init_position.0 as f32 - h as f32 * 0.2 - pad_x * 0.5) as i32,
        ymin: 0,
        xmax: 0,
        ymax: (init_position.1 as f32 - h as f32 * 0.2 - pad_y * 0.5) as i32,
    };
    rect.xmax = rect.xmin + fontw;
    rect.ymin = rect.ymax - fonth;
    if let Some(ov) = overlap {
        let pad = (5.0 * scale).max(5.0) as i32;
        let init_rect = RectI {
            xmin: ov.xmin - pad,
            xmax: ov.xmax + pad,
            ymin: ov.ymin - pad,
            ymax: ov.ymax + pad,
        };
        let clamp = RectI {
            xmin: pad_x as i32 + pad,
            xmax: win_size.0 - pad_x as i32 - pad,
            ymin: pad_y as i32 + pad,
            ymax: win_size.1 - pad_y as i32 - pad,
        };
        let (sx, sy) = (rect.size_x(), rect.size_y());
        let cent_x = (init_rect.xmin + init_rect.xmax) / 2;
        let cent_y = (init_rect.ymin + init_rect.ymax) / 2;
        let side = |xmin: i32| RectI {
            xmin,
            xmax: xmin + sx,
            ymin: cent_y - sy / 2,
            ymax: cent_y - sy / 2 + sy,
        };
        let mut xpos = side(init_rect.xmax);
        xpos.ymin = init_rect.ymax - sy - UI_POPUP_MARGIN;
        xpos.ymax = init_rect.ymax - UI_POPUP_MARGIN;
        let mut xneg = side(init_rect.xmin - sx);
        xneg.ymin = xpos.ymin;
        xneg.ymax = xpos.ymax;
        let ypos = RectI {
            xmin: cent_x - sx / 2,
            xmax: cent_x - sx / 2 + sx,
            ymin: init_rect.ymax,
            ymax: init_rect.ymax + sy,
        };
        let yneg = RectI {
            xmin: cent_x - sx / 2,
            xmax: cent_x - sx / 2 + sx,
            ymin: init_rect.ymin - sy,
            ymax: init_rect.ymin,
        };
        let mut found = false;
        for cand in [xpos, xneg, ypos, yneg] {
            if cand.inside(&clamp) {
                rect = cand;
                found = true;
                break;
            }
        }
        if !found {
            rect = xpos;
            rect.clamp_into(&clamp);
        }
        rect.xmin += UI_POPUP_MARGIN;
        rect.xmax += UI_POPUP_MARGIN;
        rect.ymin += UI_POPUP_MARGIN / 2;
        rect.ymax += UI_POPUP_MARGIN / 2;
    } else {
        let clamp_pad_x = (5.0 * scale + pad_x * 0.5) as i32;
        let clamp_pad_y = (7.0 * scale + pad_y * 0.5) as i32;
        let clamp = RectI {
            xmin: clamp_pad_x,
            xmax: win_size.0 - clamp_pad_x,
            ymin: clamp_pad_y,
            ymax: win_size.1 - clamp_pad_y,
        };
        rect.clamp_into(&clamp);
    }
    if rect.contains_pt(init_position.0, init_position.1) && rect.ymin < win_size.1 / 4 {
        rect.ymin += h * 3;
        rect.ymax += h * 3;
    } else if init_position.1 < UI_UNIT_Y {
        let d = UI_UNIT_Y - init_position.1;
        rect.ymin += d;
        rect.ymax += d;
    }
    // Pad by half padding, as upstream.
    let px = (pad_x * 0.5).round() as i32;
    let py = (pad_y * 0.5).round() as i32;
    rect.xmin -= px;
    rect.xmax += px;
    rect.ymin -= py;
    rect.ymax += py;
    rect
}

/// Region bbox/winrct derived from the placed rect.
pub fn tooltip_region_rects(rect: RectI) -> (RectI, RectI) {
    let margin = UI_POPUP_MARGIN;
    let bbox = RectI {
        xmin: margin,
        xmax: rect.size_x() + margin,
        ymin: margin,
        ymax: rect.size_y() + margin,
    };
    let winrct = RectI {
        xmin: rect.xmin - margin,
        xmax: rect.xmax + margin,
        ymin: rect.ymin - margin,
        ymax: rect.ymax + margin,
    };
    (bbox, winrct)
}

/// `tooltip_from_image` / clip / vfont: metadata rows over stand-ins.
pub fn tooltip_from_image(
    data: &mut TooltipData,
    name: &str,
    size: (i32, i32),
    filepath: Option<&str>,
    has_alpha: bool,
) {
    tooltip_text_field_add(data, name, "", TooltipStyle::Header, TooltipColorId::Main, false);
    tooltip_text_field_add(
        data,
        format!("{} x {}{}", size.0, size.1, if has_alpha { ", Alpha" } else { "" }),
        "",
        TooltipStyle::Normal,
        TooltipColorId::Value,
        false,
    );
    if let Some(path) = filepath {
        if !path.is_empty() {
            tooltip_text_field_add(
                data,
                path,
                "",
                TooltipStyle::Mono,
                TooltipColorId::Dimmed,
                true,
            );
        }
    }
}
pub fn tooltip_from_clip(
    data: &mut TooltipData,
    name: &str,
    size: (i32, i32),
    frames: i32,
    filepath: Option<&str>,
) {
    tooltip_from_image(data, name, size, filepath, false);
    tooltip_text_field_add(
        data,
        format!("{frames} frames"),
        "",
        TooltipStyle::Normal,
        TooltipColorId::Value,
        false,
    );
}
pub fn tooltip_from_vfont(data: &mut TooltipData, name: &str, filepath: Option<&str>) {
    tooltip_text_field_add(data, name, "", TooltipStyle::Header, TooltipColorId::Main, false);
    if let Some(path) = filepath {
        if !path.is_empty() {
            tooltip_text_field_add(
                data,
                path,
                "",
                TooltipStyle::Mono,
                TooltipColorId::Dimmed,
                true,
            );
        }
    }
}

/// Search-item tooltip data from an ID stand-in (name + library path).
pub fn tooltip_data_from_search_item(
    name: &str,
    library_filepath: Option<&str>,
) -> Option<TooltipData> {
    if name.is_empty() {
        return None;
    }
    let mut data = TooltipData::default();
    tooltip_text_field_add(&mut data, name, "", TooltipStyle::Header, TooltipColorId::Main, false);
    if let Some(path) = library_filepath {
        tooltip_text_field_add(
            &mut data,
            format!("Library: {path}"),
            "",
            TooltipStyle::Mono,
            TooltipColorId::Dimmed,
            true,
        );
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn period_rules() {
        assert_eq!(tooltip_with_period(""), "");
        assert_eq!(tooltip_with_period("Done"), "Done.");
        assert_eq!(tooltip_with_period("Done."), "Done.");
        assert_eq!(tooltip_with_period("a \u{2022} b"), "a \u{2022} b");
    }
    #[test]
    fn pad_inserts_spacer() {
        let mut d = TooltipData::default();
        tooltip_text_field_add(&mut d, "x", "", TooltipStyle::Normal, TooltipColorId::Main, true);
        assert_eq!(d.fields.len(), 2);
        assert_eq!(d.fields[0].style, TooltipStyle::Spacer);
    }
    #[test]
    fn color_string_formats() {
        assert_eq!(
            tooltip_color_string([1.0, 0.0, 0.5, 1.0], "Hex", 3, false, true),
            "Hex: #FF0080"
        );
        assert_eq!(
            tooltip_color_string([0.1, 0.2, 0.3, 0.5], "HSV", 11, false, false),
            "HSV:         0.100  0.200  0.300"
        );
    }
    #[test]
    fn hsv_primary() {
        assert_eq!(rgb_to_hsv([1.0, 0.0, 0.0]), [0.0, 1.0, 1.0]);
        assert_eq!(rgb_to_hsv([0.5, 0.5, 0.5]), [0.0, 0.0, 0.5]);
    }
    #[test]
    fn wrap_counts_lines() {
        let (lines, w) = wrap_measure("aaa bbb ccc", 70, |s| s.len() as f32 * 10.0);
        assert_eq!(lines, 2);
        assert_eq!(w, 70);
    }
    #[test]
    fn measure_and_place_inside_window() {
        let mut d = TooltipData::default();
        tooltip_text_field_add(&mut d, "Hello", "", TooltipStyle::Header, TooltipColorId::Main, false);
        let content = tooltip_measure(&mut d, 800, 20, 1.0, |s, _mono| s.len() as f32 * 8.0);
        assert_eq!(content.0, 40);
        let rect = tooltip_place(content, 20, (100, 300), None, (800, 600), 1.0);
        assert!(rect.xmin >= 0 && rect.xmax <= 800);
    }
    #[test]
    fn tool_gate() {
        let mut input = ToolTipInput {
            optype_idname: Some("WM_OT_tool_set_by_id".into()),
            has_opptr: true,
            has_space_data: true,
            button_label_empty: true,
            has_valid_context: true,
            resolved_label: Some("Select".into()),
            ..Default::default()
        };
        assert!(tooltip_data_from_tool(&input).is_some());
        input.optype_idname = Some("MESH_OT_add".into());
        assert!(tooltip_data_from_tool(&input).is_none());
    }
}
