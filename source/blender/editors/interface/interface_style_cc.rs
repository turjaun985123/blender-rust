//! UI style definitions and font-style text layout
//! (`uiStyle` / `uiFontStyle` handling upstream).
//!
//! A style bundles four font styles (panel title, group label, widget,
//! tooltip) with spacing constants. Drawing text through a font style
//! resolves to BLF parameters: font id/size/weight/flags from the font
//! style, shadow settings from the theme, and a position computed from
//! the target rectangle and alignment. This port implements the style
//! defaults, the DPI-scaled copy, and all of the position/clipping
//! arithmetic over a stand-in text measurer; the actual BLF font
//! loading and glyph drawing are recorded as draw plans/actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_style.cc";
pub const ORIGINAL_LINES: u32 = 530;
pub const STATUS: &str =
    "written-partial: BLF font loading/drawing, theme and userdef globals, text_clip_multiline_middle internals";

/// Default point sizes (`UI_DEFAULT_*_POINTS`).
pub const DEFAULT_TITLE_POINTS: f32 = 11.0;
pub const DEFAULT_TEXT_POINTS: f32 = 11.0;
pub const DEFAULT_TOOLTIP_POINTS: f32 = 11.0;

/// Font ids (`UIFONT_*`): only a single interface font is supported,
/// so the id is mostly informational.
pub const UIFONT_DEFAULT: i16 = 0;
pub const UIFONT_CUSTOM1: i16 = 1;

/// BLF style flags used here.
pub mod blf_flags {
    pub const NONE: u32 = 0;
    pub const BOLD: u32 = 1 << 0;
    pub const ITALIC: u32 = 1 << 1;
    pub const WORD_WRAP: u32 = 1 << 2;
    pub const HINTING_NONE: u32 = 1 << 3;
    pub const HINTING_SLIGHT: u32 = 1 << 4;
    pub const HINTING_FULL: u32 = 1 << 5;
    pub const MONOCHROME: u32 = 1 << 6;
    pub const RENDER_SUBPIXELAA: u32 = 1 << 7;
}

/// Text alignment inside a rectangle (`FontStyleAlign`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyleAlign {
    Left,
    Center,
    Right,
}

/// One font style: which font, at what size/weight, bold/italic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FontStyle {
    pub uifont_id: i16,
    pub points: f32,
    pub character_weight: i32,
    pub bold: bool,
    pub italic: bool,
}

impl FontStyle {
    pub fn new(uifont_id: i16, points: f32) -> Self {
        Self {
            uifont_id,
            points,
            character_weight: 400,
            bold: false,
            italic: false,
        }
    }
}

/// A complete UI style (`uiStyle`): font styles plus spacing.
#[derive(Debug, Clone, PartialEq)]
pub struct UiStyle {
    pub name: String,
    /// Unused upstream, kept at 1.0.
    pub panelzoom: f32,
    pub paneltitle: FontStyle,
    pub grouplabel: FontStyle,
    pub widget: FontStyle,
    pub tooltip: FontStyle,
    pub columnspace: i16,
    pub templatespace: i16,
    pub boxspace: i16,
    pub buttonspacex: i16,
    pub buttonspacey: i16,
    pub panelspace: i16,
    pub panelouter: i16,
}

/// `style_new`: a style with the upstream default fonts and spacing.
pub fn style_new(name: &str, uifont_id: i16) -> UiStyle {
    UiStyle {
        name: name.to_string(),
        panelzoom: 1.0,
        paneltitle: FontStyle::new(uifont_id, DEFAULT_TITLE_POINTS),
        grouplabel: FontStyle::new(uifont_id, DEFAULT_TITLE_POINTS),
        widget: FontStyle::new(uifont_id, DEFAULT_TEXT_POINTS),
        tooltip: FontStyle::new(uifont_id, DEFAULT_TOOLTIP_POINTS),
        columnspace: 8,
        templatespace: 5,
        boxspace: 5,
        buttonspacex: 8,
        buttonspacey: 2,
        panelspace: 8,
        panelouter: 4,
    }
}

/// `style_get`: the first style in the list.
pub fn style_get(styles: &[UiStyle]) -> Option<&UiStyle> {
    styles.first()
}

