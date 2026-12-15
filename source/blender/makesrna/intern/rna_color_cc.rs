// RNA color types: curve mappings, color ramps, scopes, and the
// color-managed display/view/colorspace settings.
//
// Accessors, range callbacks, path resolution, ramp evaluation and
// the name-indexed color-management enums are implemented over local
// models. Dynamic OCIO item lists become caller-supplied registries.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_color.cc";
pub const ORIGINAL_LINES: usize = 1638;
pub const STATUS: &str = "written-partial: BKE curvemapping table evaluation approximated by point interpolation (no handle/table sampling); OCIO/IMB dynamic display/view/look/colorspace items and whitepoint conversion approximated via caller registries; depsgraph/notifier/sequencer-cache effects returned as values";

// Shared local stand-ins for the RNA builder surface. Each converted file
// carries its own copy; module wiring and deduplication are a later phase.

/// One entry of an RNA enum property item table. Headings and separators
/// keep `kind` set accordingly and carry no identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    /// Icon constant name as written upstream (`"0"` when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// `"item"`, `"heading"` or `"separator"`.
    pub kind: &'static str,
}

/// An RNA struct definition (`add_struct` plus its chained calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
}

/// An RNA property definition, or a function parameter when nested in a
/// [`FunctionDef`]. Empty strings mean the builder call was not made;
/// ranges/defaults keep the exact upstream expression text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind: bool/int/float/enum/string/pointer/collection/array.
    pub kind: &'static str,
    /// `PROP_*` subtype, empty when none was given.
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA binding, e.g. `sdna:flag,PROF_USE_CLIP` or `sdna_negative:...`.
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Name of the enum item table in [`ENUM_TABLES`], when static.
    pub enum_items: &'static str,
    /// Getter/setter/item-function callback names, verbatim.
    pub funcs: &'static str,
    /// Update callback / notifier expression, verbatim.
    pub update: &'static str,
    pub editable: &'static str,
    pub struct_type: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
    /// Extra positional builder arguments (array size, subtype, ...).
    pub args: &'static str,
}

/// An RNA function definition (`add_function`) with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static str,
    pub params: &'static [PropDef],
}

/// Look up a property definition by owning struct and identifier.
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

/// Look up a struct definition by name.
pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look up a static enum item table by its upstream variable name.
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, items)| *items)
}

/// Identifier for an enum value, skipping headings/separators.
pub fn enum_identifier(table: &str, value: i32) -> Option<&'static str> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.value == value)
        .map(|i| i.identifier)
}

/// Value for an enum identifier, skipping headings/separators.
pub fn enum_value(table: &str, identifier: &str) -> Option<i32> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.identifier == identifier)
        .map(|i| i.value)
}


/// Curve mapping constants (`DNA_color_types.h`).
pub const CM_TOT: usize = 4;
pub const CUMA_HANDLE_VECTOR: i32 = 1 << 1;
pub const CUMA_HANDLE_AUTO_ANIM: i32 = 1 << 2;
pub const CUMA_DO_CLIP: i32 = 1 << 0;
pub const CUMA_USE_WRAPPING: i32 = 1 << 5;
pub const CURVE_TONE_STANDARD: i32 = 0;
pub const CURVE_TONE_FILMLIKE: i32 = 2;
/// View-settings flags.
pub const COLORMANAGE_VIEW_USE_CURVES: i32 = 1 << 0;
pub const COLORMANAGE_VIEW_ONLY_VIEW_LOOK: i32 = 1 << 3;
/// Color ramp limits and modes (`DNA_colorband_types.h`).
pub const MAXCOLORBAND: usize = 32;
pub const COLBAND_BLEND_RGB: i32 = 0;
pub const COLBAND_BLEND_HSV: i32 = 1;
pub const COLBAND_BLEND_HSL: i32 = 2;
pub const COLBAND_INTERP_LINEAR: i32 = 0;
pub const COLBAND_INTERP_EASE: i32 = 1;
pub const COLBAND_INTERP_B_SPLINE: i32 = 2;
pub const COLBAND_INTERP_CARDINAL: i32 = 3;
pub const COLBAND_INTERP_CONSTANT: i32 = 4;
pub const COLBAND_HUE_NEAR: i32 = 0;
pub const COLBAND_HUE_FAR: i32 = 1;
pub const COLBAND_HUE_CW: i32 = 2;
pub const COLBAND_HUE_CCW: i32 = 3;

// ---------------------------------------------------------------------
// CurveMap / CurveMapping
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveMapPoint {
    pub x: f32,
    pub y: f32,
    pub handle_type: i32,
    pub select: bool,
}

impl CurveMapPoint {
    pub fn location(&self) -> [f32; 2] {
        [self.x, self.y]
    }
}

/// One curve of a mapping; `None` points model a null curve upstream.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CurveMap {
    pub points: Option<Vec<CurveMapPoint>>,
    /// 0 = extend horizontally, 16 = extrapolate (`prop_extend_items`).
    pub extend: i32,
}

impl CurveMap {
    pub fn new(points: Vec<CurveMapPoint>) -> Self {
        Self { points: Some(points), extend: 0 }
    }

    pub fn add_point(&mut self, position: f32, value: f32) -> usize {
        let points = self.points.get_or_insert_with(Vec::new);
        let point = CurveMapPoint { x: position, y: value, handle_type: 0, select: false };
        let index = points.iter().position(|p| p.x > position).unwrap_or(points.len());
        points.insert(index, point);
        index
    }

    /// Removal keeps at least two points, as upstream.
    pub fn remove_point(&mut self, index: usize) -> Result<(), &'static str> {
        let points = self.points.as_mut().ok_or("Unable to remove curve point")?;
        if points.len() <= 2 || index >= points.len() {
            return Err("Unable to remove curve point");
        }
        points.remove(index);
        Ok(())
    }

    fn evaluate(&self, value: f32) -> f32 {
        let Some(points) = &self.points else { return value };
        if points.is_empty() {
            return value;
        }
        if value <= points[0].x {
            if self.extend == 0 || points.len() < 2 {
                return points[0].y;
            }
            let (a, b) = (&points[0], &points[1]);
            return extrapolate(a, b, value);
        }
        let last = &points[points.len() - 1];
        if value >= last.x {
            if self.extend == 0 || points.len() < 2 {
                return last.y;
            }
            let a = &points[points.len() - 2];
            return extrapolate(a, last, value);
        }
        for pair in points.windows(2) {
            if value >= pair[0].x && value <= pair[1].x {
                let span = pair[1].x - pair[0].x;
                let t = if span > 0.0 { (value - pair[0].x) / span } else { 0.0 };
                return pair[0].y + (pair[1].y - pair[0].y) * t;
            }
        }
        last.y
    }
}