/// `style_get_dpi`: a copy with every spacing scaled by the DPI
/// factor (truncating to short, as upstream).
pub fn style_get_dpi(style: &UiStyle, scale_fac: f32) -> UiStyle {
    let scaled = |value: i16| (scale_fac * value as f32) as i16;
    let mut copy = style.clone();
    copy.columnspace = scaled(style.columnspace);
    copy.templatespace = scaled(style.templatespace);
    copy.boxspace = scaled(style.boxspace);
    copy.buttonspacex = scaled(style.buttonspacex);
    copy.buttonspacey = scaled(style.buttonspacey);
    copy.panelspace = scaled(style.panelspace);
    copy.panelouter = scaled(style.panelouter);
    copy
}

/// Resolved BLF style (`BLFStyle` stand-in).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlfStyle {
    pub fontid: i32,
    pub size: f32,
    pub weight: i32,
    pub flags: u32,
    pub wrap_width: i32,
    pub wrap_mode: i32,
}

impl Default for BlfStyle {
    fn default() -> Self {
        Self {
            fontid: 0,
            size: 0.0,
            weight: 0,
            flags: blf_flags::NONE,
            wrap_width: 0,
            wrap_mode: 0,
        }
    }
}

/// `fontstyle_blf_ex`: size is points times the DPI factor; bold and
/// italic OR into the default style's flags. The font id comes from
/// the default style (single interface font).
pub fn fontstyle_blf_ex(font_style: &FontStyle, dpi_fac: f32, default_style: &BlfStyle) -> BlfStyle {
    let mut style = BlfStyle {
        fontid: default_style.fontid,
        size: font_style.points * dpi_fac,
        weight: font_style.character_weight,
        flags: default_style.flags,
        wrap_width: 0,
        wrap_mode: 0,
    };
    if font_style.bold {
        style.flags |= blf_flags::BOLD;
    }
    if font_style.italic {
        style.flags |= blf_flags::ITALIC;
    }
    style
}

/// `fontstyle_blf`: with the global UI scale factor.
pub fn fontstyle_blf(font_style: &FontStyle, scale_fac: f32, default_style: &BlfStyle) -> BlfStyle {
    fontstyle_blf_ex(font_style, scale_fac, default_style)
}

/// Text shadow kind (`FontShadowType` / theme `text_shadow_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontShadowType {
    None,
    Outline,
    Offset,
}

/// Theme values the shadow setup reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeTextShadow {
    pub shadow_type: FontShadowType,
    pub shadow_color: [u8; 4],
    pub shadow_offset: [i16; 2],
}

/// Resolved shadow draw parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowParams {
    pub shadow: FontShadowType,
    pub shadow_color: [f32; 4],
    pub shadow_offset: [i32; 2],
}

pub fn rgba_uchar_to_float(color: [u8; 4]) -> [f32; 4] {
    [
        color[0] as f32 / 255.0,
        color[1] as f32 / 255.0,
        color[2] as f32 / 255.0,
        color[3] as f32 / 255.0,
    ]
}

/// `fontstyle_shadow_set`: an outline request always wins (no offset);
/// otherwise the theme type and DPI-scaled offset apply.
pub fn fontstyle_shadow_set(
    theme: &ThemeTextShadow,
    scale_fac: f32,
    use_outline: bool,
) -> ShadowParams {
    let shadow_color = rgba_uchar_to_float(theme.shadow_color);
    if use_outline {
        return ShadowParams {
            shadow: FontShadowType::Outline,
            shadow_color,
            shadow_offset: [0, 0],
        };
    }
    ShadowParams {
        shadow: theme.shadow_type,
        shadow_color,
        shadow_offset: [
            (scale_fac * theme.shadow_offset[0] as f32) as i32,
            (scale_fac * theme.shadow_offset[1] as f32) as i32,
        ],
    }
}

/// Integer rectangle (`rcti` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn new(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Self {
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
}

/// Float rectangle (`rctf` stand-in), for backdrop drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

/// Font metrics stand-in (`BLFMetrics`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontMetrics {
    pub ascender: i32,
    pub descender: i32,
    pub line_height: i32,
}

/// Text measurement backend: everything the layout arithmetic needs
/// from BLF. Widths are in pixels at the given style size.
pub trait TextMeasurer {
    fn width(&self, style: &BlfStyle, text: &str) -> i32;
    fn metrics(&self, style: &BlfStyle) -> FontMetrics;
}

/// Simple proportional measurer for tests and headless use: average
/// glyph advance is half the font size, line height 1.25x size.
#[derive(Debug, Clone, Copy)]
pub struct ApproxMeasurer;

impl TextMeasurer for ApproxMeasurer {
    fn width(&self, style: &BlfStyle, text: &str) -> i32 {
        (text.chars().count() as f32 * style.size * 0.5) as i32
    }
    fn metrics(&self, style: &BlfStyle) -> FontMetrics {
        let size = style.size.max(1.0);
        FontMetrics {
            ascender: (size * 0.8) as i32,
            descender: (size * 0.2) as i32,
            line_height: (size * 1.25) as i32,
        }
    }
}

/// Draw parameters (`FontStyleDrawParams` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStyleDrawParams {
    pub align: FontStyleAlign,
    pub word_wrap: bool,
    pub wrap_width: i32,
    pub wrap_mode: i32,
    pub word_clip: bool,
    pub use_shadow: bool,
    pub use_outline: bool,
    pub use_mono: bool,
}

impl Default for FontStyleDrawParams {
    fn default() -> Self {
        Self {
            align: FontStyleAlign::Left,
            word_wrap: false,
            wrap_width: 0,
            wrap_mode: 0,
            word_clip: false,
            use_shadow: false,
            use_outline: false,
            use_mono: false,
        }
    }
}

/// One resolved text draw: everything `BLF_draw` would be called
/// with, recorded instead of executed.
#[derive(Debug, Clone, PartialEq)]
pub struct TextDrawPlan {
    pub style: BlfStyle,
    pub text: String,
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub clip_rect: Option<RectI>,
    pub shadow: Option<ShadowParams>,
    /// Rotation in radians (rotated draws only).
    pub angle: f32,
    /// Offsets within the target rect, as reported upstream.
    pub xofs: i32,
    pub yofs: i32,
}

/// `fontstyle_draw_ex` layout: vertical placement is from the top when
/// wrapping, otherwise centered on the ascender+descender height;
/// horizontal placement follows alignment. Offsets clamp at zero.
#[allow(clippy::too_many_arguments)]
pub fn fontstyle_draw_plan(
    font_style: &FontStyle,
    rect: &RectI,
    text: &str,
    color: [u8; 4],
    params: &FontStyleDrawParams,
    scale_fac: f32,
    default_style: &BlfStyle,
    mono_fontid: i32,
    theme_shadow: &ThemeTextShadow,
    measurer: &dyn TextMeasurer,
) -> TextDrawPlan {
    let mut style = fontstyle_blf(font_style, scale_fac, default_style);
    if params.use_mono {
        style.fontid = mono_fontid;
        style.weight = 0;
    }
    if params.word_wrap {
        style.flags |= blf_flags::WORD_WRAP;
        style.wrap_width = params.wrap_width;
        style.wrap_mode = params.wrap_mode;
    }

    let metrics = measurer.metrics(&style);
    let yofs = if params.word_wrap {
        rect.size_y() - metrics.line_height
    } else {
        let height = metrics.ascender + metrics.descender;
        (0.5 * (rect.size_y() - height) as f32).ceil() as i32
    };
    let text_width = measurer.width(&style, text);
    let xofs = match params.align {
        FontStyleAlign::Center => (0.5 * (rect.size_x() - text_width) as f32).floor() as i32,
        FontStyleAlign::Right => rect.size_x() - text_width,
        FontStyleAlign::Left => 0,
    };
    let xofs = xofs.max(0);
    let yofs = yofs.max(0);

    TextDrawPlan {
        style,
        text: text.to_string(),
        position: [(rect.xmin + xofs) as f32, (rect.ymin + yofs) as f32, 0.0],
        color: rgba_uchar_to_float(color),
        clip_rect: if params.word_clip { Some(*rect) } else { None },
        shadow: if params.use_shadow {
            Some(fontstyle_shadow_set(theme_shadow, scale_fac, params.use_outline))
        } else {
            None
        },
        angle: 0.0,
        xofs,
        yofs,
    }
}