fn extrapolate(a: &CurveMapPoint, b: &CurveMapPoint, value: f32) -> f32 {
    let span = b.x - a.x;
    if span == 0.0 {
        return a.y;
    }
    a.y + (b.y - a.y) * (value - a.x) / span
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ClipRect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

/// Local stand-in for `CurveMapping`.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveMapping {
    pub curves: [CurveMap; CM_TOT],
    pub flag: i32,
    pub tone: i32,
    pub current: i32,
    pub clip: ClipRect,
    pub black: [f32; 3],
    pub white: [f32; 3],
    pub table_initialized: bool,
    pub changed: bool,
}

impl Default for CurveMapping {
    fn default() -> Self {
        let identity = || {
            CurveMap::new(vec![
                CurveMapPoint { x: 0.0, y: 0.0, handle_type: 0, select: false },
                CurveMapPoint { x: 1.0, y: 1.0, handle_type: 0, select: false },
            ])
        };
        Self {
            curves: [identity(), identity(), identity(), identity()],
            flag: CUMA_DO_CLIP,
            tone: CURVE_TONE_STANDARD,
            current: 0,
            clip: ClipRect { xmin: 0.0, ymin: 0.0, xmax: 1.0, ymax: 1.0 },
            black: [0.0; 3],
            white: [1.0; 3],
            table_initialized: false,
            changed: false,
        }
    }
}

impl CurveMapping {
    /// Number of leading curves that exist (stops at the first null).
    pub fn curves_length(&self) -> usize {
        self.curves.iter().take_while(|c| c.points.is_some()).count()
    }

    pub fn use_clip(&self) -> bool {
        self.flag & CUMA_DO_CLIP != 0
    }

    /// Wrapped curves always clip; the setter is a no-op for them.
    pub fn set_use_clip(&mut self, value: bool) {
        if self.flag & CUMA_USE_WRAPPING != 0 {
            return;
        }
        if value {
            self.flag |= CUMA_DO_CLIP;
        } else {
            self.flag &= !CUMA_DO_CLIP;
        }
        self.changed = true;
    }

    pub fn set_black_level(&mut self, values: [f32; 3]) {
        self.black = values;
        self.changed = true;
    }

    pub fn set_white_level(&mut self, values: [f32; 3]) {
        self.white = values;
        self.changed = true;
    }

    /// Film-like tone uses only the combined (fourth) curve.
    pub fn tone_update(&mut self) {
        if self.tone == CURVE_TONE_FILMLIKE {
            self.current = 3;
        }
        self.changed = true;
    }

    // Dynamic range callbacks: each clip bound is limited by its pair.
    pub fn clip_min_x_range(&self) -> (f32, f32) {
        (-100.0, self.clip.xmax)
    }
    pub fn clip_min_y_range(&self) -> (f32, f32) {
        (-100.0, self.clip.ymax)
    }
    pub fn clip_max_x_range(&self) -> (f32, f32) {
        (self.clip.xmin, 100.0)
    }
    pub fn clip_max_y_range(&self) -> (f32, f32) {
        (self.clip.ymin, 100.0)
    }

    pub fn initialize(&mut self) {
        self.table_initialized = true;
    }

    /// Evaluate one owned curve; foreign curve indices are an error.
    pub fn evaluate(&mut self, curve_index: usize, value: f32) -> Result<f32, &'static str> {
        if curve_index >= CM_TOT {
            return Err("CurveMapping does not own CurveMap");
        }
        if !self.table_initialized {
            self.initialize();
        }
        let mut result = self.curves[curve_index].evaluate(value);
        if self.use_clip() {
            result = result.clamp(self.clip.ymin, self.clip.ymax);
        }
        Ok(result)
    }
}

/// Sequencer strips whose curves modifier uses a given mapping get
/// their cache invalidated; modelled as matching strip indices.
pub fn seq_strips_to_invalidate(
    strips_modifier_curve_ids: &[Option<usize>],
    mapping_id: usize,
) -> Vec<usize> {
    strips_modifier_curve_ids
        .iter()
        .enumerate()
        .filter(|(_, id)| **id == Some(mapping_id))
        .map(|(i, _)| i)
        .collect()
}

// ---------------------------------------------------------------------
// ColorRamp
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorRampElement {
    pub color: [f32; 4],
    pub position: f32,
}

/// Owner kinds that change ramp path/update behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RampOwner {
    NodeTree,
    LineStyle,
    Material,
    Texture,
    Object,
    ParticleSettings,
    Other,
    None,
}

/// Local stand-in for `ColorBand`.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorRamp {
    pub elements: Vec<ColorRampElement>,
    pub current: usize,
    pub interpolation: i32,
    pub hue_interpolation: i32,
    pub color_mode: i32,
}

impl Default for ColorRamp {
    fn default() -> Self {
        Self {
            elements: vec![
                ColorRampElement { color: [0.0, 0.0, 0.0, 1.0], position: 0.0 },
                ColorRampElement { color: [1.0, 1.0, 1.0, 1.0], position: 1.0 },
            ],
            current: 0,
            interpolation: COLBAND_INTERP_LINEAR,
            hue_interpolation: COLBAND_HUE_NEAR,
            color_mode: COLBAND_BLEND_RGB,
        }
    }
}

impl ColorRamp {
    fn sort(&mut self) {
        let current_pos = self.elements.get(self.current).map(|e| e.position);
        self.elements.sort_by(|a, b| a.position.partial_cmp(&b.position).unwrap());
        if let Some(pos) = current_pos {
            self.current = self.elements.iter().position(|e| e.position == pos).unwrap_or(0);
        }
    }

    /// Add an element coloured by evaluating the ramp at `position`
    /// (black when the ramp is empty); fails at the 32-element limit.
    pub fn element_new(&mut self, position: f32) -> Result<usize, String> {
        if self.elements.len() >= MAXCOLORBAND {
            return Err(format!("Unable to add element to colorband (limit {MAXCOLORBAND})"));
        }
        let color = if self.elements.is_empty() { [0.0; 4] } else { self.evaluate(position) };
        self.elements.push(ColorRampElement { color, position });
        self.current = self.elements.len() - 1;
        self.sort();
        Ok(self.current)
    }