/// Wrap/clip text to at most `max_lines` lines of `max_width` pixels,
/// shortening the middle with an ellipsis when lines must be dropped
/// (the contract of `text_clip_multiline_middle`).
pub fn text_clip_multiline_middle(
    style: &BlfStyle,
    text: &str,
    max_width: i32,
    max_lines: usize,
    measurer: &dyn TextMeasurer,
) -> Vec<String> {
    if max_lines == 0 {
        return Vec::new();
    }
    // Word-wrap each explicit line.
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if measurer.width(style, &candidate) <= max_width || current.is_empty() {
                current = candidate;
            } else {
                lines.push(std::mem::take(&mut current));
                current = word.to_string();
            }
        }
        lines.push(current);
    }
    if lines.len() <= max_lines {
        return lines;
    }
    if max_lines == 1 {
        return vec![clip_line_middle(style, &lines[0], max_width, measurer)];
    }
    // Keep the first half and last half, eliding the middle.
    let head = max_lines / 2;
    let tail = max_lines - head;
    let mut kept: Vec<String> = lines[..head].to_vec();
    kept.push("...".to_string());
    kept.extend_from_slice(&lines[lines.len() - tail + 1..]);
    kept.truncate(max_lines);
    kept
}

fn clip_line_middle(
    style: &BlfStyle,
    line: &str,
    max_width: i32,
    measurer: &dyn TextMeasurer,
) -> String {
    if measurer.width(style, line) <= max_width {
        return line.to_string();
    }
    let chars: Vec<char> = line.chars().collect();
    let mut keep = chars.len();
    while keep > 0 {
        let head: String = chars[..keep / 2].iter().collect();
        let tail: String = chars[chars.len() - keep / 2..].iter().collect();
        let candidate = format!("{head}...{tail}");
        if measurer.width(style, &candidate) <= max_width {
            return candidate;
        }
        keep -= 1;
    }
    "...".to_string()
}

/// Result info reported by multiline drawing (`ResultBLF` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawResultInfo {
    pub width: i32,
    pub lines: usize,
}

/// `fontstyle_draw_multiline_clipped_ex` layout: lines are clipped to
/// the rect, the block is centered vertically, each line aligned
/// horizontally and drawn top to bottom.
#[allow(clippy::too_many_arguments)]
pub fn fontstyle_draw_multiline_clipped_plan(
    font_style: &FontStyle,
    rect: &RectI,
    text: &str,
    color: [u8; 4],
    align: FontStyleAlign,
    scale_fac: f32,
    default_style: &BlfStyle,
    theme_shadow: &ThemeTextShadow,
    measurer: &dyn TextMeasurer,
) -> (Vec<TextDrawPlan>, DrawResultInfo) {
    let style = fontstyle_blf(font_style, scale_fac, default_style);
    let metrics = measurer.metrics(&style);
    let line_height = metrics.line_height.max(1);
    let max_width = rect.size_x();
    let max_height = rect.size_y();
    let max_line_count = (max_height / line_height).max(0) as usize;
    let lines = text_clip_multiline_middle(&style, text, max_width, max_line_count, measurer);

    let mut yofs = ((max_height + lines.len() as i32 * line_height) as f32 / 2.0
        - metrics.ascender as f32
        - metrics.descender as f32 / 2.0) as i32;
    yofs = yofs.max(0);

    let shadow = fontstyle_shadow_set(theme_shadow, scale_fac, false);
    let mut plans = Vec::new();
    let mut last_xofs = 0;
    let mut last_width = 0;
    for line in &lines {
        let line = line.trim();
        let width = measurer.width(&style, line);
        let xofs = match align {
            FontStyleAlign::Center => (0.5 * (max_width - width) as f32).floor() as i32,
            FontStyleAlign::Right => max_width - width,
            FontStyleAlign::Left => 0,
        }
        .max(0);
        last_xofs = xofs;
        last_width = width;
        plans.push(TextDrawPlan {
            style,
            text: line.to_string(),
            position: [(rect.xmin + xofs) as f32, (rect.ymin + yofs) as f32, 0.0],
            color: rgba_uchar_to_float(color),
            clip_rect: Some(*rect),
            shadow: Some(shadow),
            angle: 0.0,
            xofs,
            yofs,
        });
        yofs -= line_height;
    }
    let info = DrawResultInfo {
        width: rect.xmin + last_xofs + last_width,
        lines: lines.len(),
    };
    (plans, info)
}

/// `fontstyle_draw_rotated` layout: counter-clockwise (90 degrees),
/// aligned to the top of the rect, with a generous clip rect covering
/// both the unrotated and rotated positions.
#[allow(clippy::too_many_arguments)]
pub fn fontstyle_draw_rotated_plan(
    font_style: &FontStyle,
    rect: &RectI,
    text: &str,
    color: [u8; 4],
    scale_fac: f32,
    default_style: &BlfStyle,
    theme_shadow: &ThemeTextShadow,
    measurer: &dyn TextMeasurer,
) -> TextDrawPlan {
    let style = fontstyle_blf(font_style, scale_fac, default_style);
    let metrics = measurer.metrics(&style);
    let height = metrics.ascender + metrics.descender;
    // Becomes the x-offset once rotated.
    let mut xofs = (0.5 * (rect.size_y() - height) as f32).ceil() as i32;
    xofs += height;
    let yofs = measurer.width(&style, text) + 5;

    let txtrect = RectI::new(
        rect.xmin - rect.size_y(),
        rect.xmin,
        rect.ymin - rect.size_x(),
        rect.ymin,
    );
    let clip_rect = RectI::new(
        txtrect.xmin - 1,
        rect.xmax + 1,
        txtrect.ymin - yofs - xofs - 4,
        rect.ymax + 4,
    );
    TextDrawPlan {
        style,
        text: text.to_string(),
        position: [
            (txtrect.xmin + xofs) as f32,
            (txtrect.ymax - yofs) as f32,
            0.0,
        ],
        color: rgba_uchar_to_float(color),
        clip_rect: Some(clip_rect),
        shadow: Some(fontstyle_shadow_set(theme_shadow, scale_fac, false)),
        angle: std::f32::consts::FRAC_PI_2,
        xofs,
        yofs,
    }
}

/// `fontstyle_draw_simple`: draw at an explicit position, no shadow.
pub fn fontstyle_draw_simple_plan(
    font_style: &FontStyle,
    x: f32,
    y: f32,
    text: &str,
    color: [u8; 4],
    scale_fac: f32,
    default_style: &BlfStyle,
) -> TextDrawPlan {
    TextDrawPlan {
        style: fontstyle_blf(font_style, scale_fac, default_style),
        text: text.to_string(),
        position: [x, y, 0.0],
        color: rgba_uchar_to_float(color),
        clip_rect: None,
        shadow: None,
        angle: 0.0,
        xofs: 0,
        yofs: 0,
    }
}

/// `fontstyle_draw_simple_backdrop`: a rounded box behind the text,
/// padded by a quarter of the line height, plus the text plan.
/// Returns `(backdrop_rect, corner_radius, text_plan)`.
#[allow(clippy::too_many_arguments)]
pub fn fontstyle_draw_simple_backdrop_plan(
    font_style: &FontStyle,
    x: f32,
    y: f32,
    text: &str,
    color_fg: [f32; 4],
    scale_fac: f32,
    default_style: &BlfStyle,
    measurer: &dyn TextMeasurer,
) -> (RectF, f32, TextDrawPlan) {
    let style = fontstyle_blf(font_style, scale_fac, default_style);
    let width = measurer.width(&style, text) as f32;
    let metrics = measurer.metrics(&style);
    let height = metrics.line_height as f32;
    let descender = metrics.descender as f32;
    let margin = height / 4.0;
    let backdrop = RectF {
        xmin: x - margin,
        xmax: x + width + margin,
        ymin: (y + descender) - margin,
        ymax: (y + descender) + height + margin,
    };
    let plan = TextDrawPlan {
        style,
        text: text.to_string(),
        position: [x, y, 0.0],
        color: color_fg,
        clip_rect: None,
        shadow: None,
        angle: 0.0,
        xofs: 0,
        yofs: 0,
    };
    (backdrop, margin, plan)
}

/// `fontstyle_string_width`.
pub fn fontstyle_string_width(
    font_style: &FontStyle,
    text: &str,
    scale_fac: f32,
    default_style: &BlfStyle,
    measurer: &dyn TextMeasurer,
) -> i32 {
    measurer.width(&fontstyle_blf(font_style, scale_fac, default_style), text)
}

/// `fontstyle_string_width_with_block_aspect`: measure at
/// `scale / aspect`, then scale the result back by `aspect`.
pub fn fontstyle_string_width_with_block_aspect(
    font_style: &FontStyle,
    text: &str,
    aspect: f32,
    scale_fac: f32,
    default_style: &BlfStyle,
    measurer: &dyn TextMeasurer,
) -> i32 {
    let style = fontstyle_blf_ex(font_style, scale_fac / aspect, default_style);
    (measurer.width(&style, text) as f32 * aspect) as i32
}