    pub fn element_remove(&mut self, index: usize) -> Result<(), &'static str> {
        if self.elements.len() < 2 || index >= self.elements.len() {
            return Err("Element not found in element collection or last element");
        }
        self.elements.remove(index);
        if self.current > 0 {
            self.current -= 1;
        }
        Ok(())
    }

    pub fn evaluate(&self, position: f32) -> [f32; 4] {
        if self.elements.is_empty() {
            return [0.0; 4];
        }
        let first = &self.elements[0];
        let last = &self.elements[self.elements.len() - 1];
        if position <= first.position {
            return first.color;
        }
        if position >= last.position {
            return last.color;
        }
        for pair in self.elements.windows(2) {
            if position >= pair[0].position && position <= pair[1].position {
                let span = pair[1].position - pair[0].position;
                let mut t = if span > 0.0 { (position - pair[0].position) / span } else { 0.0 };
                match self.interpolation {
                    COLBAND_INTERP_CONSTANT => return pair[0].color,
                    COLBAND_INTERP_EASE => t = t * t * (3.0 - 2.0 * t),
                    // B-spline/cardinal need neighbour points; linear
                    // fallback is the documented approximation here.
                    _ => {}
                }
                return self.blend(pair[0].color, pair[1].color, t);
            }
        }
        last.color
    }

    fn blend(&self, a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
        let alpha = a[3] + (b[3] - a[3]) * t;
        match self.color_mode {
            COLBAND_BLEND_HSV | COLBAND_BLEND_HSL => {
                let hsl = self.color_mode == COLBAND_BLEND_HSL;
                let ca = rgb_to_hsv(a, hsl);
                let cb = rgb_to_hsv(b, hsl);
                let hue = blend_hue(ca[0], cb[0], t, self.hue_interpolation);
                let mixed = [
                    hue,
                    ca[1] + (cb[1] - ca[1]) * t,
                    ca[2] + (cb[2] - ca[2]) * t,
                ];
                let rgb = hsv_to_rgb(mixed, hsl);
                [rgb[0], rgb[1], rgb[2], alpha]
            }
            _ => [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                alpha,
            ],
        }
    }

    /// RNA path of the ramp inside its owner.
    pub fn path(owner: RampOwner, node_path: Option<&str>, linestyle_path: Option<&str>) -> Option<String> {
        match owner {
            RampOwner::NodeTree => node_path.map(|p| format!("{p}.color_ramp")),
            RampOwner::LineStyle => linestyle_path.map(str::to_owned),
            RampOwner::Material => Some("grease_pencil.gradient".to_owned()),
            _ => Some("color_ramp".to_owned()),
        }
    }

    pub fn element_path(ramp_path: &str, index: usize) -> String {
        format!("{ramp_path}.elements[{index}]")
    }

    /// What an update tags/notifies, by owner kind.
    pub fn update_effect(owner: RampOwner) -> &'static str {
        match owner {
            RampOwner::Material => "tag material, notify shading draw",
            RampOwner::NodeTree => "tag ramp nodes, ensure main invariants",
            RampOwner::Texture => "tag texture, notify texture",
            RampOwner::LineStyle => "notify linestyle",
            RampOwner::Object | RampOwner::ParticleSettings => "notify object particle edited",
            _ => "none",
        }
    }
}

fn blend_hue(a: f32, b: f32, t: f32, mode: i32) -> f32 {
    let mut diff = b - a;
    match mode {
        COLBAND_HUE_NEAR => {
            if diff > 0.5 {
                diff -= 1.0;
            } else if diff < -0.5 {
                diff += 1.0;
            }
        }
        COLBAND_HUE_FAR => {
            if diff.abs() < 0.5 {
                diff += if diff >= 0.0 { -1.0 } else { 1.0 };
            }
        }
        COLBAND_HUE_CW => {
            if diff < 0.0 {
                diff += 1.0;
            }
        }
        COLBAND_HUE_CCW => {
            if diff > 0.0 {
                diff -= 1.0;
            }
        }
        _ => {}
    }
    (a + diff * t).rem_euclid(1.0)
}

fn rgb_to_hsv(color: [f32; 4], hsl: bool) -> [f32; 3] {
    let (r, g, b) = (color[0], color[1], color[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    if hsl {
        let lightness = (max + min) / 2.0;
        let saturation = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * lightness - 1.0).abs())
        };
        [hue, saturation, lightness]
    } else {
        let saturation = if max == 0.0 { 0.0 } else { delta / max };
        [hue, saturation, max]
    }
}

fn hsv_to_rgb(hsv: [f32; 3], hsl: bool) -> [f32; 3] {
    let (h, s, v) = (hsv[0].rem_euclid(1.0) * 6.0, hsv[1], hsv[2]);
    let chroma = if hsl { (1.0 - (2.0 * v - 1.0).abs()) * s } else { v * s };
    let x = chroma * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as i32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = if hsl { v - chroma / 2.0 } else { v - chroma };
    [r + m, g + m, b + m]
}

// ---------------------------------------------------------------------
// Histogram / Scopes
// ---------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Scopes {
    pub ok: bool,
    pub wavefrm_mode: i32,
    pub vecscope_mode: i32,
    pub sample_full: bool,
}

impl Scopes {
    /// Any scopes property update invalidates the computed data.
    pub fn update(&mut self) {
        self.ok = false;
    }
}

// ---------------------------------------------------------------------
// Color-managed settings
// ---------------------------------------------------------------------

/// Caller-supplied registry standing in for the OCIO configuration:
/// ordered names for each dynamic enum.
#[derive(Debug, Default, Clone)]
pub struct ColorManagementRegistry {
    pub displays: Vec<String>,
    pub views: Vec<String>,
    pub looks: Vec<String>,
    pub colorspaces: Vec<String>,
    pub interop_ids: Vec<String>,
    /// Colorspace name for the data role.
    pub data_colorspace: String,
    /// Valid looks per view transform name.
    pub looks_for_view: Vec<(String, Vec<String>)>,
}