/// `fontstyle_height_max`: the line height at this style.
pub fn fontstyle_height_max(
    font_style: &FontStyle,
    scale_fac: f32,
    default_style: &BlfStyle,
    measurer: &dyn TextMeasurer,
) -> i32 {
    measurer
        .metrics(&fontstyle_blf(font_style, scale_fac, default_style))
        .line_height
}

/// User text-render preferences (`USER_TEXT_*` stand-ins).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextHinting {
    Default,
    None,
    Slight,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRenderPrefs {
    pub hinting: TextHinting,
    pub disable_aa: bool,
    pub render_subpixel_aa: bool,
}

/// Inputs to `style_init` that come from user preferences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleInitPrefs {
    pub dpi: i32,
    pub font_path_ui: String,
    pub font_path_ui_mono: String,
    pub text_render: TextRenderPrefs,
    pub has_existing_style: bool,
    pub has_existing_font: bool,
}

/// What `style_init` decides, with font loading recorded as actions.
#[derive(Debug, Clone, PartialEq)]
pub struct StyleInitPlan {
    /// DPI after recovery/clamping to [48, 144].
    pub dpi: i32,
    pub font_filepath: String,
    pub uifont_id: i16,
    /// Load the custom font, falling back to the built-in default.
    pub load_custom_font_first: bool,
    /// Load the custom mono font, falling back to the mono default.
    pub load_custom_mono_first: bool,
    /// Create the "Default Style" when none exists yet.
    pub create_default_style: bool,
    /// Default BLF style flags from the text-render preferences.
    pub default_flags: u32,
    /// Size/weight taken from the style's widget font.
    pub default_size: f32,
    pub default_weight: i32,
}

/// `style_init` decision logic: DPI recovery, font selection with
/// fallbacks, default-style creation, and flag derivation.
pub fn style_init_plan(prefs: &StyleInitPrefs, widget_font: &FontStyle) -> StyleInitPlan {
    let mut dpi = prefs.dpi;
    if dpi == 0 {
        dpi = 72;
    }
    dpi = dpi.clamp(48, 144);

    let (font_filepath, uifont_id, load_custom_font_first) = if !prefs.font_path_ui.is_empty() {
        (prefs.font_path_ui.clone(), UIFONT_CUSTOM1, true)
    } else {
        ("default".to_string(), UIFONT_DEFAULT, false)
    };

    let mut flags = blf_flags::NONE;
    match prefs.text_render.hinting {
        TextHinting::None => flags |= blf_flags::HINTING_NONE,
        TextHinting::Slight => flags |= blf_flags::HINTING_SLIGHT,
        TextHinting::Full => flags |= blf_flags::HINTING_FULL,
        TextHinting::Default => {}
    }
    if prefs.text_render.disable_aa {
        flags |= blf_flags::MONOCHROME;
    } else if prefs.text_render.render_subpixel_aa {
        flags |= blf_flags::RENDER_SUBPIXELAA;
    }

    StyleInitPlan {
        dpi,
        font_filepath,
        uifont_id,
        load_custom_font_first,
        load_custom_mono_first: !prefs.font_path_ui_mono.is_empty(),
        create_default_style: !prefs.has_existing_style,
        default_flags: flags,
        default_size: widget_font.points,
        default_weight: widget_font.character_weight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> ThemeTextShadow {
        ThemeTextShadow {
            shadow_type: FontShadowType::Offset,
            shadow_color: [0, 0, 0, 128],
            shadow_offset: [1, -1],
        }
    }

    #[test]
    fn default_style_values() {
        let style = style_new("Default Style", UIFONT_DEFAULT);
        assert_eq!(style.panelzoom, 1.0);
        assert_eq!(style.widget.points, DEFAULT_TEXT_POINTS);
        assert_eq!(style.widget.character_weight, 400);
        assert_eq!(style.columnspace, 8);
        assert_eq!(style.templatespace, 5);
        assert_eq!(style.boxspace, 5);
        assert_eq!(style.buttonspacex, 8);
        assert_eq!(style.buttonspacey, 2);
        assert_eq!(style.panelspace, 8);
        assert_eq!(style.panelouter, 4);
        assert_eq!(style_get(&[style.clone()]), Some(&style));
        assert_eq!(style_get(&[]), None);
    }

    #[test]
    fn dpi_style_scales_spacing_with_truncation() {
        let style = style_new("Default Style", UIFONT_DEFAULT);
        let scaled = style_get_dpi(&style, 1.5);
        assert_eq!(scaled.columnspace, 12);
        assert_eq!(scaled.templatespace, 7); // 7.5 truncates
        assert_eq!(scaled.buttonspacey, 3);
        // Fonts are not scaled here; BLF size handles that.
        assert_eq!(scaled.widget, style.widget);
    }

    #[test]
    fn blf_style_derivation() {
        let mut font = FontStyle::new(UIFONT_DEFAULT, 11.0);
        font.bold = true;
        let default = BlfStyle {
            fontid: 7,
            flags: blf_flags::HINTING_SLIGHT,
            ..Default::default()
        };
        let style = fontstyle_blf(&font, 2.0, &default);
        assert_eq!(style.fontid, 7);
        assert_eq!(style.size, 22.0);
        assert_eq!(style.weight, 400);
        assert_eq!(style.flags, blf_flags::HINTING_SLIGHT | blf_flags::BOLD);
    }

    #[test]
    fn shadow_outline_overrides_theme() {
        let outline = fontstyle_shadow_set(&theme(), 2.0, true);
        assert_eq!(outline.shadow, FontShadowType::Outline);
        assert_eq!(outline.shadow_offset, [0, 0]);
        let offset = fontstyle_shadow_set(&theme(), 2.0, false);
        assert_eq!(offset.shadow, FontShadowType::Offset);
        assert_eq!(offset.shadow_offset, [2, -2]);
        assert!((offset.shadow_color[3] - 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn draw_plan_alignment_and_centering() {
        let font = FontStyle::new(UIFONT_DEFAULT, 10.0);
        let rect = RectI::new(100, 200, 50, 70);
        let measurer = ApproxMeasurer;
        // "abcd" at size 10 measures 20px; height 8+2=10 in a 20px rect.
        let mut params = FontStyleDrawParams {
            align: FontStyleAlign::Center,
            ..Default::default()
        };
        let plan = fontstyle_draw_plan(
            &font,
            &rect,
            "abcd",
            [255, 255, 255, 255],
            &params,
            1.0,
            &BlfStyle::default(),
            9,
            &theme(),
            &measurer,
        );
        assert_eq!(plan.xofs, 40);
        assert_eq!(plan.yofs, 5);
        assert_eq!(plan.position, [140.0, 55.0, 0.0]);
        assert_eq!(plan.clip_rect, None);
        assert_eq!(plan.shadow, None);

        params.align = FontStyleAlign::Right;
        params.word_clip = true;
        params.use_shadow = true;
        params.use_mono = true;
        let plan = fontstyle_draw_plan(
            &font,
            &rect,
            "abcd",
            [0, 0, 0, 255],
            &params,
            1.0,
            &BlfStyle::default(),
            9,
            &theme(),
            &measurer,
        );
        assert_eq!(plan.xofs, 80);
        assert_eq!(plan.clip_rect, Some(rect));
        assert!(plan.shadow.is_some());
        assert_eq!(plan.style.fontid, 9);
        assert_eq!(plan.style.weight, 0);
    }

    #[test]
    fn draw_plan_wrap_draws_from_top_and_clamps() {
        let font = FontStyle::new(UIFONT_DEFAULT, 10.0);
        let rect = RectI::new(0, 30, 0, 10);
        let params = FontStyleDrawParams {
            word_wrap: true,
            wrap_width: 30,
            ..Default::default()
        };
        let plan = fontstyle_draw_plan(
            &font,
            &rect,
            "a much longer string",
            [0, 0, 0, 255],
            &params,
            1.0,
            &BlfStyle::default(),
            0,
            &theme(),
            &ApproxMeasurer,
        );
        // Line height 12 > rect height 10: yofs would be -2, clamped.
        assert_eq!(plan.yofs, 0);
        assert!(plan.style.flags & blf_flags::WORD_WRAP != 0);
        assert_eq!(plan.style.wrap_width, 30);
    }

    #[test]
    fn multiline_clip_and_plan() {
        let font = FontStyle::new(UIFONT_DEFAULT, 10.0);
        let rect = RectI::new(0, 50, 0, 36); // 3 lines of 12px
        let (plans, info) = fontstyle_draw_multiline_clipped_plan(
            &font,
            &rect,
            "one two three four five six",
            [255, 255, 255, 255],
            FontStyleAlign::Left,
            1.0,
            &BlfStyle::default(),
            &theme(),
            &ApproxMeasurer,
        );
        assert!(info.lines <= 3);
        assert_eq!(plans.len(), info.lines);
        // Lines descend by line height.
        for pair in plans.windows(2) {
            assert_eq!(pair[0].yofs - pair[1].yofs, 12);
        }
        assert!(plans.iter().all(|plan| plan.clip_rect == Some(rect)));
    }

    #[test]
    fn rotated_and_backdrop_plans() {
        let font = FontStyle::new(UIFONT_DEFAULT, 10.0);
        let rect = RectI::new(100, 120, 50, 150);
        let plan = fontstyle_draw_rotated_plan(
            &font,
            &rect,
            "label",
            [0, 0, 0, 255],
            1.0,
            &BlfStyle::default(),
            &theme(),
            &ApproxMeasurer,
        );
        assert!((plan.angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(plan.yofs, 25 + 5); // text width + 5
        assert!(plan.clip_rect.unwrap().xmin < rect.xmin);

        let (backdrop, radius, text_plan) = fontstyle_draw_simple_backdrop_plan(
            &font,
            10.0,
            20.0,
            "abcd",
            [1.0, 1.0, 1.0, 1.0],
            1.0,
            &BlfStyle::default(),
            &ApproxMeasurer,
        );
        assert_eq!(radius, 3.0); // line height 12 / 4
        assert_eq!(backdrop.xmin, 7.0);
        assert_eq!(backdrop.xmax, 10.0 + 20.0 + 3.0);
        assert_eq!(text_plan.position, [10.0, 20.0, 0.0]);
    }

    #[test]
    fn width_helpers() {
        let font = FontStyle::new(UIFONT_DEFAULT, 10.0);
        let default = BlfStyle::default();
        assert_eq!(
            fontstyle_string_width(&font, "abcd", 1.0, &default, &ApproxMeasurer),
            20
        );
        // Aspect 2: measure at half size (10px), scale back to 20.
        assert_eq!(
            fontstyle_string_width_with_block_aspect(
                &font,
                "abcd",
                2.0,
                1.0,
                &default,
                &ApproxMeasurer
            ),
            20
        );
        assert_eq!(
            fontstyle_height_max(&font, 1.0, &default, &ApproxMeasurer),
            12
        );
    }

    #[test]
    fn style_init_decisions() {
        let widget = FontStyle::new(UIFONT_DEFAULT, 11.0);
        let prefs = StyleInitPrefs {
            dpi: 0,
            font_path_ui: String::new(),
            font_path_ui_mono: "/fonts/mono.ttf".into(),
            text_render: TextRenderPrefs {
                hinting: TextHinting::Slight,
                disable_aa: false,
                render_subpixel_aa: true,
            },
            has_existing_style: false,
            has_existing_font: false,
        };
        let plan = style_init_plan(&prefs, &widget);
        assert_eq!(plan.dpi, 72);
        assert_eq!(plan.font_filepath, "default");
        assert_eq!(plan.uifont_id, UIFONT_DEFAULT);
        assert!(!plan.load_custom_font_first);
        assert!(plan.load_custom_mono_first);
        assert!(plan.create_default_style);
        assert_eq!(
            plan.default_flags,
            blf_flags::HINTING_SLIGHT | blf_flags::RENDER_SUBPIXELAA
        );

        let prefs = StyleInitPrefs {
            dpi: 300,
            font_path_ui: "/fonts/ui.ttf".into(),
            text_render: TextRenderPrefs {
                hinting: TextHinting::Full,
                disable_aa: true,
                render_subpixel_aa: true,
            },
            has_existing_style: true,
            ..prefs
        };
        let plan = style_init_plan(&prefs, &widget);
        assert_eq!(plan.dpi, 144);
        assert_eq!(plan.uifont_id, UIFONT_CUSTOM1);
        assert!(plan.load_custom_font_first);
        assert!(!plan.create_default_style);
        // Disabled AA wins over subpixel AA.
        assert_eq!(
            plan.default_flags,
            blf_flags::HINTING_FULL | blf_flags::MONOCHROME
        );
    }
}