fn name_index(names: &[String], name: &str) -> i32 {
    names.iter().position(|n| n == name).map(|i| i as i32).unwrap_or(-1)
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ColorManagedDisplaySettings {
    pub display_device: String,
    pub emulation: i32,
}

impl ColorManagedDisplaySettings {
    pub fn display_device_get(&self, registry: &ColorManagementRegistry) -> i32 {
        name_index(&registry.displays, &self.display_device)
    }

    /// Invalid indices keep the current display (animation may hold
    /// values that no longer exist).
    pub fn display_device_set(&mut self, registry: &ColorManagementRegistry, value: i32) {
        if let Some(name) = registry.displays.get(value.max(0) as usize) {
            if value >= 0 && !name.is_empty() {
                self.display_device = name.clone();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColorManagedViewSettings {
    pub view_transform: String,
    pub look: String,
    pub flag: i32,
    pub curve_mapping: Option<CurveMapping>,
    pub temperature: f32,
    pub tint: f32,
    /// HDR/emulation capability of the owning scene display, when this
    /// is the scene's own view settings.
    pub display_is_hdr: bool,
    pub display_supports_emulation: bool,
    pub is_scene_view_settings: bool,
}

impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self {
            view_transform: String::new(),
            look: String::new(),
            flag: 0,
            curve_mapping: None,
            temperature: 6500.0,
            tint: 0.0,
            display_is_hdr: false,
            display_supports_emulation: false,
            is_scene_view_settings: false,
        }
    }
}

impl ColorManagedViewSettings {
    pub fn view_transform_get(&self, registry: &ColorManagementRegistry) -> i32 {
        name_index(&registry.views, &self.view_transform)
    }

    /// Setting the view also re-validates the look against that view.
    pub fn view_transform_set(&mut self, registry: &ColorManagementRegistry, value: i32) {
        let Some(name) = registry.views.get(value.max(0) as usize) else { return };
        if value < 0 {
            return;
        }
        self.view_transform = name.clone();
        if let Some((_, looks)) = registry.looks_for_view.iter().find(|(v, _)| v == name) {
            if !looks.contains(&self.look) {
                if let Some(first) = looks.first() {
                    self.look = first.clone();
                }
            }
        }
    }

    pub fn look_get(&self, registry: &ColorManagementRegistry) -> i32 {
        name_index(&registry.looks, &self.look)
    }

    pub fn look_set(&mut self, registry: &ColorManagementRegistry, value: i32) {
        if value >= 0 {
            if let Some(name) = registry.looks.get(value as usize) {
                self.look = name.clone();
            }
        }
    }

    pub fn use_curves(&self) -> bool {
        self.flag & COLORMANAGE_VIEW_USE_CURVES != 0
    }

    /// Enabling curves creates the mapping on first use.
    pub fn set_use_curves(&mut self, value: bool) {
        if value {
            self.flag |= COLORMANAGE_VIEW_USE_CURVES;
            if self.curve_mapping.is_none() {
                self.curve_mapping = Some(CurveMapping::default());
            }
        } else {
            self.flag &= !COLORMANAGE_VIEW_USE_CURVES;
        }
    }

    /// Approximate whitepoint RGB from temperature/tint.
    pub fn whitepoint(&self) -> [f32; 3] {
        let t = (self.temperature / 6500.0).clamp(0.2, 3.0);
        let warm = 1.0 / t;
        [
            (warm).clamp(0.0, 2.0),
            (1.0 + self.tint * 0.1).clamp(0.0, 2.0),
            (t).clamp(0.0, 2.0),
        ]
    }

    pub fn set_whitepoint(&mut self, value: [f32; 3]) {
        if value[2] > 0.0 {
            self.temperature = 6500.0 * value[2].clamp(0.2, 3.0);
        }
        self.tint = (value[1] - 1.0) * 10.0;
    }

    pub fn is_hdr(&self) -> bool {
        self.is_scene_view_settings && self.display_is_hdr
    }

    pub fn support_emulation(&self) -> bool {
        self.is_scene_view_settings && self.display_supports_emulation
    }

    /// `(editable, info)` for the only-view/look restriction.
    pub fn only_view_look_editable(&self) -> (bool, Option<&'static str>) {
        if self.flag & COLORMANAGE_VIEW_ONLY_VIEW_LOOK != 0 {
            (false, Some("Only view transform and look can be edited for these settings"))
        } else {
            (true, None)
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ColorManagedColorspaceSettings {
    pub name: String,
    pub interop_id: String,
}

impl ColorManagedColorspaceSettings {
    pub fn is_data(&self, registry: &ColorManagementRegistry) -> bool {
        self.name == registry.data_colorspace
    }

    /// Setting `is_data` true switches to the data colorspace; false
    /// is a no-op upstream.
    pub fn set_is_data(&mut self, registry: &ColorManagementRegistry, value: bool) {
        if value {
            self.name = registry.data_colorspace.clone();
        }
    }

    pub fn colorspace_get(&self, registry: &ColorManagementRegistry) -> i32 {
        name_index(&registry.colorspaces, &self.name)
    }

    pub fn colorspace_set(&mut self, registry: &ColorManagementRegistry, value: i32) {
        if value >= 0 {
            if let Some(name) = registry.colorspaces.get(value as usize) {
                if !name.is_empty() {
                    self.name = name.clone();
                }
            }
        }
    }

    /// Interop index: -1 is the explicit "None" default item.
    pub fn interop_id_get(&self, registry: &ColorManagementRegistry) -> i32 {
        if self.interop_id.is_empty() {
            -1
        } else {
            name_index(&registry.interop_ids, &self.interop_id)
        }
    }

    pub fn interop_id_set(&mut self, registry: &ColorManagementRegistry, value: i32) {
        if value < 0 {
            self.interop_id.clear();
        } else if let Some(name) = registry.interop_ids.get(value as usize) {
            self.interop_id = name.clone();
        }
    }

    /// Reload-update effect by owner kind.
    pub fn reload_effect(owner: RampOwner) -> &'static str {
        match owner {
            RampOwner::Other => "tag image/clip source, signal colormanage, invalidate strips",
            RampOwner::None => "none (operator settings)",
            _ => "invalidate sequencer strips",
        }
    }
}

/// Sequencer colorspace settings always resolve to this path.
pub fn sequencer_colorspace_path() -> &'static str {
    "sequencer_colorspace_settings"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_setter_blocked_when_wrapping() {
        let mut mapping = CurveMapping::default();
        mapping.set_use_clip(false);
        assert!(!mapping.use_clip());
        mapping.flag |= CUMA_USE_WRAPPING;
        mapping.set_use_clip(true);
        assert!(!mapping.use_clip());
    }

    #[test]
    fn tone_and_ranges() {
        let mut mapping = CurveMapping::default();
        mapping.tone = CURVE_TONE_FILMLIKE;
        mapping.tone_update();
        assert_eq!(mapping.current, 3);
        assert_eq!(mapping.clip_min_x_range(), (-100.0, 1.0));
        assert_eq!(mapping.clip_max_y_range(), (0.0, 100.0));
        assert_eq!(mapping.curves_length(), 4);
        mapping.curves[2].points = None;
        assert_eq!(mapping.curves_length(), 2);
        assert!(mapping.evaluate(9, 0.5).is_err());
        assert_eq!(mapping.evaluate(0, 0.25).unwrap(), 0.25);
    }

    #[test]
    fn ramp_evaluate_add_remove() {
        let mut ramp = ColorRamp::default();
        assert_eq!(ramp.evaluate(0.5), [0.5, 0.5, 0.5, 1.0]);
        ramp.interpolation = COLBAND_INTERP_CONSTANT;
        assert_eq!(ramp.evaluate(0.5), [0.0, 0.0, 0.0, 1.0]);
        ramp.interpolation = COLBAND_INTERP_LINEAR;
        let idx = ramp.element_new(0.5).unwrap();
        assert_eq!(ramp.elements[idx].color, [0.5, 0.5, 0.5, 1.0]);
        assert!(ramp.element_remove(idx).is_ok());
        // Upstream BKE_colorband_element_remove only refuses when
        // tot < 2, so removing from two elements (leaving one) succeeds;
        // removing the last remaining element is the error case.
        assert!(ramp.element_remove(0).is_ok());
        assert_eq!(ramp.elements.len(), 1);
        assert!(ramp.element_remove(0).is_err());
        assert_eq!(
            ColorRamp::path(RampOwner::Material, None, None).unwrap(),
            "grease_pencil.gradient"
        );
        assert_eq!(ColorRamp::element_path("color_ramp", 2), "color_ramp.elements[2]");
    }

    #[test]
    fn ramp_hsv_blend() {
        let mut ramp = ColorRamp::default();
        ramp.elements[0].color = [1.0, 0.0, 0.0, 1.0];
        ramp.elements[1].color = [0.0, 0.0, 1.0, 1.0];
        ramp.color_mode = COLBAND_BLEND_HSV;
        let mid = ramp.evaluate(0.5);
        // Red -> blue the short way passes through magenta.
        assert!(mid[0] > 0.9 && mid[2] > 0.9 && mid[1] < 0.1);
    }

    #[test]
    fn color_managed_name_indices() {
        let registry = ColorManagementRegistry {
            displays: vec!["sRGB".into(), "Rec.709".into()],
            views: vec!["Standard".into(), "Filmic".into()],
            looks: vec!["None".into(), "High Contrast".into()],
            colorspaces: vec!["sRGB".into(), "Non-Color".into()],
            interop_ids: vec!["lin_rec709".into()],
            data_colorspace: "Non-Color".into(),
            looks_for_view: vec![("Standard".into(), vec!["None".into()])],
        };
        let mut display = ColorManagedDisplaySettings { display_device: "sRGB".into(), emulation: 0 };
        assert_eq!(display.display_device_get(&registry), 0);
        display.display_device_set(&registry, 99); // invalid: keep current
        assert_eq!(display.display_device, "sRGB");
        display.display_device_set(&registry, 1);
        assert_eq!(display.display_device, "Rec.709");

        let mut view = ColorManagedViewSettings {
            view_transform: "Filmic".into(),
            look: "High Contrast".into(),
            ..Default::default()
        };
        view.view_transform_set(&registry, 0);
        assert_eq!(view.view_transform, "Standard");
        assert_eq!(view.look, "None"); // re-validated for the view
        assert!(!view.use_curves());
        view.set_use_curves(true);
        assert!(view.use_curves() && view.curve_mapping.is_some());

        let mut space = ColorManagedColorspaceSettings::default();
        assert!(!space.is_data(&registry));
        space.set_is_data(&registry, true);
        assert!(space.is_data(&registry));
        assert_eq!(space.interop_id_get(&registry), -1);
        space.interop_id_set(&registry, 0);
        assert_eq!(space.interop_id, "lin_rec709");
    }

    #[test]
    fn scopes_update_invalidates() {
        let mut scopes = Scopes { ok: true, ..Default::default() };
        scopes.update();
        assert!(!scopes.ok);
    }

    #[test]
    fn definition_tables() {
        assert_eq!(STRUCTS.len(), 13);
        assert_eq!(enum_value("prop_interpolation_items", "CONSTANT"), Some(COLBAND_INTERP_CONSTANT));
        let prop = find_property("ColorRampElement", "position").unwrap();
        assert_eq!(prop.kind, "float");
        assert!(FUNCTIONS.iter().any(|f| f.identifier == "evaluate"));
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "CurveMapPoint", base: "", label: "CurveMapPoint", description: "Point of a curve used for a curve mapping", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveMapPoints", base: "", label: "Curve Map Point", description: "Collection of Curve Map Points", sdna: "sdna:CurveMap", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveMap", base: "", label: "CurveMap", description: "Curve in a curve mapping", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveMapping", base: "", label: "CurveMapping", description: "Curve mapping to map color, vector and scalar values to other values using a user defined curve", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "ColorRampElement", base: "", label: "Color Ramp Element", description: "Element defining a color at a position in the color ramp", sdna: "sdna:CBData", icon: "", path_func: "rna_ColorRampElement_path", flags: "" },
    StructDef { name: "ColorRampElements", base: "", label: "Color Ramp Elements", description: "Collection of Color Ramp Elements", sdna: "sdna:ColorBand", icon: "", path_func: "rna_ColorRampElement_path", flags: "" },
    StructDef { name: "ColorRamp", base: "", label: "Color Ramp", description: "Color ramp mapping a scalar value to a color", sdna: "sdna:ColorBand", icon: "", path_func: "rna_ColorRamp_path", flags: "" },
    StructDef { name: "Histogram", base: "", label: "Histogram", description: "Statistical view of the levels of color in an image", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "Scopes", base: "", label: "Scopes", description: "Scopes for statistical view of an image", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "ColorManagedDisplaySettings", base: "", label: "ColorManagedDisplaySettings", description: "Color management specific to display device", sdna: "", icon: "", path_func: "rna_ColorManagedDisplaySettings_path", flags: "" },
    StructDef { name: "ColorManagedViewSettings", base: "", label: "ColorManagedViewSettings", description: "Color management settings used for displaying images on the display", sdna: "", icon: "", path_func: "rna_ColorManagedViewSettings_path", flags: "" },
    StructDef { name: "ColorManagedInputColorspaceSettings", base: "", label: "ColorManagedInputColorspaceSettings", description: "Input color space settings", sdna: "", icon: "", path_func: "rna_ColorManagedInputColorspaceSettings_path", flags: "" },
    StructDef { name: "ColorManagedSequencerColorspaceSettings", base: "", label: "ColorManagedSequencerColorspaceSettings", description: "Input color space settings", sdna: "", icon: "", path_func: "rna_ColorManagedSequencerColorspaceSettings_path", flags: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "CurveMapPoint", identifier: "location", kind: "float_array", subtype: "PROP_XYZ", label: "Location", description: "X/Y coordinates of the curve point", sdna: "sdna:x", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "2, PROP_XYZ" },
    PropDef { struct_name: "CurveMapPoint", identifier: "handle_type", kind: "enum", subtype: "", label: "Handle Type", description: "Curve interpolation at this point: Bézier or vector", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_handle_type_items", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapPoint", identifier: "select", kind: "bool", subtype: "", label: "Select", description: "Selection state of the curve point", sdna: "sdna:flag,CUMA_SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMap", identifier: "points", kind: "collection", subtype: "", label: "Points", description: "", sdna: "sdna:curve,totpoint", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveMapPoint", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "tone", kind: "enum", subtype: "", label: "Tone", description: "Tone of the curve", sdna: "sdna:tone", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "tone_items", funcs: "", update: "\"rna_CurveMapping_tone_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "use_clip", kind: "bool", subtype: "", label: "Clip", description: "Force the curve view to fit a defined boundary", sdna: "sdna:flag,CUMA_DO_CLIP", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveMapping_clip_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "clip_min_x", kind: "float", subtype: "", label: "Clip Min X", description: "", sdna: "sdna:clipr.xmin", range: "-100.0f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_CurveMapping_clipminx_range\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "clip_min_y", kind: "float", subtype: "", label: "Clip Min Y", description: "", sdna: "sdna:clipr.ymin", range: "-100.0f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_CurveMapping_clipminy_range\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "clip_max_x", kind: "float", subtype: "", label: "Clip Max X", description: "", sdna: "sdna:clipr.xmax", range: "-100.0f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_CurveMapping_clipmaxx_range\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "clip_max_y", kind: "float", subtype: "", label: "Clip Max Y", description: "", sdna: "sdna:clipr.ymax", range: "-100.0f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_CurveMapping_clipmaxy_range\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "extend", kind: "enum", subtype: "", label: "Extend", description: "Extrapolate the curve or extend it horizontally", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_extend_items", funcs: "", update: "\"rna_CurveMapping_extend_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_ID_CURVE_LEGACY)", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "curves", kind: "collection", subtype: "", label: "Curves", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurveMapping_curves_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_CurveMapping_curves_length\"", update: "", editable: "", struct_type: "CurveMap", flags: "", args: "" },
    PropDef { struct_name: "CurveMapping", identifier: "black_level", kind: "float_array", subtype: "PROP_COLOR", label: "Black Level", description: "For RGB curves, the color that black is mapped to", sdna: "sdna:black", range: "-FLT_MAX, FLT_MAX", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "1", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveMapping_black_level_set\"", update: "", editable: "", struct_type: "", flags: "", args: "3, PROP_COLOR" },
    PropDef { struct_name: "CurveMapping", identifier: "white_level", kind: "float_array", subtype: "PROP_COLOR", label: "White Level", description: "For RGB curves, the color that white is mapped to", sdna: "sdna:white", range: "-FLT_MAX, FLT_MAX", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "1", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveMapping_white_level_set\"", update: "", editable: "", struct_type: "", flags: "", args: "3, PROP_COLOR" },
    PropDef { struct_name: "ColorRampElement", identifier: "color", kind: "float_array", subtype: "PROP_COLOR", label: "Color", description: "Set color of selected color stop", sdna: "sdna:r", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "4, PROP_COLOR" },
    PropDef { struct_name: "ColorRampElement", identifier: "alpha", kind: "float", subtype: "PROP_COLOR", label: "Alpha", description: "Set alpha of selected color stop", sdna: "sdna:a", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "PROP_COLOR" },
    PropDef { struct_name: "ColorRampElement", identifier: "position", kind: "float", subtype: "", label: "Position", description: "Set position of selected color stop", sdna: "sdna:pos", range: "0, 1", soft_range: "", default_value: "", step: "0.5f", precision: "", enum_items: "", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorRamp", identifier: "elements", kind: "collection", subtype: "PROP_COLOR", label: "Elements", description: "", sdna: "sdna:data,tot", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "ColorRampElement", flags: "", args: "PROP_COLOR" },
    PropDef { struct_name: "ColorRamp", identifier: "interpolation", kind: "enum", subtype: "", label: "Interpolation", description: "Set interpolation between color stops", sdna: "sdna:ipotype", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_interpolation_items", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorRamp", identifier: "hue_interpolation", kind: "enum", subtype: "", label: "Color Interpolation", description: "Set color interpolation", sdna: "sdna:ipotype_hue", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_hsv_items", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorRamp", identifier: "color_mode", kind: "enum", subtype: "", label: "Color Mode", description: "Set color mode to use for interpolation", sdna: "sdna:color_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_mode_items", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorRamp", identifier: "total", kind: "int", subtype: "", label: "Total", description: "Total number of elements", sdna: "sdna:tot", range: "0, 31", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_ColorRamp_update\"", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Histogram", identifier: "mode", kind: "enum", subtype: "", label: "Mode", description: "Channels to display in the histogram", sdna: "sdna:mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_mode_items", funcs: "", update: "", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_COLOR)", args: "" },
    PropDef { struct_name: "Histogram", identifier: "show_line", kind: "bool", subtype: "", label: "Show Line", description: "Display lines rather than filled shapes", sdna: "sdna:flag,HISTO_FLAG_LINE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "icon(ICON_GRAPH)", args: "" },
    PropDef { struct_name: "Scopes", identifier: "use_full_resolution", kind: "bool", subtype: "", label: "Full Sample", description: "Sample every pixel of the image", sdna: "sdna_struct:Scopes,sample_full,1", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Scopes_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Scopes", identifier: "accuracy", kind: "float", subtype: "PROP_PERCENTAGE", label: "Accuracy", description: "Proportion of original image source pixel lines to sample", sdna: "sdna_struct:Scopes,accuracy", range: "0.0, 100.0", soft_range: "", default_value: "", step: "", precision: "1", enum_items: "", funcs: "", update: "\"rna_Scopes_update\"", editable: "", struct_type: "", flags: "", args: "PROP_PERCENTAGE" },
    PropDef { struct_name: "Scopes", identifier: "histogram", kind: "pointer", subtype: "", label: "Histogram", description: "Histogram for viewing image statistics", sdna: "sdna_struct:Scopes,hist", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Histogram", flags: "never_null", args: "" },
    PropDef { struct_name: "Scopes", identifier: "waveform_mode", kind: "enum", subtype: "", label: "Waveform Mode", description: "", sdna: "sdna_struct:Scopes,wavefrm_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_wavefrm_mode_items", funcs: "", update: "\"rna_Scopes_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Scopes", identifier: "waveform_alpha", kind: "float", subtype: "PROP_FACTOR", label: "Waveform Opacity", description: "Opacity of the points", sdna: "sdna_struct:Scopes,wavefrm_alpha", range: "0, 1", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "Scopes", identifier: "vectorscope_mode", kind: "enum", subtype: "", label: "Vectorscope Mode", description: "", sdna: "sdna_struct:Scopes,vecscope_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_vecscope_mode_items", funcs: "", update: "\"rna_Scopes_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Scopes", identifier: "vectorscope_alpha", kind: "float", subtype: "PROP_FACTOR", label: "Vectorscope Opacity", description: "Opacity of the points", sdna: "sdna_struct:Scopes,vecscope_alpha", range: "0, 1", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "ColorManagedDisplaySettings", identifier: "display_device", kind: "enum", subtype: "", label: "Display", description: "Display name. For viewing, this is the display device that will be emulated by limiting the gamut and HDR colors. For image and video output, this is the display space used for writing.", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "display_device_items", funcs: "\"rna_ColorManagedDisplaySettings_display_device_get\", \"rna_ColorManagedDisplaySettings_display_device_set\", \"rna_ColorManagedDisplaySettings_display_device_itemf\"", update: "NC_WINDOW, \"rna_ColorManagedDisplaySettings_display_device_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_COLOR_MANAGEMENT)", args: "" },
    PropDef { struct_name: "ColorManagedDisplaySettings", identifier: "emulation", kind: "enum", subtype: "", label: "Display Emulation", description: "Control how images in the chosen display are mapped to the physical display", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "emulation_items", funcs: "", update: "NC_WINDOW, \"rna_ColorManagedDisplaySettings_display_device_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "look", kind: "enum", subtype: "", label: "Look", description: "Additional transform applied before view transform for artistic needs", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "look_items", funcs: "\"rna_ColorManagedViewSettings_look_get\", \"rna_ColorManagedViewSettings_look_set\", \"rna_ColorManagedViewSettings_look_itemf\"", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_COLOR_MANAGEMENT)", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "view_transform", kind: "enum", subtype: "", label: "View", description: "View used when converting image to a display space", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "view_transform_items", funcs: "\"rna_ColorManagedViewSettings_view_transform_get\", \"rna_ColorManagedViewSettings_view_transform_set\", \"rna_ColorManagedViewSettings_view_transform_itemf\"", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_COLOR_MANAGEMENT)", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "exposure", kind: "float", subtype: "PROP_FACTOR", label: "Exposure", description: "Exposure (stops) applied before display transform, multiplying by 2^exposure", sdna: "sdna:exposure", range: "-32.0f, 32.0f", soft_range: "-10.0f, 10.0f", default_value: "0.0f", step: "1", precision: "", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "PROP_FACTOR" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "gamma", kind: "float", subtype: "PROP_FACTOR", label: "Gamma", description: "Additional gamma encoding after display transform, for output with custom gamma", sdna: "sdna:gamma", range: "0.0f, 5.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "PROP_FACTOR" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "curve_mapping", kind: "pointer", subtype: "", label: "Curve", description: "Color curve mapping applied before display transform", sdna: "sdna:curve_mapping", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "use_curve_mapping", kind: "bool", subtype: "", label: "Use Curves", description: "Use RGB curved for pre-display transformation", sdna: "sdna:flag,COLORMANAGE_VIEW_USE_CURVES", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_ColorManagedViewSettings_use_curves_set\"", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "use_white_balance", kind: "bool", subtype: "", label: "Use White Balance", description: "Perform chromatic adaption from a different white point", sdna: "sdna:flag,COLORMANAGE_VIEW_USE_WHITE_BALANCE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "white_balance_temperature", kind: "float", subtype: "PROP_COLOR_TEMPERATURE", label: "Temperature", description: "Color temperature of the scene's white point", sdna: "sdna:temperature", range: "1800.0f, 100000.0f", soft_range: "2000.0f, 11000.0f", default_value: "6500.0f", step: "100", precision: "0", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "PROP_COLOR_TEMPERATURE" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "white_balance_tint", kind: "float", subtype: "PROP_FACTOR", label: "Tint", description: "Color tint of the scene's white point (the default of 10 matches daylight)", sdna: "sdna:tint", range: "-500.0f, 500.0f", soft_range: "-150.0f, 150.0f", default_value: "10.0f", step: "1", precision: "1", enum_items: "", funcs: "", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "PROP_FACTOR" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "white_balance_whitepoint", kind: "float_array", subtype: "PROP_COLOR", label: "White Point", description: "The color which gets mapped to white (automatically converted to/from temperature and tint)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ColorManagedViewSettings_whitepoint_get\", \"rna_ColorManagedViewSettings_whitepoint_set\"", update: "NC_WINDOW, \"rna_ColorManagement_update\"", editable: "", struct_type: "", flags: "editable_func(\"rna_ViewSettings_only_view_look_editable\")", args: "3, PROP_COLOR" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "is_hdr", kind: "bool", subtype: "", label: "Is HDR", description: "The display and view transform supports high dynamic range colors", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ColorManagedViewSettings_is_hdr_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorManagedViewSettings", identifier: "support_emulation", kind: "bool", subtype: "", label: "Support Emulation", description: "The display and view transform supports automatic emulation for another display device, using the display color spaces mechanism in OpenColorIO v2 configurations", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ColorManagedViewSettings_support_emulation_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ColorManagedInputColorspaceSettings", identifier: "name", kind: "enum", subtype: "", label: "Input Color Space", description: "Color space in the image file, to convert to and from when saving and loading the image", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_color_space_convert_default_items", funcs: "\"rna_ColorManagedColorspaceSettings_colorspace_get\", \"rna_ColorManagedColorspaceSettings_colorspace_set\", \"rna_ColorManagedColorspaceSettings_colorspace_itemf\"", update: "NC_WINDOW, \"rna_ColorManagedColorspaceSettings_reload_update\"", editable: "", struct_type: "", flags: "enum_no_context; animatable(false); translation_context(BLT_I18NCONTEXT_COLOR_MANAGEMENT)", args: "" },
    PropDef { struct_name: "ColorManagedInputColorspaceSettings", identifier: "interop_id", kind: "enum", subtype: "", label: "Interop ID", description: "Identifier of the color space that works across OpenColorIO configurations, as defined by the ASWF Color Interop Forum", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_color_space_interop_id_default_items", funcs: "\"rna_ColorManagedColorspaceSettings_interop_id_get\", \"rna_ColorManagedColorspaceSettings_interop_id_set\", \"rna_ColorManagedColorspaceSettings_interop_id_itemf\"", update: "NC_WINDOW, \"rna_ColorManagedColorspaceSettings_reload_update\"", editable: "", struct_type: "", flags: "enum_no_context; animatable(false)", args: "" },
    PropDef { struct_name: "ColorManagedInputColorspaceSettings", identifier: "is_data", kind: "bool", subtype: "", label: "Is Data", description: "Treat image as non-color data without color management, like normal or displacement maps", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ColorManagedColorspaceSettings_is_data_get\", \"rna_ColorManagedColorspaceSettings_is_data_set\"", update: "NC_WINDOW, \"rna_ColorManagedColorspaceSettings_reload_update\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "ColorManagedSequencerColorspaceSettings", identifier: "name", kind: "enum", subtype: "", label: "Color Space", description: "Color space that the sequencer operates in", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_color_space_convert_default_items", funcs: "\"rna_ColorManagedColorspaceSettings_colorspace_get\", \"rna_ColorManagedColorspaceSettings_colorspace_set\", \"rna_ColorManagedColorspaceSettings_colorspace_itemf\"", update: "NC_WINDOW, \"rna_ColorManagedColorspaceSettings_reload_update\"", editable: "", struct_type: "", flags: "enum_no_context; translation_context(BLT_I18NCONTEXT_COLOR_MANAGEMENT)", args: "" },
    PropDef { struct_name: "ColorManagedSequencerColorspaceSettings", identifier: "interop_id", kind: "enum", subtype: "", label: "Interop ID", description: "Identifier of the color space that works across OpenColorIO configurations, as defined by the ASWF Color Interop Forum", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_color_space_interop_id_default_items", funcs: "\"rna_ColorManagedColorspaceSettings_interop_id_get\", \"rna_ColorManagedColorspaceSettings_interop_id_set\", \"rna_ColorManagedColorspaceSettings_interop_id_itemf\"", update: "NC_WINDOW, \"rna_ColorManagedColorspaceSettings_reload_update\"", editable: "", struct_type: "", flags: "enum_no_context; animatable(false)", args: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "CurveMapPoints", identifier: "new", callback: "BKE_curvemap_insert", description: "Add point to CurveMap", flags: "", params: &[
        PropDef { struct_name: "CurveMapPoints", identifier: "position", kind: "float", subtype: "", label: "Position", description: "Position to add point", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveMapPoints", identifier: "value", kind: "float", subtype: "", label: "Value", description: "Value of point", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveMapPoints", identifier: "point", kind: "pointer", subtype: "", label: "", description: "New point", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveMapPoint", flags: "never_null; function_return", args: "" },
    ] },
    FunctionDef { struct_name: "CurveMapPoints", identifier: "remove", callback: "rna_CurveMap_remove_point", description: "Delete point from CurveMap", flags: "use_reports", params: &[
        PropDef { struct_name: "CurveMapPoints", identifier: "point", kind: "pointer", subtype: "", label: "", description: "PointElement to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveMapPoint", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "CurveMapping", identifier: "update", callback: "BKE_curvemapping_changed_all", description: "Update curve mapping after making changes", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "CurveMapping", identifier: "reset_view", callback: "BKE_curvemapping_reset_view", description: "Reset the curve mapping grid to its clipping size", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "CurveMapping", identifier: "initialize", callback: "rna_CurveMap_initialize", description: "Initialize curve", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "CurveMapping", identifier: "evaluate", callback: "rna_CurveMapping_evaluateF", description: "Evaluate curve at given location", flags: "use_reports", params: &[
        PropDef { struct_name: "CurveMapping", identifier: "curve", kind: "pointer", subtype: "", label: "curve", description: "Curve to evaluate", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveMap", flags: "never_null; required", args: "" },
        PropDef { struct_name: "CurveMapping", identifier: "position", kind: "float", subtype: "", label: "Position", description: "Position to evaluate curve at", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveMapping", identifier: "value", kind: "float", subtype: "", label: "Value", description: "Value of curve at given location", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "function_return", args: "" },
    ] },
    FunctionDef { struct_name: "ColorRampElements", identifier: "new", callback: "rna_ColorRampElement_new", description: "Add element to Color Ramp", flags: "use_reports", params: &[
        PropDef { struct_name: "ColorRampElements", identifier: "position", kind: "float", subtype: "", label: "Position", description: "Position to add element", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "ColorRampElements", identifier: "element", kind: "pointer", subtype: "", label: "", description: "New element", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "ColorRampElement", flags: "never_null; function_return", args: "" },
    ] },
    FunctionDef { struct_name: "ColorRampElements", identifier: "remove", callback: "rna_ColorRampElement_remove", description: "Delete element from Color Ramp", flags: "use_reports", params: &[
        PropDef { struct_name: "ColorRampElements", identifier: "element", kind: "pointer", subtype: "", label: "", description: "Element to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "ColorRampElement", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "ColorRamp", identifier: "evaluate", callback: "rna_ColorRamp_eval", description: "Evaluate Color Ramp", flags: "", params: &[
        PropDef { struct_name: "ColorRamp", identifier: "position", kind: "float", subtype: "", label: "Position", description: "Evaluate Color Ramp at position", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "1.0f", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "ColorRamp", identifier: "color", kind: "float_array", subtype: "PROP_COLOR", label: "Color", description: "Color at given position", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "function_output", args: "4, PROP_COLOR" },
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("display_device_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "", kind: "item" },
    ]),
    ("emulation_items", &[
        EnumItem { value: 1, identifier: "OFF", icon: "0", name: "Off", description: "Directly output image as produced by OpenColorIO. This is not correct in general, but may be used when the system configuration and actual display device is known to match the chosen display", kind: "item" },
        EnumItem { value: 0, identifier: "AUTO", icon: "0", name: "Automatic", description: "Display images consistent with most other applications, to preview images and video for export. A best effort is made to emulate the chosen display on the actual display device.", kind: "item" },
    ]),
    ("look_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Do not modify image in an artistic manner", kind: "item" },
    ]),
    ("prop_extend_items", &[
        EnumItem { value: 0, identifier: "HORIZONTAL", icon: "0", name: "Horizontal", description: "", kind: "item" },
        EnumItem { value: 16, identifier: "EXTRAPOLATED", icon: "0", name: "Extrapolated", description: "", kind: "item" },
    ]),
    ("prop_handle_type_items", &[
        EnumItem { value: 0, identifier: "AUTO", icon: "0", name: "Auto Handle", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "AUTO_CLAMPED", icon: "0", name: "Auto-Clamped Handle", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "VECTOR", icon: "0", name: "Vector Handle", description: "", kind: "item" },
    ]),
    ("prop_hsv_items", &[
        EnumItem { value: 0, identifier: "NEAR", icon: "0", name: "Near", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "FAR", icon: "0", name: "Far", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "CW", icon: "0", name: "Clockwise", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "CCW", icon: "0", name: "Counter-Clockwise", description: "", kind: "item" },
    ]),
    ("prop_interpolation_items", &[
        EnumItem { value: 1, identifier: "EASE", icon: "0", name: "Ease", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "CARDINAL", icon: "0", name: "Cardinal", description: "", kind: "item" },
        EnumItem { value: 0, identifier: "LINEAR", icon: "0", name: "Linear", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "B_SPLINE", icon: "0", name: "B-Spline", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "CONSTANT", icon: "0", name: "Constant", description: "", kind: "item" },
    ]),
    ("prop_mode_items", &[
        EnumItem { value: 0, identifier: "LUMA", icon: "0", name: "Luma", description: "Luma", kind: "item" },
        EnumItem { value: 1, identifier: "RGB", icon: "0", name: "RGB", description: "Red Green Blue", kind: "item" },
        EnumItem { value: 2, identifier: "R", icon: "0", name: "R", description: "Red", kind: "item" },
        EnumItem { value: 3, identifier: "G", icon: "0", name: "G", description: "Green", kind: "item" },
        EnumItem { value: 4, identifier: "B", icon: "0", name: "B", description: "Blue", kind: "item" },
        EnumItem { value: 5, identifier: "A", icon: "0", name: "A", description: "Alpha", kind: "item" },
    ]),
    ("prop_vecscope_mode_items", &[
        EnumItem { value: 1, identifier: "LUMA", icon: "ICON_COLOR", name: "Luma", description: "", kind: "item" },
        EnumItem { value: 0, identifier: "RGB", icon: "ICON_COLOR", name: "Red Green Blue", description: "", kind: "item" },
    ]),
    ("prop_wavefrm_mode_items", &[
        EnumItem { value: 0, identifier: "LUMA", icon: "ICON_COLOR", name: "Luma", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "PARADE", icon: "ICON_COLOR", name: "Parade", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "YCBCR601", icon: "ICON_COLOR", name: "YCbCr (ITU 601)", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "YCBCR709", icon: "ICON_COLOR", name: "YCbCr (ITU 709)", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "YCBCRJPG", icon: "ICON_COLOR", name: "YCbCr (JPEG)", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "RGB", icon: "ICON_COLOR", name: "Red Green Blue", description: "", kind: "item" },
    ]),
    ("rna_enum_color_space_convert_default_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Do not perform any color transform on load, treat colors as in scene linear space already", kind: "item" },
    ]),
    ("rna_enum_color_space_interop_id_default_items", &[
        EnumItem { value: -1, identifier: "NONE", icon: "0", name: "None", description: "The color space has no interop ID", kind: "item" },
    ]),
    ("tone_items", &[
        EnumItem { value: 0, identifier: "STANDARD", icon: "0", name: "Standard", description: "Combined curve is applied to each channel individually, which may result in a change of hue", kind: "item" },
        EnumItem { value: 2, identifier: "FILMLIKE", icon: "0", name: "Filmlike", description: "Keeps the hue constant", kind: "item" },
    ]),
    ("view_transform_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Do not perform any color transform on display, use old non-color managed technique for display", kind: "item" },
    ]),
];
