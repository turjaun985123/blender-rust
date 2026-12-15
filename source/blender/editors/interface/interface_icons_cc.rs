//! Icon registry and drawing dispatch: internal SVG/vector/event
//! icons, preview (ID) icons, buffer/studiolight icons, SVG theme
//! recoloring, and the icon-from-{event,keymap,ID,object,library,RNA}
//! lookup tables.
//!
//! Icon ids are symbolic names here (`"ICON_..."`) because the numeric
//! ids are generated from `UI_icons.hh` in another file; the category
//! table that upstream builds from that header is represented by
//! [`IconCategory`] classification inputs. GPU/BLF drawing, preview
//! rendering jobs and theme lookup are recorded as actions; registry,
//! cropping, geometry, alpha/outline computation, SVG string surgery
//! and all lookup logic are computed for real.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_icons.cc";
pub const ORIGINAL_LINES: u32 = 2395;
pub const STATUS: &str = "written-partial: GPU/BLF drawing, preview render jobs, theme colors and numeric ICON_* ids (UI_icons.hh) recorded/symbolic";

pub const ICON_DEFAULT_WIDTH: i32 = 16;
pub const ICON_DEFAULT_HEIGHT: i32 = 16;
pub const PREVIEW_DEFAULT_HEIGHT: i32 = 128;
pub const ICON_RENDER_DEFAULT_HEIGHT: i32 = 32;
pub const PREVIEW_RENDER_DEFAULT_HEIGHT: i32 = 128;
pub const STUDIOLIGHT_ICON_SIZE: i32 = 96;
pub const ICON_INDIRECT_DATA_ALPHA: f32 = 0.6;
pub const ICON_NONE: &str = "ICON_NONE";
pub const ICON_NOT_FOUND: &str = "ICON_NOT_FOUND";

/// `ICON_TYPE_*` draw-info kinds, in upstream numeric order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconType {
    Preview = 0,
    SvgColor = 1,
    SvgMono = 2,
    Buffer = 3,
    ImBuf = 4,
    Vector = 5,
    Geom = 6,
    Event = 7,
    GpLayer = 8,
    Blank = 9,
}

/// Category macros of `UI_icons.hh` as used by the `icontypes` table:
/// each maps to a draw type plus a theme color role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconCategory {
    Plain,
    Color,
    Scene,
    Collection,
    Object,
    ObjectData,
    Modifier,
    Shading,
    Folder,
    Fund,
    Vector,
    Blank,
}

impl IconCategory {
    /// The `icontypes[]` entry for this category.
    pub fn icon_type(self) -> (IconType, Option<&'static str>) {
        use IconCategory as C;
        match self {
            C::Plain => (IconType::SvgMono, None),
            C::Color => (IconType::SvgColor, None),
            C::Scene => (IconType::SvgMono, Some("TH_ICON_SCENE")),
            C::Collection => (IconType::SvgMono, Some("TH_ICON_COLLECTION")),
            C::Object => (IconType::SvgMono, Some("TH_ICON_OBJECT")),
            C::ObjectData => (IconType::SvgMono, Some("TH_ICON_OBJECT_DATA")),
            C::Modifier => (IconType::SvgMono, Some("TH_ICON_MODIFIER")),
            C::Shading => (IconType::SvgMono, Some("TH_ICON_SHADING")),
            C::Folder => (IconType::SvgMono, Some("TH_ICON_FOLDER")),
            C::Fund => (IconType::SvgMono, Some("TH_ICON_FUND")),
            C::Vector => (IconType::Vector, None),
            C::Blank => (IconType::Blank, None),
        }
    }
}

/// `IconImage`: square RGBA buffer plus optional datatoc source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IconImage {
    pub w: i32,
    pub h: i32,
    pub rect: Option<Vec<u8>>,
    pub datatoc_size: i32,
}

/// Crop/copy the square `size`x`size` RGBA region at (`xofs`,`yofs`)
/// out of a source image, as `def_internal_icon` does for buffers.
/// Upstream assumes square source rows of `src_w` pixels.
pub fn crop_icon_buffer(
    src: &[u8],
    src_w: i32,
    src_h: i32,
    xofs: i32,
    yofs: i32,
    size: i32,
) -> Vec<u8> {
    if size <= 0 {
        return Vec::new();
    }
    if size == src_w && size == src_h && xofs == 0 && yofs == 0 {
        return src[..(size * size * 4) as usize].to_vec();
    }
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let src_row = ((y + yofs) * src_w + xofs) as usize * 4;
        let dst_row = (y * size) as usize * 4;
        let len = (size * 4) as usize;
        if src_row + len <= src.len() {
            out[dst_row..dst_row + len].copy_from_slice(&src[src_row..src_row + len]);
        }
    }
    out
}

/// Vector-draw routines registered by `init_internal_icons`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VectorIcon {
    RgbRed,
    RgbGreen,
    RgbBlue,
    RgbText,
    KeyTypeKeyframe,
    KeyTypeBreakdown,
    KeyTypeExtreme,
    KeyTypeJitter,
    KeyTypeMovingHold,
    KeyTypeGenerated,
    HandleFree,
    HandleAligned,
    HandleVector,
    HandleAuto,
    HandleAutoClamp,
    /// Colorset 1..=20 (theme index = value - 1).
    Colorset(u8),
    /// Strip color 1..=9.
    StripColor(u8),
    LibraryDataIndirect,
    LibraryDataOverrideNoneditable,
    PackageIndirect,
    /// Layer-group color 1..=8.
    LayerGroupColor(u8),
    /// Node socket by datatype name (`SOCK_*`).
    NodeSocket(&'static str),
}

/// The vector icons `init_internal_icons` registers, by icon name.
pub fn internal_vector_icons() -> Vec<(&'static str, VectorIcon)> {
    let mut out = vec![
        ("ICON_RGB_RED", VectorIcon::RgbRed),
        ("ICON_RGB_GREEN", VectorIcon::RgbGreen),
        ("ICON_RGB_BLUE", VectorIcon::RgbBlue),
        ("ICON_KEYTYPE_KEYFRAME_VEC", VectorIcon::KeyTypeKeyframe),
        ("ICON_KEYTYPE_BREAKDOWN_VEC", VectorIcon::KeyTypeBreakdown),
        ("ICON_KEYTYPE_EXTREME_VEC", VectorIcon::KeyTypeExtreme),
        ("ICON_KEYTYPE_JITTER_VEC", VectorIcon::KeyTypeJitter),
        ("ICON_KEYTYPE_MOVING_HOLD_VEC", VectorIcon::KeyTypeMovingHold),
        ("ICON_KEYTYPE_GENERATED_VEC", VectorIcon::KeyTypeGenerated),
        ("ICON_HANDLETYPE_FREE_VEC", VectorIcon::HandleFree),
        ("ICON_HANDLETYPE_ALIGNED_VEC", VectorIcon::HandleAligned),
        ("ICON_HANDLETYPE_VECTOR_VEC", VectorIcon::HandleVector),
        ("ICON_HANDLETYPE_AUTO_VEC", VectorIcon::HandleAuto),
        ("ICON_HANDLETYPE_AUTO_CLAMP_VEC", VectorIcon::HandleAutoClamp),
        ("ICON_LIBRARY_DATA_INDIRECT", VectorIcon::LibraryDataIndirect),
        (
            "ICON_LIBRARY_DATA_OVERRIDE_NONEDITABLE",
            VectorIcon::LibraryDataOverrideNoneditable,
        ),
        ("ICON_PACKAGE_INDIRECT", VectorIcon::PackageIndirect),
    ];
    const COLORSETS: [&str; 20] = [
        "ICON_COLORSET_01_VEC", "ICON_COLORSET_02_VEC", "ICON_COLORSET_03_VEC",
        "ICON_COLORSET_04_VEC", "ICON_COLORSET_05_VEC", "ICON_COLORSET_06_VEC",
        "ICON_COLORSET_07_VEC", "ICON_COLORSET_08_VEC", "ICON_COLORSET_09_VEC",
        "ICON_COLORSET_10_VEC", "ICON_COLORSET_11_VEC", "ICON_COLORSET_12_VEC",
        "ICON_COLORSET_13_VEC", "ICON_COLORSET_14_VEC", "ICON_COLORSET_15_VEC",
        "ICON_COLORSET_16_VEC", "ICON_COLORSET_17_VEC", "ICON_COLORSET_18_VEC",
        "ICON_COLORSET_19_VEC", "ICON_COLORSET_20_VEC",
    ];
    for (i, name) in COLORSETS.iter().enumerate() {
        out.push((name, VectorIcon::Colorset(i as u8 + 1)));
    }
    const STRIPS: [&str; 9] = [
        "ICON_STRIP_COLOR_01", "ICON_STRIP_COLOR_02", "ICON_STRIP_COLOR_03",
        "ICON_STRIP_COLOR_04", "ICON_STRIP_COLOR_05", "ICON_STRIP_COLOR_06",
        "ICON_STRIP_COLOR_07", "ICON_STRIP_COLOR_08", "ICON_STRIP_COLOR_09",
    ];
    for (i, name) in STRIPS.iter().enumerate() {
        out.push((name, VectorIcon::StripColor(i as u8 + 1)));
    }
    const LAYERS: [&str; 8] = [
        "ICON_LAYERGROUP_COLOR_01", "ICON_LAYERGROUP_COLOR_02",
        "ICON_LAYERGROUP_COLOR_03", "ICON_LAYERGROUP_COLOR_04",
        "ICON_LAYERGROUP_COLOR_05", "ICON_LAYERGROUP_COLOR_06",
        "ICON_LAYERGROUP_COLOR_07", "ICON_LAYERGROUP_COLOR_08",
    ];
    for (i, name) in LAYERS.iter().enumerate() {
        out.push((name, VectorIcon::LayerGroupColor(i as u8 + 1)));
    }
    const SOCKETS: [(&str, &str); 24] = [
        ("ICON_NODE_SOCKET_FLOAT", "SOCK_FLOAT"),
        ("ICON_NODE_SOCKET_VECTOR", "SOCK_VECTOR"),
        ("ICON_NODE_SOCKET_RGBA", "SOCK_RGBA"),
        ("ICON_NODE_SOCKET_SHADER", "SOCK_SHADER"),
        ("ICON_NODE_SOCKET_BOOLEAN", "SOCK_BOOLEAN"),
        ("ICON_NODE_SOCKET_INT", "SOCK_INT"),
        ("ICON_NODE_SOCKET_STRING", "SOCK_STRING"),
        ("ICON_NODE_SOCKET_OBJECT", "SOCK_OBJECT"),
        ("ICON_NODE_SOCKET_IMAGE", "SOCK_IMAGE"),
        ("ICON_NODE_SOCKET_GEOMETRY", "SOCK_GEOMETRY"),
        ("ICON_NODE_SOCKET_COLLECTION", "SOCK_COLLECTION"),
        ("ICON_NODE_SOCKET_TEXTURE", "SOCK_TEXTURE"),
        ("ICON_NODE_SOCKET_MATERIAL", "SOCK_MATERIAL"),
        ("ICON_NODE_SOCKET_ROTATION", "SOCK_ROTATION"),
        ("ICON_NODE_SOCKET_MENU", "SOCK_MENU"),
        ("ICON_NODE_SOCKET_MATRIX", "SOCK_MATRIX"),
        ("ICON_NODE_SOCKET_BUNDLE", "SOCK_BUNDLE"),
        ("ICON_NODE_SOCKET_CLOSURE", "SOCK_CLOSURE"),
        ("ICON_NODE_SOCKET_FONT", "SOCK_FONT"),
        ("ICON_NODE_SOCKET_SCENE", "SOCK_SCENE"),
        ("ICON_NODE_SOCKET_TEXT", "SOCK_TEXT_ID"),
        ("ICON_NODE_SOCKET_MASK", "SOCK_MASK"),
        ("ICON_NODE_SOCKET_SOUND", "SOCK_SOUND"),
        ("ICON_NODE_SOCKET_INT_VECTOR", "SOCK_INT_VECTOR"),
    ];
    // NOTE: upstream also registers ICON_NODE_SOCKET_DYNAMIC/SOCK_DYNAMIC.
    for (name, sock) in SOCKETS {
        out.push((name, VectorIcon::NodeSocket(sock)));
    }
    out.push(("ICON_NODE_SOCKET_DYNAMIC", VectorIcon::NodeSocket("SOCK_DYNAMIC")));
    out
}

/// `DrawInfo` union, as an enum.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawInfo {
    Preview,
    SvgColor,
    SvgMono { theme_color: Option<&'static str> },
    Buffer { image: Option<IconImage> },
    ImBuf,
    Vector { func: VectorIcon },
    Geom { image_cache: Option<(i32, i32)>, inverted: bool },
    Event { event_type: &'static str, event_value: &'static str, icon: &'static str },
    GpLayer,
    Blank,
}

impl DrawInfo {
    pub fn icon_type(&self) -> IconType {
        match self {
            DrawInfo::Preview => IconType::Preview,
            DrawInfo::SvgColor => IconType::SvgColor,
            DrawInfo::SvgMono { .. } => IconType::SvgMono,
            DrawInfo::Buffer { .. } => IconType::Buffer,
            DrawInfo::ImBuf => IconType::ImBuf,
            DrawInfo::Vector { .. } => IconType::Vector,
            DrawInfo::Geom { .. } => IconType::Geom,
            DrawInfo::Event { .. } => IconType::Event,
            DrawInfo::GpLayer => IconType::GpLayer,
            DrawInfo::Blank => IconType::Blank,
        }
    }
}

/// `Icon.obj_type` (`ICON_DATA_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconDataType {
    #[default]
    None,
    Id,
    Preview,
    ImBuf,
    Geom,
    StudioLight,
    GpLayer,
}

/// One registered icon (stand-in for `Icon`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Icon {
    pub obj_type: IconDataType,
    /// Non-zero when `obj` is an ID (`icon->id_type`).
    pub id_type: i32,
    pub drawinfo: Option<DrawInfo>,
    /// Grease-pencil layer color for `ICON_TYPE_GPLAYER`.
    pub gplayer_color: [f32; 3],
}

/// The global icon registry (`BKE_icon_set`/`BKE_icon_get` stand-in).
#[derive(Clone, Debug, Default)]
pub struct IconRegistry {
    icons: BTreeMap<&'static str, Icon>,
    /// `g_di_event_list`: event icons in registration order; lookup
    /// walks it newest-first upstream (list head), order is irrelevant
    /// here because event types are unique in the table.
    event_icons: Vec<(&'static str, &'static str)>,
}

impl IconRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, icon_id: &str) -> Option<&Icon> {
        self.icons.get(icon_id)
    }

    pub fn len(&self) -> usize {
        self.icons.len()
    }

    pub fn is_empty(&self) -> bool {
        self.icons.is_empty()
    }

    /// `def_internal_icon`.
    pub fn def_internal_icon(
        &mut self,
        icon_id: &'static str,
        drawinfo: DrawInfo,
    ) -> &mut Icon {
        self.icons.entry(icon_id).or_insert_with(|| Icon {
            obj_type: IconDataType::None,
            id_type: 0,
            drawinfo: Some(drawinfo),
            gplayer_color: [0.0; 3],
        })
    }

    /// Buffer variant of `def_internal_icon` with source cropping.
    pub fn def_internal_buffer_icon(
        &mut self,
        icon_id: &'static str,
        src: Option<(&[u8], i32, i32)>,
        xofs: i32,
        yofs: i32,
        size: i32,
    ) {
        let image = IconImage {
            w: size,
            h: size,
            rect: src.map(|(data, w, h)| crop_icon_buffer(data, w, h, xofs, yofs, size)),
            datatoc_size: 0,
        };
        self.def_internal_icon(icon_id, DrawInfo::Buffer { image: Some(image) });
    }

    /// `def_internal_vicon`.
    pub fn def_internal_vicon(&mut self, icon_id: &'static str, func: VectorIcon) {
        self.def_internal_icon(icon_id, DrawInfo::Vector { func });
    }

    /// `init_internal_icons`: SVG icons from the category table
    /// (only mono/color entries are defined), then vector icons.
    pub fn init_internal_icons(&mut self, svg_icons: &[(&'static str, IconCategory)]) {
        for (name, category) in svg_icons {
            let (ty, theme_color) = category.icon_type();
            match ty {
                IconType::SvgMono => {
                    self.def_internal_icon(name, DrawInfo::SvgMono { theme_color });
                }
                IconType::SvgColor => {
                    self.def_internal_icon(name, DrawInfo::SvgColor);
                }
                _ => continue,
            }
        }
        for (name, func) in internal_vector_icons() {
            self.def_internal_vicon(name, func);
        }
    }

    /// `init_event_icons`.
    pub fn init_event_icons(&mut self) {
        for (icon, event_type) in EVENT_ICONS {
            self.def_internal_icon(
                icon,
                DrawInfo::Event { event_type, event_value: "KM_ANY", icon },
            );
            self.event_icons.push((event_type, icon));
        }
    }

    /// `icons_init` (non-headless).
    pub fn icons_init(&mut self, svg_icons: &[(&'static str, IconCategory)]) {
        self.init_internal_icons(svg_icons);
        self.init_event_icons();
    }

    /// `icons_free` / `icons_free_drawinfo`: dropping the registry
    /// frees buffers and geom caches with it.
    pub fn icons_free(&mut self) {
        self.icons.clear();
        self.event_icons.clear();
    }

    /// `icon_create_drawinfo` from `icon->obj_type`.
    pub fn create_drawinfo(obj_type: IconDataType) -> Option<DrawInfo> {
        match obj_type {
            IconDataType::Id | IconDataType::Preview => Some(DrawInfo::Preview),
            IconDataType::ImBuf => Some(DrawInfo::ImBuf),
            IconDataType::Geom => {
                Some(DrawInfo::Geom { image_cache: None, inverted: false })
            }
            IconDataType::StudioLight => Some(DrawInfo::Buffer { image: None }),
            IconDataType::GpLayer => Some(DrawInfo::GpLayer),
            IconDataType::None => None,
        }
    }

    /// `icon_ensure_drawinfo`.
    pub fn ensure_drawinfo(&mut self, icon_id: &str) -> Option<&DrawInfo> {
        let icon = self.icons.get_mut(icon_id)?;
        if icon.drawinfo.is_none() {
            icon.drawinfo = Self::create_drawinfo(icon.obj_type);
        }
        icon.drawinfo.as_ref()
    }

    /// `icon_get_theme_color`: theme role to resolve, if any.
    pub fn icon_theme_color_role(&mut self, icon_id: &str) -> Option<Option<&'static str>> {
        match self.ensure_drawinfo(icon_id)? {
            DrawInfo::SvgMono { theme_color } => Some(*theme_color),
            _ => Some(None),
        }
    }

    /// `icon_from_event_type`.
    pub fn icon_from_event_type(&self, event_type: &str, event_value: &str) -> &'static str {
        let event_type = match event_type {
            "EVT_RIGHTSHIFTKEY" => "EVT_LEFTSHIFTKEY",
            "EVT_RIGHTCTRLKEY" => "EVT_LEFTCTRLKEY",
            "EVT_RIGHTALTKEY" => "EVT_LEFTALTKEY",
            other => other,
        };
        for (ty, icon) in &self.event_icons {
            if *ty == event_type {
                return icon;
            }
        }
        match event_type {
            "LEFTMOUSE" => match event_value {
                "KM_DBL_CLICK" => "ICON_MOUSE_LMB_2X",
                "KM_PRESS_DRAG" => "ICON_MOUSE_LMB_DRAG",
                _ => "ICON_MOUSE_LMB",
            },
            "MIDDLEMOUSE" => {
                if event_value == "KM_PRESS_DRAG" {
                    "ICON_MOUSE_MMB_DRAG"
                } else {
                    "ICON_MOUSE_MMB"
                }
            }
            // Upstream returns the MMB drag icon for RMB drag too.
            "RIGHTMOUSE" => {
                if event_value == "KM_PRESS_DRAG" {
                    "ICON_MOUSE_MMB_DRAG"
                } else {
                    "ICON_MOUSE_RMB"
                }
            }
            _ => ICON_NONE,
        }
    }
}

/// Keymap modifier state (`KM_*` for kmi modifier fields).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModState {
    #[default]
    Nothing,
    Any,
    Held,
    Other,
}

/// `wmKeyMapItem` stand-in for `icon_from_keymap_item`.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyMapItem {
    pub event_type: &'static str,
    pub event_value: &'static str,
    pub ctrl: ModState,
    pub alt: ModState,
    pub shift: ModState,
    pub oskey: ModState,
    pub hyper: ModState,
}

/// `icon_from_keymap_item`: modifier icons in ctrl/alt/shift/os/hyper
/// order (hyper counts unless nothing/any), plus the event icon.
pub fn icon_from_keymap_item(
    registry: &IconRegistry,
    kmi: &KeyMapItem,
) -> (&'static str, Vec<&'static str>) {
    let mut mods = Vec::new();
    if kmi.ctrl == ModState::Held {
        mods.push("ICON_EVENT_CTRL");
    }
    if kmi.alt == ModState::Held {
        mods.push("ICON_EVENT_ALT");
    }
    if kmi.shift == ModState::Held {
        mods.push("ICON_EVENT_SHIFT");
    }
    if kmi.oskey == ModState::Held {
        mods.push("ICON_EVENT_OS");
    }
    if !matches!(kmi.hyper, ModState::Nothing | ModState::Any) {
        mods.push("ICON_EVENT_HYPER");
    }
    (registry.icon_from_event_type(kmi.event_type, kmi.event_value), mods)
}

/// `eIconSizes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconSize {
    Icon = 0,
    Preview = 1,
}

impl IconSize {
    pub const NUM: usize = 2;
    pub fn index(self) -> usize {
        self as usize
    }
}

/// `icon_preview_to_render_size`.
pub fn icon_preview_to_render_size(size: IconSize) -> i32 {
    match size {
        IconSize::Icon => ICON_RENDER_DEFAULT_HEIGHT,
        IconSize::Preview => PREVIEW_RENDER_DEFAULT_HEIGHT,
    }
}

/// `get_draw_size`.
pub fn icon_draw_size_for(size: IconSize) -> i32 {
    match size {
        IconSize::Icon => ICON_DEFAULT_HEIGHT,
        IconSize::Preview => PREVIEW_DEFAULT_HEIGHT,
    }
}

/// Preview image stand-in (`PreviewImage` rect/flag arrays).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewImage {
    pub w: [i32; IconSize::NUM],
    pub h: [i32; IconSize::NUM],
    pub has_rect: [bool; IconSize::NUM],
    pub changed: [bool; IconSize::NUM],
    pub user_edited: [bool; IconSize::NUM],
    pub invalid: [bool; IconSize::NUM],
    pub rendering: [bool; IconSize::NUM],
    pub finished: [bool; IconSize::NUM],
    pub has_deferred_data: bool,
}

/// `icon_create_rect`: allocate the render-size rect unless the
/// preview uses its own image size. Returns true when allocated.
pub fn icon_create_rect(prv: &mut PreviewImage, size: IconSize, use_image_size: bool) -> bool {
    let i = size.index();
    if prv.has_rect[i] {
        return false;
    }
    prv.changed[i] = true;
    if !use_image_size {
        let render_size = icon_preview_to_render_size(size);
        prv.w[i] = render_size;
        prv.h[i] = render_size;
        prv.has_rect[i] = true;
        return true;
    }
    false
}

/// What `icon_set_image` decided to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewRenderAction {
    None,
    Job { delay: bool },
    Immediate,
}

/// `icon_set_image` decision logic (render itself is an action).
pub fn icon_set_image_decision(
    prv: &mut PreviewImage,
    size: IconSize,
    use_job: bool,
    id_supports_jobs: bool,
    id_render_supported: bool,
    use_image_size: bool,
) -> PreviewRenderAction {
    let i = size.index();
    if prv.user_edited[i] {
        return PreviewRenderAction::None;
    }
    if !prv.has_deferred_data && !id_render_supported {
        return PreviewRenderAction::None;
    }
    let delay = prv.has_rect[i];
    icon_create_rect(prv, size, use_image_size);
    if use_job && id_supports_jobs {
        PreviewRenderAction::Job { delay }
    } else {
        PreviewRenderAction::Immediate
    }
}

/// `id_preview_image_render_size` gate: render when changed, or when
/// there is no rect and the preview is not invalid; clears changed.
pub fn preview_needs_render(prv: &mut PreviewImage, size: IconSize) -> bool {
    let i = size.index();
    let needs = prv.changed[i] || (!prv.has_rect[i] && !prv.invalid[i]);
    if needs {
        prv.changed[i] = false;
    }
    needs
}

/// `icon_is_preview_deferred_loading`.
pub fn icon_is_preview_deferred_loading(
    icon: Option<&Icon>,
    prv: Option<&PreviewImage>,
    big: bool,
) -> bool {
    let Some(icon) = icon else { return false };
    if !matches!(icon.drawinfo, Some(DrawInfo::Preview)) {
        return false;
    }
    match prv {
        Some(prv) => {
            let size = if big { IconSize::Preview } else { IconSize::Icon };
            !prv.finished[size.index()]
        }
        None => false,
    }
}

/// What `icon_ensure_deferred` decided to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeferredAction {
    None,
    Preview { size: IconSize, use_jobs: bool },
    StudioLightJob,
}

/// `icon_ensure_deferred` decision logic.
pub fn icon_ensure_deferred_decision(
    icon: &mut Icon,
    id_is_screen: bool,
    has_preview: bool,
    preview_has_deferred_data: bool,
    big: bool,
) -> DeferredAction {
    if icon.drawinfo.is_none() {
        icon.drawinfo = IconRegistry::create_drawinfo(icon.obj_type);
    }
    match &mut icon.drawinfo {
        Some(DrawInfo::Preview) => {
            if !has_preview {
                return DeferredAction::None;
            }
            // Jobs crash for screen previews (off-screen rendering).
            let use_jobs = icon.id_type == 0 || !id_is_screen;
            if icon.id_type != 0 || preview_has_deferred_data {
                DeferredAction::Preview {
                    size: if big { IconSize::Preview } else { IconSize::Icon },
                    use_jobs,
                }
            } else {
                DeferredAction::None
            }
        }
        Some(DrawInfo::Buffer { image }) => {
            if icon.obj_type == IconDataType::StudioLight && image.is_none() {
                *image = Some(IconImage {
                    w: STUDIOLIGHT_ICON_SIZE,
                    h: STUDIOLIGHT_ICON_SIZE,
                    rect: Some(vec![
                        0;
                        (STUDIOLIGHT_ICON_SIZE * STUDIOLIGHT_ICON_SIZE * 4)
                            as usize
                    ]),
                    datatoc_size: 0,
                });
                DeferredAction::StudioLightJob
            } else {
                DeferredAction::None
            }
        }
        _ => DeferredAction::None,
    }
}

/// StudioLight icon ids for `studiolight_free_function`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StudioLightIcons {
    pub radiance: i32,
    pub irradiance: i32,
    pub matcap: i32,
    pub matcap_flipped: i32,
}

/// Icon ids whose preview jobs must be killed when the studiolight
/// is freed (non-zero ids, in upstream order).
pub fn studiolight_kill_icon_ids(sl: &StudioLightIcons) -> Vec<i32> {
    [sl.radiance, sl.irradiance, sl.matcap, sl.matcap_flipped]
        .into_iter()
        .filter(|id| *id != 0)
        .collect()
}

/// Recorded draw call from `icon_draw_size` and the vector routines.
#[derive(Clone, Debug, PartialEq)]
pub enum IconDrawAction {
    /// Premultiplied-alpha image rect (`icon_draw_rect`).
    ImageRect {
        x: i32,
        y: i32,
        draw_w: i32,
        draw_h: i32,
        rect_w: i32,
        rect_h: i32,
        scale_x: f32,
        scale_y: f32,
        alpha: f32,
        desaturate: f32,
    },
    /// SVG icon via BLF; `multicolor` selects the recolor callback.
    Svg {
        icon: &'static str,
        x: f32,
        y: f32,
        size: f32,
        alpha: f32,
        outline_intensity: f32,
        multicolor: bool,
        mono_rgba: Option<[u8; 4]>,
        error_color: bool,
    },
    /// Vector icon routine invocation.
    Vector { func: VectorIcon, x: f32, y: f32, w: f32, h: f32, alpha: f32 },
    /// Event (key-cap) icon, drawn by the event-icon renderer.
    Event { icon: &'static str, x: f32, y: f32, w: i32, h: i32, aspect: f32, alpha: f32, inverted: bool },
    /// Solid color rect (colorset band / gplayer).
    ColorRect { x: f32, y: f32, w: f32, h: f32, color: [f32; 4] },
    /// Roundbox swatch (`vicon_rgb_color_draw`).
    RoundBox { x: f32, y: f32, w: f32, h: f32, color: [f32; 4], bg_alpha: f32 },
    /// Node socket circle.
    NodeSocket { socket_type: &'static str, center: [f32; 2], radius: f32 },
    /// Delegated `icon_draw_ex` (strip/layergroup/indirect icons).
    NestedIcon {
        icon: &'static str,
        x: f32,
        y: f32,
        aspect: f32,
        alpha: f32,
        mono_rgba: Option<[u8; 4]>,
        mono_border: bool,
    },
    /// Keyframe-shape vector icon (keytype/handletype).
    KeyframeShape { keytype: &'static str, handle: &'static str, x: f32, y: f32, w: f32, h: f32, alpha: f32 },
    /// Text overlay count on an SVG icon.
    TextOverlay { text: String, x: f32, y: f32, zoom_factor: f32, light_text: bool },
}

/// `icon_draw_rect` geometry: aspect-preserved, centered placement.
/// Returns `None` for the invalid-size sanity check.
pub fn icon_draw_rect_geometry(
    x: f32,
    y: f32,
    w: i32,
    h: i32,
    rw: i32,
    rh: i32,
    alpha: f32,
    desaturate: f32,
) -> Option<IconDrawAction> {
    if w <= 0 || h <= 0 || w > 2000 || h > 2000 {
        return None;
    }
    let mut draw_w = w;
    let mut draw_h = h;
    let mut draw_x = x as i32;
    let mut draw_y = y.round() as i32;
    let mut scale_x = 1.0f32;
    let mut scale_y = 1.0f32;
    if rw != w || rh != h {
        if rw > rh {
            draw_w = w;
            draw_h = ((rh as f32 / rw as f32) * w as f32) as i32;
            draw_y += (h - draw_h) / 2;
        } else if rw < rh {
            draw_w = ((rw as f32 / rh as f32) * h as f32) as i32;
            draw_h = h;
            draw_x += (w - draw_w) / 2;
        }
        scale_x = draw_w as f32 / rw as f32;
        scale_y = draw_h as f32 / rh as f32;
    }
    Some(IconDrawAction::ImageRect {
        x: draw_x,
        y: draw_y,
        draw_w,
        draw_h,
        rect_w: rw,
        rect_h: rh,
        scale_x,
        scale_y,
        alpha,
        desaturate,
    })
}

/// Inputs `icon_draw_size` reads from theme/icon state.
#[derive(Clone, Copy, Debug)]
pub struct IconDrawParams {
    pub x: f32,
    pub y: f32,
    pub aspect: f32,
    pub alpha: f32,
    pub size: IconSize,
    pub draw_size: i32,
    pub desaturate: f32,
    pub mono_rgba: Option<[u8; 4]>,
    pub mono_border: bool,
    pub inverted: bool,
    /// `btheme->tui.icon_alpha`.
    pub theme_icon_alpha: f32,
    /// `btheme->tui.icon_border_intensity`.
    pub theme_border_intensity: f32,
    /// Toolbar inner grayscale > 128 (geom inversion test).
    pub light_theme: bool,
    pub overlay_text: Option<String>,
    pub overlay_color: [u8; 4],
    pub overlay_text_grayscale: u8,
    /// Preview rect availability per size (preview icons).
    pub preview: Option<PreviewImage>,
    /// Source image size for imbuf/buffer icons.
    pub image_size: Option<(i32, i32)>,
}

impl Default for IconDrawParams {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            aspect: 1.0,
            alpha: 1.0,
            size: IconSize::Icon,
            draw_size: ICON_DEFAULT_HEIGHT,
            desaturate: 0.0,
            mono_rgba: None,
            mono_border: false,
            inverted: false,
            theme_icon_alpha: 1.0,
            theme_border_intensity: 0.0,
            light_theme: false,
            overlay_text: None,
            overlay_color: [0; 4],
            overlay_text_grayscale: 0,
            preview: None,
            image_size: None,
        }
    }
}

/// `icon_draw_size` dispatch. Unknown ids fall back to
/// `ICON_NOT_FOUND` (error color); `ICON_NONE` draws nothing.
/// Mutates geom cache state like upstream.
pub fn icon_draw_size(
    registry: &mut IconRegistry,
    icon_id: &'static str,
    params: &IconDrawParams,
) -> Vec<IconDrawAction> {
    if icon_id == ICON_NONE {
        return Vec::new();
    }
    let (icon_id, error_color) = if registry.get(icon_id).is_none() {
        (ICON_NOT_FOUND, true)
    } else {
        (icon_id, false)
    };
    let Some(icon) = registry.icons.get_mut(icon_id) else {
        return Vec::new();
    };
    let mut alpha = params.alpha;
    if icon.obj_type != IconDataType::StudioLight {
        alpha *= params.theme_icon_alpha;
    }
    let w = (params.draw_size as f32 / params.aspect + 0.5) as i32;
    let h = w;
    if icon.drawinfo.is_none() {
        icon.drawinfo = IconRegistry::create_drawinfo(icon.obj_type);
    }
    let gplayer_color = icon.gplayer_color;
    let is_svg_color = matches!(icon.drawinfo, Some(DrawInfo::SvgColor));
    let mut actions = Vec::new();
    match &mut icon.drawinfo {
        Some(DrawInfo::ImBuf) => {
            if let Some((iw, ih)) = params.image_size {
                if let Some(a) = icon_draw_rect_geometry(
                    params.x, params.y, w, h, iw, ih, alpha, params.desaturate,
                ) {
                    actions.push(a);
                }
            }
        }
        Some(DrawInfo::Vector { func }) => {
            actions.push(IconDrawAction::Vector {
                func: *func,
                x: params.x,
                y: params.y,
                w: params.draw_size as f32 / params.aspect,
                h: params.draw_size as f32 / params.aspect,
                alpha,
            });
        }
        Some(DrawInfo::Geom { image_cache, inverted }) => {
            let invert = params.light_theme;
            if *image_cache != Some((w, h)) || invert != *inverted {
                *image_cache = Some((w, h));
                *inverted = invert;
            }
            if let Some(a) = icon_draw_rect_geometry(
                params.x, params.y, w, h, w, h, alpha, params.desaturate,
            ) {
                actions.push(a);
            }
        }
        Some(DrawInfo::Event { .. }) => {
            actions.push(IconDrawAction::Event {
                icon: icon_id,
                x: params.x,
                y: params.y,
                w,
                h,
                aspect: params.aspect,
                alpha,
                inverted: params.inverted,
            });
        }
        Some(DrawInfo::SvgMono { .. }) | Some(DrawInfo::SvgColor) => {
            let multicolor = is_svg_color;
            let outline_intensity = if params.mono_border {
                let base = if params.theme_border_intensity > 0.0 {
                    params.theme_border_intensity
                } else {
                    0.3
                };
                (base * alpha).min(1.0)
            } else {
                0.0
            };
            actions.push(IconDrawAction::Svg {
                icon: icon_id,
                x: params.x,
                y: params.y,
                size: params.draw_size as f32 / params.aspect,
                alpha,
                outline_intensity,
                multicolor,
                mono_rgba: params.mono_rgba,
                error_color,
            });
            if let Some(text) = &params.overlay_text {
                if !text.is_empty() {
                    actions.push(IconDrawAction::TextOverlay {
                        text: text.clone(),
                        x: params.x,
                        y: params.y,
                        zoom_factor: w as f32 / ICON_DEFAULT_WIDTH as f32,
                        light_text: params.overlay_text_grayscale > 96,
                    });
                }
            }
        }
        Some(DrawInfo::Buffer { image }) => {
            if let Some(image) = image {
                if image.rect.is_some() {
                    if let Some(a) = icon_draw_rect_geometry(
                        params.x, params.y, w, h, image.w, image.h, alpha,
                        params.desaturate,
                    ) {
                        actions.push(a);
                    }
                }
            }
        }
        Some(DrawInfo::Preview) => {
            if let Some(prv) = &params.preview {
                // Fall back to a bigger finished size when needed.
                let mut size = params.size;
                if !prv.has_rect[size.index()] {
                    for bigger in [IconSize::Preview] {
                        if bigger.index() > size.index()
                            && prv.has_rect[bigger.index()]
                            && !prv.rendering[bigger.index()]
                        {
                            size = bigger;
                            break;
                        }
                    }
                }
                if prv.has_rect[size.index()] {
                    if let Some(a) = icon_draw_rect_geometry(
                        params.x,
                        params.y,
                        w,
                        h,
                        prv.w[size.index()],
                        prv.h[size.index()],
                        alpha,
                        params.desaturate,
                    ) {
                        actions.push(a);
                    }
                }
            }
        }
        Some(DrawInfo::GpLayer) => {
            actions.push(vicon_gplayer_color_draw(
                gplayer_color,
                params.x as i32,
                params.y as i32,
                w,
                h,
            ));
        }
        Some(DrawInfo::Blank) | None => {}
    }
    actions
}

/// `icon_draw` / `icon_draw_alpha` / `icon_draw_preview` /
/// `icon_draw_ex` parameter resolution.
pub fn icon_draw_ex_params(
    x: f32,
    y: f32,
    aspect: f32,
    alpha: f32,
    desaturate: f32,
    mono_rgba: Option<[u8; 4]>,
    mono_border: bool,
    inverted: bool,
    scale: f32,
) -> IconDrawParams {
    IconDrawParams {
        x,
        y,
        aspect,
        alpha,
        size: IconSize::Icon,
        draw_size: (icon_draw_size_for(IconSize::Icon) as f32 * scale) as i32,
        desaturate,
        mono_rgba,
        mono_border,
        inverted,
        ..Default::default()
    }
}

/// Vector icon draw computation. Theme colors are inputs: colorset
/// bands, strip/layergroup mono color, socket inner color.
#[derive(Clone, Copy, Debug, Default)]
pub struct VectorTheme {
    pub colorset: [[u8; 3]; 3], // solid, select, active
    pub strip_color: [u8; 4],
    pub layergroup_color: [u8; 4],
    pub icon_border_intensity: f32,
}

pub fn vector_icon_draw(
    func: VectorIcon,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    alpha: f32,
    mono_rgba: Option<[u8; 4]>,
    theme: &VectorTheme,
) -> Vec<IconDrawAction> {
    let aspect = ICON_DEFAULT_WIDTH as f32 / w;
    let nested = |icon, alpha, mono_rgba, mono_border| {
        vec![IconDrawAction::NestedIcon {
            icon,
            x,
            y,
            aspect,
            alpha,
            mono_rgba,
            mono_border,
        }]
    };
    match func {
        VectorIcon::RgbRed => vec![rgb_swatch(x, y, w, h, [0.5, 0.0, 0.0], alpha, 0.25)],
        VectorIcon::RgbGreen => vec![rgb_swatch(x, y, w, h, [0.0, 0.4, 0.0], alpha, 0.2)],
        VectorIcon::RgbBlue => vec![rgb_swatch(x, y, w, h, [0.0, 0.0, 1.0], alpha, 0.3)],
        VectorIcon::RgbText => {
            let c = mono_rgba.unwrap_or([0; 4]);
            vec![IconDrawAction::ColorRect {
                x,
                y,
                w,
                h,
                color: [
                    c[0] as f32 / 255.0,
                    c[1] as f32 / 255.0,
                    c[2] as f32 / 255.0,
                    c[3] as f32 / 255.0,
                ],
            }]
        }
        VectorIcon::KeyTypeKeyframe => keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "NONE", x, y, w, h, alpha),
        VectorIcon::KeyTypeBreakdown => keyframe_shape("BEZT_KEYTYPE_BREAKDOWN", "NONE", x, y, w, h, alpha),
        VectorIcon::KeyTypeExtreme => keyframe_shape("BEZT_KEYTYPE_EXTREME", "NONE", x, y, w, h, alpha),
        VectorIcon::KeyTypeJitter => keyframe_shape("BEZT_KEYTYPE_JITTER", "NONE", x, y, w, h, alpha),
        VectorIcon::KeyTypeMovingHold => keyframe_shape("BEZT_KEYTYPE_MOVEHOLD", "NONE", x, y, w, h, alpha),
        VectorIcon::KeyTypeGenerated => keyframe_shape("BEZT_KEYTYPE_GENERATED", "NONE", x, y, w, h, alpha),
        VectorIcon::HandleFree => keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "FREE", x, y, w, h, alpha),
        VectorIcon::HandleAligned => keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "ALIGNED", x, y, w, h, alpha),
        VectorIcon::HandleVector => keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "VECTOR", x, y, w, h, alpha),
        VectorIcon::HandleAuto => keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "AUTO", x, y, w, h, alpha),
        VectorIcon::HandleAutoClamp => {
            keyframe_shape("BEZT_KEYTYPE_KEYFRAME", "AUTO_CLAMP", x, y, w, h, alpha)
        }
        VectorIcon::Colorset(_) => {
            let (xi, yi, wi, hi) = (x as i32, y as i32, w as i32, h as i32);
            let a = xi + wi / 3;
            let b = xi + wi / 3 * 2;
            let c = xi + wi;
            let band = |x0: i32, x1: i32, col: [u8; 3]| IconDrawAction::ColorRect {
                x: x0 as f32,
                y: yi as f32,
                w: (x1 - x0) as f32,
                h: hi as f32,
                color: [
                    col[0] as f32 / 255.0,
                    col[1] as f32 / 255.0,
                    col[2] as f32 / 255.0,
                    1.0,
                ],
            };
            vec![
                band(xi, a, theme.colorset[0]),
                band(a, b, theme.colorset[1]),
                band(b, c, theme.colorset[2]),
            ]
        }
        VectorIcon::StripColor(_) => nested(
            "ICON_SNAP_FACE",
            1.0,
            Some(theme.strip_color),
            theme.icon_border_intensity > 0.0,
        ),
        VectorIcon::LayerGroupColor(_) => nested(
            "ICON_GREASEPENCIL_LAYER_GROUP",
            1.0,
            Some(theme.layergroup_color),
            theme.icon_border_intensity > 0.0,
        ),
        VectorIcon::LibraryDataIndirect => {
            nested("ICON_LIBRARY_DATA_DIRECT", ICON_INDIRECT_DATA_ALPHA * alpha, None, false)
        }
        VectorIcon::PackageIndirect => {
            nested("ICON_PACKAGE", ICON_INDIRECT_DATA_ALPHA * alpha, None, false)
        }
        VectorIcon::LibraryDataOverrideNoneditable => nested(
            "ICON_LIBRARY_DATA_OVERRIDE",
            ICON_INDIRECT_DATA_ALPHA * alpha * 0.75,
            None,
            false,
        ),
        VectorIcon::NodeSocket(socket_type) => {
            let size_factor = 10.0 / ICON_DEFAULT_WIDTH as f32;
            vec![IconDrawAction::NodeSocket {
                socket_type,
                center: [x + 0.5 * w, y + 0.5 * h],
                radius: w * 0.5 * size_factor,
            }]
        }
    }
}

fn rgb_swatch(x: f32, y: f32, w: f32, h: f32, rgb: [f32; 3], alpha: f32, bg: f32) -> IconDrawAction {
    IconDrawAction::RoundBox {
        x,
        y,
        w,
        h,
        color: [rgb[0], rgb[1], rgb[2], alpha],
        bg_alpha: bg * alpha,
    }
}

fn keyframe_shape(
    keytype: &'static str,
    handle: &'static str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    alpha: f32,
) -> Vec<IconDrawAction> {
    vec![IconDrawAction::KeyframeShape { keytype, handle, x, y, w, h, alpha }]
}

/// `vicon_gplayer_color_draw`: rect inset by one pixel.
pub fn vicon_gplayer_color_draw(color: [f32; 3], x: i32, y: i32, w: i32, h: i32) -> IconDrawAction {
    IconDrawAction::ColorRect {
        x: x as f32,
        y: y as f32,
        w: (w - 1) as f32,
        h: (h - 1) as f32,
        color: [color[0], color[1], color[2], 1.0],
    }
}

/// SVG recolor table entry: fixed color or theme role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SvgColorSource {
    Fixed([u8; 4]),
    Theme(&'static str),
    /// Theme struct field (selected/mesh-selected/collection/ipo).
    ThemeField(&'static str),
}

/// `svg_replace_color_attributes` items table.
pub const SVG_COLOR_ITEMS: &[(&str, SvgColorSource)] = &[
    ("blender_white", SvgColorSource::Fixed([255, 255, 255, 255])),
    ("blender_black", SvgColorSource::Fixed([0, 0, 0, 255])),
    ("blender_logo_orange", SvgColorSource::Fixed([232, 125, 13, 255])),
    ("blender_logo_blue", SvgColorSource::Fixed([38, 87, 135, 255])),
    ("blender_selected", SvgColorSource::ThemeField("tui.wcol_regular.inner")),
    ("blender_mesh_selected", SvgColorSource::ThemeField("space_view3d.vertex_select")),
    ("blender_back", SvgColorSource::Theme("TH_BACK")),
    ("blender_text", SvgColorSource::Theme("TH_TEXT")),
    ("blender_text_hi", SvgColorSource::Theme("TH_TEXT_HI")),
    ("blender_red_alert", SvgColorSource::Theme("TH_ERROR")),
    ("blender_error", SvgColorSource::Theme("TH_ERROR")),
    ("blender_warning", SvgColorSource::Theme("TH_WARNING")),
    ("blender_info", SvgColorSource::Theme("TH_INFO")),
    ("blender_scene", SvgColorSource::Theme("TH_ICON_SCENE")),
    ("blender_collection", SvgColorSource::Theme("TH_ICON_COLLECTION")),
    ("blender_collection_color_01", SvgColorSource::ThemeField("collection_color[0]")),
    ("blender_collection_color_02", SvgColorSource::ThemeField("collection_color[1]")),
    ("blender_collection_color_03", SvgColorSource::ThemeField("collection_color[2]")),
    ("blender_collection_color_04", SvgColorSource::ThemeField("collection_color[3]")),
    ("blender_collection_color_05", SvgColorSource::ThemeField("collection_color[4]")),
    ("blender_collection_color_06", SvgColorSource::ThemeField("collection_color[5]")),
    ("blender_collection_color_07", SvgColorSource::ThemeField("collection_color[6]")),
    ("blender_collection_color_08", SvgColorSource::ThemeField("collection_color[7]")),
    ("blender_object", SvgColorSource::Theme("TH_ICON_OBJECT")),
    ("blender_object_data", SvgColorSource::Theme("TH_ICON_OBJECT_DATA")),
    ("blender_modifier", SvgColorSource::Theme("TH_ICON_MODIFIER")),
    ("blender_shading", SvgColorSource::Theme("TH_ICON_SHADING")),
    ("blender_folder", SvgColorSource::Theme("TH_ICON_FOLDER")),
    ("blender_fund", SvgColorSource::Theme("TH_ICON_FUND")),
    ("blender_autokey", SvgColorSource::Theme("TH_ICON_AUTOKEY")),
    ("blender_tool_add", SvgColorSource::Fixed([117, 255, 175, 255])),
    ("blender_tool_remove", SvgColorSource::Fixed([245, 107, 91, 255])),
    ("blender_tool_select", SvgColorSource::Fixed([255, 176, 43, 255])),
    ("blender_tool_transform", SvgColorSource::Fixed([217, 175, 245, 255])),
    ("blender_tool_white", SvgColorSource::Fixed([255, 255, 255, 255])),
    ("blender_tool_red", SvgColorSource::Fixed([214, 45, 48, 255])),
    ("blender_bevel", SvgColorSource::Theme("TH_BEVEL")),
    ("blender_crease", SvgColorSource::Theme("TH_CREASE")),
    ("blender_seam", SvgColorSource::Theme("TH_SEAM")),
    ("blender_sharp", SvgColorSource::Theme("TH_SHARP")),
    ("blender_ipo_linear", SvgColorSource::ThemeField("space_action.anim_interpolation_linear")),
    ("blender_ipo_constant", SvgColorSource::ThemeField("space_action.anim_interpolation_constant")),
    ("blender_ipo_other", SvgColorSource::ThemeField("space_action.anim_interpolation_other")),
];

/// Replace `fill="..."` and `fill:...;` values inside `[start, end)`
/// with `#rrggbb`, as `svg_replace_color_attributes` does for one
/// named group. `resolve` supplies theme colors by source.
pub fn svg_replace_color_attributes(
    svg: &mut String,
    name: &str,
    start: usize,
    end: usize,
    resolve: &dyn Fn(SvgColorSource) -> Option<[u8; 4]>,
) {
    let Some((_, source)) = SVG_COLOR_ITEMS.iter().find(|(n, _)| *n == name) else {
        return;
    };
    let Some(color) = resolve(*source) else { return };
    let hex = format!("{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
    // fill="..." attributes.
    let mut pos = start;
    while let Some(rel) = svg[pos..].find("fill=\"") {
        let att_start = pos + rel;
        if att_start > end {
            break;
        }
        let value_start = att_start + 6;
        let Some(rel_end) = svg[value_start..].find('"') else { break };
        let att_end = value_start + rel_end;
        if att_end < end {
            svg.replace_range(value_start..att_end, &format!("#{hex}"));
        }
        pos = att_start + "fill=\"#rrggbb\"".len();
        if pos >= svg.len() {
            break;
        }
    }
    // fill:...; style declarations.
    let mut pos = start;
    while let Some(rel) = svg[pos..].find("fill:") {
        let att_start = pos + rel;
        if att_start > end {
            break;
        }
        let value_start = att_start + 5;
        let Some(rel_end) = svg[value_start..].find(';') else { break };
        let att_end = value_start + rel_end;
        if att_end - att_start < end {
            svg.replace_range(value_start..att_end, &format!("#{hex}"));
        }
        pos = att_start + "fill:#rrggbb".len();
        if pos >= svg.len() {
            break;
        }
    }
}

/// `icon_source_edit_cb`: scan `<g id="blender_...">` groups and
/// recolor each. Malformed groups stop the scan, as upstream.
pub fn icon_source_edit(svg: &mut String, resolve: &dyn Fn(SvgColorSource) -> Option<[u8; 4]>) {
    let mut g_start = 0usize;
    loop {
        let Some(rel) = svg[g_start..].find("id=\"blender_") else { return };
        let id_start = g_start + rel;
        let Some(group_start) = svg[..id_start].rfind("<g") else { return };
        let Some(rel_end) = svg[id_start..].find("</g>") else { return };
        let g_end = id_start + rel_end;
        let name_start = id_start + 4;
        if let Some(rel_quote) = svg[name_start..].find('"') {
            let name = svg[name_start..name_start + rel_quote].to_string();
            svg_replace_color_attributes(svg, &name, group_start, g_end, resolve);
        }
        g_start = g_end;
        if g_start >= svg.len() {
            return;
        }
    }
}

/// `icon_to_preview` source decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconToPreview {
    None,
    CopyPreview,
    FromBufferImage,
}

pub fn icon_to_preview_decision(icon: Option<&Icon>) -> IconToPreview {
    let Some(icon) = icon else { return IconToPreview::None };
    match &icon.drawinfo {
        Some(DrawInfo::Preview) => IconToPreview::CopyPreview,
        Some(DrawInfo::Buffer { image: Some(_) }) => IconToPreview::FromBufferImage,
        _ => IconToPreview::None,
    }
}

/// Flip RGBA rows vertically (`IMB_flipy` for `svg_icon_bitmap`).
pub fn flip_rgba_vertical(pixels: &mut [u8], width: usize, height: usize) {
    let row = width * 4;
    for y in 0..height / 2 {
        let top = y * row;
        let bottom = (height - 1 - y) * row;
        for i in 0..row {
            pixels.swap(top + i, bottom + i);
        }
    }
}

/// Premultiply RGBA by alpha (`IMB_premultiply_alpha`).
pub fn premultiply_alpha(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        let a = px[3] as u32;
        for c in &mut px[..3] {
            *c = ((*c as u32 * a) / 255) as u8;
        }
    }
}

/// `svg_icon_bitmap` gate: only SVG-range ids produce bitmaps.
pub fn svg_icon_bitmap_supported(icon_index: u32, blank_last_svg_index: u32) -> bool {
    icon_index < blank_last_svg_index
}

/// `icon_text_overlay_init_from_count`: blank below 2, else the count
/// with a unit suffix (k/M/G...) like `BLI_str_format_integer_unit`.
pub fn icon_text_overlay_from_count(count: i32) -> String {
    if count < 2 {
        return String::new();
    }
    let units = [(1_000_000_000i64, 'G'), (1_000_000, 'M'), (1_000, 'k')];
    for (scale, suffix) in units {
        if count as i64 >= scale {
            let value = count as f64 / scale as f64;
            if value >= 100.0 {
                return format!("{:.0}{suffix}", value);
            }
            return format!("{:.1}{suffix}", value);
        }
    }
    count.to_string()
}

/// `AlertIcon` -> large icon name (`icon_alert_imbuf_get`).
pub fn alert_icon_name(alert: &str) -> &'static str {
    match alert {
        "Warning" => "ICON_WARNING_LARGE",
        "Question" => "ICON_QUESTION_LARGE",
        "Error" => "ICON_CANCEL_LARGE",
        "Info" => "ICON_INFO_LARGE",
        _ => ICON_NONE,
    }
}

/// `icon_from_idcode`: ID type code (`ID_*`) to icon.
pub fn icon_from_idcode(idcode: &str) -> &'static str {
    match idcode {
        "ID_AC" => "ICON_ACTION",
        "ID_AR" => "ICON_ARMATURE_DATA",
        "ID_BR" => "ICON_BRUSH_DATA",
        "ID_CA" => "ICON_CAMERA_DATA",
        "ID_CF" => "ICON_FILE",
        "ID_CU_LEGACY" => "ICON_CURVE_DATA",
        "ID_GD_LEGACY" | "ID_GP" => "ICON_OUTLINER_DATA_GREASEPENCIL",
        "ID_GR" => "ICON_GROUP",
        "ID_IM" => "ICON_IMAGE_DATA",
        "ID_LA" => "ICON_LIGHT_DATA",
        "ID_LS" => "ICON_LINE_DATA",
        "ID_LT" => "ICON_LATTICE_DATA",
        "ID_MA" => "ICON_MATERIAL_DATA",
        "ID_MB" => "ICON_META_DATA",
        "ID_MC" => "ICON_TRACKER",
        "ID_ME" => "ICON_MESH_DATA",
        "ID_MSK" => "ICON_MOD_MASK",
        "ID_NT" => "ICON_NODETREE",
        "ID_OB" => "ICON_OBJECT_DATA",
        "ID_OV" => "ICON_DYNAMIC_OVERRIDE_DATA",
        "ID_PA" => "ICON_PARTICLE_DATA",
        "ID_PAL" => "ICON_COLOR",
        "ID_PC" => "ICON_CURVE_BEZCURVE",
        "ID_LP" => "ICON_OUTLINER_DATA_LIGHTPROBE",
        "ID_SCE" => "ICON_SCENE_DATA",
        "ID_SPK" => "ICON_SPEAKER",
        "ID_SO" => "ICON_SOUND",
        "ID_TE" => "ICON_TEXTURE_DATA",
        "ID_TXT" => "ICON_TEXT",
        "ID_VF" => "ICON_FONT_DATA",
        "ID_CV" => "ICON_CURVES_DATA",
        "ID_PT" => "ICON_POINTCLOUD_DATA",
        "ID_VO" => "ICON_VOLUME_DATA",
        "ID_WO" => "ICON_WORLD_DATA",
        "ID_WS" => "ICON_WORKSPACE",
        "ID_KE" => "ICON_SHAPEKEY_DATA",
        _ => ICON_NONE, // ID_LI, ID_SCR, ID_WM and unknown: no icon.
    }
}

/// `icon_from_object_mode`.
pub fn icon_from_object_mode(mode: &str) -> &'static str {
    match mode {
        "OB_MODE_OBJECT" => "ICON_OBJECT_DATAMODE",
        "OB_MODE_EDIT" | "OB_MODE_EDIT_GPENCIL_LEGACY" => "ICON_EDITMODE_HLT",
        "OB_MODE_SCULPT" | "OB_MODE_SCULPT_GREASE_PENCIL" | "OB_MODE_SCULPT_CURVES" => {
            "ICON_SCULPTMODE_HLT"
        }
        "OB_MODE_VERTEX_PAINT" | "OB_MODE_VERTEX_GREASE_PENCIL" => "ICON_VPAINT_HLT",
        "OB_MODE_WEIGHT_PAINT" | "OB_MODE_WEIGHT_GREASE_PENCIL" => "ICON_WPAINT_HLT",
        "OB_MODE_TEXTURE_PAINT" => "ICON_TPAINT_HLT",
        "OB_MODE_PARTICLE_EDIT" => "ICON_PARTICLEMODE",
        "OB_MODE_POSE" => "ICON_POSE_HLT",
        "OB_MODE_PAINT_GREASE_PENCIL" => "ICON_GREASEPENCIL",
        _ => ICON_NONE,
    }
}

/// Object stand-in fields `icon_from_object_type` reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectIconInfo {
    pub object_type: &'static str,
    pub has_instance_collection: bool,
    pub duplicollection: bool,
    pub empty_is_image: bool,
    pub has_forcefield: bool,
}

/// `icon_from_object_type`.
pub fn icon_from_object_type(object: &ObjectIconInfo) -> &'static str {
    match object.object_type {
        "OB_LAMP" => "ICON_OUTLINER_OB_LIGHT",
        "OB_MESH" => "ICON_OUTLINER_OB_MESH",
        "OB_CAMERA" => "ICON_OUTLINER_OB_CAMERA",
        "OB_CURVES_LEGACY" => "ICON_OUTLINER_OB_CURVE",
        "OB_MBALL" => "ICON_OUTLINER_OB_META",
        "OB_LATTICE" => "ICON_OUTLINER_OB_LATTICE",
        "OB_ARMATURE" => "ICON_OUTLINER_OB_ARMATURE",
        "OB_FONT" => "ICON_OUTLINER_OB_FONT",
        "OB_SURF" => "ICON_OUTLINER_OB_SURFACE",
        "OB_SPEAKER" => "ICON_OUTLINER_OB_SPEAKER",
        "OB_LIGHTPROBE" => "ICON_OUTLINER_OB_LIGHTPROBE",
        "OB_CURVES" => "ICON_OUTLINER_OB_CURVES",
        "OB_POINTCLOUD" => "ICON_OUTLINER_OB_POINTCLOUD",
        "OB_VOLUME" => "ICON_OUTLINER_OB_VOLUME",
        "OB_EMPTY" => {
            if object.has_instance_collection && object.duplicollection {
                "ICON_OUTLINER_OB_GROUP_INSTANCE"
            } else if object.empty_is_image {
                "ICON_OUTLINER_OB_IMAGE"
            } else if object.has_forcefield {
                "ICON_OUTLINER_OB_FORCE_FIELD"
            } else {
                "ICON_OUTLINER_OB_EMPTY"
            }
        }
        "OB_GREASE_PENCIL" => "ICON_OUTLINER_OB_GREASEPENCIL",
        _ => ICON_NONE,
    }
}

/// `icon_color_from_collection`: color tag 0 = none, else
/// `ICON_COLLECTION_COLOR_01 + tag`.
pub fn icon_color_from_collection(color_tag: i32) -> String {
    if color_tag == 0 {
        "ICON_OUTLINER_COLLECTION".to_string()
    } else {
        format!("ICON_COLLECTION_COLOR_{:02}", color_tag + 1)
    }
}

/// ID library state for `icon_from_library`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LibraryState {
    pub linked: bool,
    pub packed: bool,
    pub indirect: bool,
    pub missing: bool,
    pub override_library: bool,
    pub override_real: bool,
    pub override_system_defined: bool,
    pub is_asset: bool,
}

/// `icon_from_library`.
pub fn icon_from_library(state: &LibraryState) -> &'static str {
    if state.linked {
        if state.packed {
            return if state.indirect {
                "ICON_PACKAGE_INDIRECT"
            } else {
                "ICON_PACKAGE"
            };
        }
        if state.missing {
            return "ICON_LIBRARY_DATA_BROKEN";
        }
        if state.indirect {
            return "ICON_LIBRARY_DATA_INDIRECT";
        }
        return "ICON_LIBRARY_DATA_DIRECT";
    }
    if state.override_library {
        if !state.override_real || state.override_system_defined {
            return "ICON_LIBRARY_DATA_OVERRIDE_NONEDITABLE";
        }
        return "ICON_LIBRARY_DATA_OVERRIDE";
    }
    if state.is_asset {
        return "ICON_ASSET_MANAGER";
    }
    ICON_NONE
}

/// What `id_icon_get` does for an ID type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdIconAction {
    None,
    /// Ensure preview icon and render it (jobs allowed).
    PreviewRender,
    /// Screen preview, rendered without jobs.
    ScreenPreview,
    ObjectType,
    CollectionColor,
}

pub fn id_icon_action(idcode: &str) -> IdIconAction {
    match idcode {
        "ID_MA" | "ID_TE" | "ID_IM" | "ID_WO" | "ID_LA" => IdIconAction::PreviewRender,
        "ID_SCR" => IdIconAction::ScreenPreview,
        "ID_OB" => IdIconAction::ObjectType,
        "ID_GR" => IdIconAction::CollectionColor,
        _ => IdIconAction::None,
    }
}

/// RNA pointer stand-in for `icon_from_rnaptr`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RnaPtrIconInfo {
    pub is_null: bool,
    pub struct_is_id: bool,
    pub is_material_slot: bool,
    pub is_texture_slot: bool,
    pub is_file_browser_entry: bool,
    pub file_browser_icon: i32,
    /// Dynamic-paint surface format name, when applicable.
    pub dpaint_format: Option<&'static str>,
    /// StudioLight orientation type name, when applicable.
    pub studiolight_type: Option<&'static str>,
    pub studiolight_icons: StudioLightIcons,
    /// Icon resolved from the owner ID, 0 when none.
    pub id_icon: i32,
}

/// `icon_from_rnaptr` decision; returns an icon name or, for the
/// file-browser/studiolight/id cases, a numeric id in `Err` channel
/// form `Numeric`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaIcon {
    Named(&'static str),
    Numeric(i32),
}

pub fn icon_from_rnaptr(info: &RnaPtrIconInfo, rnaicon: i32) -> RnaIcon {
    if info.is_null {
        return RnaIcon::Numeric(rnaicon);
    }
    if info.is_file_browser_entry {
        return RnaIcon::Numeric(info.file_browser_icon);
    }
    if let Some(format) = info.dpaint_format {
        return RnaIcon::Named(match format {
            "MOD_DPAINT_SURFACE_F_PTEX" => "ICON_SHADING_TEXTURE",
            "MOD_DPAINT_SURFACE_F_VERTEX" => "ICON_OUTLINER_DATA_MESH",
            "MOD_DPAINT_SURFACE_F_IMAGESEQ" => "ICON_FILE_IMAGE",
            _ => return RnaIcon::Numeric(rnaicon),
        });
    }
    if let Some(kind) = info.studiolight_type {
        return RnaIcon::Numeric(match kind {
            "STUDIOLIGHT_TYPE_STUDIO" => info.studiolight_icons.irradiance,
            "STUDIOLIGHT_TYPE_MATCAP" => info.studiolight_icons.matcap,
            _ => info.studiolight_icons.radiance,
        });
    }
    if info.struct_is_id || info.is_material_slot || info.is_texture_slot {
        if info.id_icon != 0 {
            return RnaIcon::Numeric(info.id_icon);
        }
    }
    RnaIcon::Numeric(rnaicon)
}

/// `icon_render_id` target choice: object data when supported.
pub fn icon_render_target_is_object_data(
    id_is_object: bool,
    object_data_render_supported: bool,
) -> bool {
    id_is_object && object_data_render_supported
}

/// `init_event_icons` table: (icon, event type), value always KM_ANY.
pub const EVENT_ICONS: &[(&str, &str)] = &[
    ("ICON_EVENT_A", "EVT_AKEY"),
    ("ICON_EVENT_B", "EVT_BKEY"),
    ("ICON_EVENT_C", "EVT_CKEY"),
    ("ICON_EVENT_D", "EVT_DKEY"),
    ("ICON_EVENT_E", "EVT_EKEY"),
    ("ICON_EVENT_F", "EVT_FKEY"),
    ("ICON_EVENT_G", "EVT_GKEY"),
    ("ICON_EVENT_H", "EVT_HKEY"),
    ("ICON_EVENT_I", "EVT_IKEY"),
    ("ICON_EVENT_J", "EVT_JKEY"),
    ("ICON_EVENT_K", "EVT_KKEY"),
    ("ICON_EVENT_L", "EVT_LKEY"),
    ("ICON_EVENT_M", "EVT_MKEY"),
    ("ICON_EVENT_N", "EVT_NKEY"),
    ("ICON_EVENT_O", "EVT_OKEY"),
    ("ICON_EVENT_P", "EVT_PKEY"),
    ("ICON_EVENT_Q", "EVT_QKEY"),
    ("ICON_EVENT_R", "EVT_RKEY"),
    ("ICON_EVENT_S", "EVT_SKEY"),
    ("ICON_EVENT_T", "EVT_TKEY"),
    ("ICON_EVENT_U", "EVT_UKEY"),
    ("ICON_EVENT_V", "EVT_VKEY"),
    ("ICON_EVENT_W", "EVT_WKEY"),
    ("ICON_EVENT_X", "EVT_XKEY"),
    ("ICON_EVENT_Y", "EVT_YKEY"),
    ("ICON_EVENT_Z", "EVT_ZKEY"),
    ("ICON_EVENT_SHIFT", "EVT_LEFTSHIFTKEY"),
    ("ICON_EVENT_CTRL", "EVT_LEFTCTRLKEY"),
    ("ICON_EVENT_ALT", "EVT_LEFTALTKEY"),
    ("ICON_EVENT_OS", "EVT_OSKEY"),
    ("ICON_EVENT_HYPER", "EVT_HYPER"),
    ("ICON_EVENT_F1", "EVT_F1KEY"),
    ("ICON_EVENT_F2", "EVT_F2KEY"),
    ("ICON_EVENT_F3", "EVT_F3KEY"),
    ("ICON_EVENT_F4", "EVT_F4KEY"),
    ("ICON_EVENT_F5", "EVT_F5KEY"),
    ("ICON_EVENT_F6", "EVT_F6KEY"),
    ("ICON_EVENT_F7", "EVT_F7KEY"),
    ("ICON_EVENT_F8", "EVT_F8KEY"),
    ("ICON_EVENT_F9", "EVT_F9KEY"),
    ("ICON_EVENT_F10", "EVT_F10KEY"),
    ("ICON_EVENT_F11", "EVT_F11KEY"),
    ("ICON_EVENT_F12", "EVT_F12KEY"),
    ("ICON_EVENT_ESC", "EVT_ESCKEY"),
    ("ICON_EVENT_TAB", "EVT_TABKEY"),
    ("ICON_EVENT_PAGEUP", "EVT_PAGEUPKEY"),
    ("ICON_EVENT_PAGEDOWN", "EVT_PAGEDOWNKEY"),
    ("ICON_EVENT_RETURN", "EVT_RETKEY"),
    ("ICON_EVENT_SPACEKEY", "EVT_SPACEKEY"),
    ("ICON_EVENT_ZEROKEY", "EVT_ZEROKEY"),
    ("ICON_EVENT_ONEKEY", "EVT_ONEKEY"),
    ("ICON_EVENT_TWOKEY", "EVT_TWOKEY"),
    ("ICON_EVENT_THREEKEY", "EVT_THREEKEY"),
    ("ICON_EVENT_FOURKEY", "EVT_FOURKEY"),
    ("ICON_EVENT_FIVEKEY", "EVT_FIVEKEY"),
    ("ICON_EVENT_SIXKEY", "EVT_SIXKEY"),
    ("ICON_EVENT_SEVENKEY", "EVT_SEVENKEY"),
    ("ICON_EVENT_EIGHTKEY", "EVT_EIGHTKEY"),
    ("ICON_EVENT_NINEKEY", "EVT_NINEKEY"),
    ("ICON_EVENT_PAD0", "EVT_PAD0"),
    ("ICON_EVENT_PAD1", "EVT_PAD1"),
    ("ICON_EVENT_PAD2", "EVT_PAD2"),
    ("ICON_EVENT_PAD3", "EVT_PAD3"),
    ("ICON_EVENT_PAD4", "EVT_PAD4"),
    ("ICON_EVENT_PAD5", "EVT_PAD5"),
    ("ICON_EVENT_PAD6", "EVT_PAD6"),
    ("ICON_EVENT_PAD7", "EVT_PAD7"),
    ("ICON_EVENT_PAD8", "EVT_PAD8"),
    ("ICON_EVENT_PAD9", "EVT_PAD9"),
    ("ICON_EVENT_PADASTER", "EVT_PADASTERKEY"),
    ("ICON_EVENT_PADSLASH", "EVT_PADSLASHKEY"),
    ("ICON_EVENT_PADMINUS", "EVT_PADMINUS"),
    ("ICON_EVENT_PADENTER", "EVT_PADENTER"),
    ("ICON_EVENT_PADPLUS", "EVT_PADPLUSKEY"),
    ("ICON_EVENT_PADPERIOD", "EVT_PADPERIOD"),
    ("ICON_EVENT_MOUSE_4", "BUTTON4MOUSE"),
    ("ICON_EVENT_MOUSE_5", "BUTTON5MOUSE"),
    ("ICON_EVENT_MOUSE_6", "BUTTON6MOUSE"),
    ("ICON_EVENT_MOUSE_7", "BUTTON7MOUSE"),
    ("ICON_EVENT_TABLET_STYLUS", "TABLET_STYLUS"),
    ("ICON_EVENT_TABLET_ERASER", "TABLET_ERASER"),
    ("ICON_EVENT_LEFT_ARROW", "EVT_LEFTARROWKEY"),
    ("ICON_EVENT_DOWN_ARROW", "EVT_DOWNARROWKEY"),
    ("ICON_EVENT_RIGHT_ARROW", "EVT_RIGHTARROWKEY"),
    ("ICON_EVENT_UP_ARROW", "EVT_UPARROWKEY"),
    ("ICON_EVENT_PAUSE", "EVT_PAUSEKEY"),
    ("ICON_EVENT_INSERT", "EVT_INSERTKEY"),
    ("ICON_EVENT_HOME", "EVT_HOMEKEY"),
    ("ICON_EVENT_END", "EVT_ENDKEY"),
    ("ICON_EVENT_UNKNOWN", "EVT_UNKNOWNKEY"),
    ("ICON_EVENT_GRLESS", "EVT_GRLESSKEY"),
    ("ICON_EVENT_MEDIAPLAY", "EVT_MEDIAPLAY"),
    ("ICON_EVENT_MEDIASTOP", "EVT_MEDIASTOP"),
    ("ICON_EVENT_MEDIAFIRST", "EVT_MEDIAFIRST"),
    ("ICON_EVENT_MEDIALAST", "EVT_MEDIALAST"),
    ("ICON_EVENT_APP", "EVT_APPKEY"),
    ("ICON_EVENT_CAPSLOCK", "EVT_CAPSLOCKKEY"),
    ("ICON_EVENT_BACKSPACE", "EVT_BACKSPACEKEY"),
    ("ICON_EVENT_DEL", "EVT_DELKEY"),
    ("ICON_EVENT_SEMICOLON", "EVT_SEMICOLONKEY"),
    ("ICON_EVENT_PERIOD", "EVT_PERIODKEY"),
    ("ICON_EVENT_COMMA", "EVT_COMMAKEY"),
    ("ICON_EVENT_QUOTE", "EVT_QUOTEKEY"),
    ("ICON_EVENT_ACCENTGRAVE", "EVT_ACCENTGRAVEKEY"),
    ("ICON_EVENT_MINUS", "EVT_MINUSKEY"),
    ("ICON_EVENT_PLUS", "EVT_PLUSKEY"),
    ("ICON_EVENT_SLASH", "EVT_SLASHKEY"),
    ("ICON_EVENT_BACKSLASH", "EVT_BACKSLASHKEY"),
    ("ICON_EVENT_EQUAL", "EVT_EQUALKEY"),
    ("ICON_EVENT_LEFTBRACKET", "EVT_LEFTBRACKETKEY"),
    ("ICON_EVENT_RIGHTBRACKET", "EVT_RIGHTBRACKETKEY"),
    ("ICON_EVENT_PAD_PAN", "MOUSEPAN"),
    ("ICON_EVENT_PAD_ROTATE", "MOUSEROTATE"),
    ("ICON_EVENT_PAD_ZOOM", "MOUSEZOOM"),
    ("ICON_EVENT_F13", "EVT_F13KEY"),
    ("ICON_EVENT_F14", "EVT_F14KEY"),
    ("ICON_EVENT_F15", "EVT_F15KEY"),
    ("ICON_EVENT_F16", "EVT_F16KEY"),
    ("ICON_EVENT_F17", "EVT_F17KEY"),
    ("ICON_EVENT_F18", "EVT_F18KEY"),
    ("ICON_EVENT_F19", "EVT_F19KEY"),
    ("ICON_EVENT_F20", "EVT_F20KEY"),
    ("ICON_EVENT_F21", "EVT_F21KEY"),
    ("ICON_EVENT_F22", "EVT_F22KEY"),
    ("ICON_EVENT_F23", "EVT_F23KEY"),
    ("ICON_EVENT_F24", "EVT_F24KEY"),
    ("ICON_EVENT_NDOF_BUTTON_V1", "NDOF_BUTTON_V1"),
    ("ICON_EVENT_NDOF_BUTTON_V2", "NDOF_BUTTON_V2"),
    ("ICON_EVENT_NDOF_BUTTON_V3", "NDOF_BUTTON_V3"),
    ("ICON_EVENT_NDOF_BUTTON_SAVE_V1", "NDOF_BUTTON_SAVE_V1"),
    ("ICON_EVENT_NDOF_BUTTON_SAVE_V2", "NDOF_BUTTON_SAVE_V2"),
    ("ICON_EVENT_NDOF_BUTTON_SAVE_V3", "NDOF_BUTTON_SAVE_V3"),
    ("ICON_EVENT_NDOF_BUTTON_1", "NDOF_BUTTON_1"),
    ("ICON_EVENT_NDOF_BUTTON_2", "NDOF_BUTTON_2"),
    ("ICON_EVENT_NDOF_BUTTON_3", "NDOF_BUTTON_3"),
    ("ICON_EVENT_NDOF_BUTTON_4", "NDOF_BUTTON_4"),
    ("ICON_EVENT_NDOF_BUTTON_5", "NDOF_BUTTON_5"),
    ("ICON_EVENT_NDOF_BUTTON_6", "NDOF_BUTTON_6"),
    ("ICON_EVENT_NDOF_BUTTON_7", "NDOF_BUTTON_7"),
    ("ICON_EVENT_NDOF_BUTTON_8", "NDOF_BUTTON_8"),
    ("ICON_EVENT_NDOF_BUTTON_9", "NDOF_BUTTON_9"),
    ("ICON_EVENT_NDOF_BUTTON_10", "NDOF_BUTTON_10"),
    ("ICON_EVENT_NDOF_BUTTON_11", "NDOF_BUTTON_11"),
    ("ICON_EVENT_NDOF_BUTTON_12", "NDOF_BUTTON_12"),
    ("ICON_EVENT_NDOF_BUTTON_MENU", "NDOF_BUTTON_MENU"),
    ("ICON_EVENT_NDOF_BUTTON_FIT", "NDOF_BUTTON_FIT"),
    ("ICON_EVENT_NDOF_BUTTON_TOP", "NDOF_BUTTON_TOP"),
    ("ICON_EVENT_NDOF_BUTTON_BOTTOM", "NDOF_BUTTON_BOTTOM"),
    ("ICON_EVENT_NDOF_BUTTON_LEFT", "NDOF_BUTTON_LEFT"),
    ("ICON_EVENT_NDOF_BUTTON_RIGHT", "NDOF_BUTTON_RIGHT"),
    ("ICON_EVENT_NDOF_BUTTON_FRONT", "NDOF_BUTTON_FRONT"),
    ("ICON_EVENT_NDOF_BUTTON_BACK", "NDOF_BUTTON_BACK"),
    ("ICON_EVENT_NDOF_BUTTON_ISO1", "NDOF_BUTTON_ISO1"),
    ("ICON_EVENT_NDOF_BUTTON_ISO2", "NDOF_BUTTON_ISO2"),
    ("ICON_EVENT_NDOF_BUTTON_ROLL_CW", "NDOF_BUTTON_ROLL_CW"),
    ("ICON_EVENT_NDOF_BUTTON_ROLL_CCW", "NDOF_BUTTON_ROLL_CCW"),
    ("ICON_EVENT_NDOF_BUTTON_SPIN_CW", "NDOF_BUTTON_SPIN_CW"),
    ("ICON_EVENT_NDOF_BUTTON_SPIN_CCW", "NDOF_BUTTON_SPIN_CCW"),
    ("ICON_EVENT_NDOF_BUTTON_TILT_CW", "NDOF_BUTTON_TILT_CW"),
    ("ICON_EVENT_NDOF_BUTTON_TILT_CCW", "NDOF_BUTTON_TILT_CCW"),
    ("ICON_EVENT_NDOF_BUTTON_ROTATE", "NDOF_BUTTON_ROTATE"),
    ("ICON_EVENT_NDOF_BUTTON_PANZOOM", "NDOF_BUTTON_PANZOOM"),
    ("ICON_EVENT_NDOF_BUTTON_DOMINANT", "NDOF_BUTTON_DOMINANT"),
    ("ICON_EVENT_NDOF_BUTTON_PLUS", "NDOF_BUTTON_PLUS"),
    ("ICON_EVENT_NDOF_BUTTON_MINUS", "NDOF_BUTTON_MINUS"),
];


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_icon_lookup_and_mouse() {
        let mut reg = IconRegistry::new();
        reg.init_event_icons();
        assert_eq!(reg.icon_from_event_type("EVT_AKEY", "KM_ANY"), "ICON_EVENT_A");
        assert_eq!(
            reg.icon_from_event_type("EVT_RIGHTSHIFTKEY", "KM_ANY"),
            "ICON_EVENT_SHIFT"
        );
        assert_eq!(reg.icon_from_event_type("LEFTMOUSE", "KM_DBL_CLICK"), "ICON_MOUSE_LMB_2X");
        assert_eq!(reg.icon_from_event_type("RIGHTMOUSE", "KM_PRESS_DRAG"), "ICON_MOUSE_MMB_DRAG");
        assert_eq!(reg.icon_from_event_type("EVT_NONE", "KM_ANY"), ICON_NONE);
        assert_eq!(EVENT_ICONS.len(), 165);
    }

    #[test]
    fn keymap_modifiers_order() {
        let mut reg = IconRegistry::new();
        reg.init_event_icons();
        let kmi = KeyMapItem {
            event_type: "EVT_SKEY",
            event_value: "KM_PRESS",
            ctrl: ModState::Held,
            shift: ModState::Held,
            hyper: ModState::Other,
            ..Default::default()
        };
        let (icon, mods) = icon_from_keymap_item(&reg, &kmi);
        assert_eq!(icon, "ICON_EVENT_S");
        assert_eq!(mods, ["ICON_EVENT_CTRL", "ICON_EVENT_SHIFT", "ICON_EVENT_HYPER"]);
    }

    #[test]
    fn crop_and_registry() {
        let src: Vec<u8> = (0..4 * 4 * 4).map(|i| i as u8).collect();
        let cropped = crop_icon_buffer(&src, 4, 4, 1, 1, 2);
        assert_eq!(cropped.len(), 16);
        assert_eq!(cropped[0], src[(1 * 4 + 1) * 4]);
        let mut reg = IconRegistry::new();
        reg.icons_init(&[("ICON_ADD", IconCategory::Plain), ("ICON_COLOR", IconCategory::Color)]);
        assert!(reg.get("ICON_ADD").is_some());
        assert!(reg.get("ICON_RGB_RED").is_some());
        assert!(reg.get("ICON_EVENT_A").is_some());
    }

    #[test]
    fn svg_recolor() {
        let mut svg = String::from(
            "<g id=\"blender_text\"><path fill=\"#000000\" style=\"fill:#111111;\"/></g>",
        );
        icon_source_edit(&mut svg, &|src| match src {
            SvgColorSource::Theme("TH_TEXT") => Some([255, 0, 16, 255]),
            _ => None,
        });
        assert!(svg.contains("fill=\"#ff0010\""), "{svg}");
        assert!(svg.contains("fill:#ff0010;"), "{svg}");
    }

    #[test]
    fn mappings() {
        assert_eq!(icon_from_idcode("ID_ME"), "ICON_MESH_DATA");
        assert_eq!(icon_from_idcode("ID_WM"), ICON_NONE);
        assert_eq!(icon_from_object_mode("OB_MODE_POSE"), "ICON_POSE_HLT");
        assert_eq!(icon_color_from_collection(0), "ICON_OUTLINER_COLLECTION");
        assert_eq!(icon_color_from_collection(2), "ICON_COLLECTION_COLOR_03");
        assert_eq!(icon_text_overlay_from_count(1), "");
        assert_eq!(icon_text_overlay_from_count(42), "42");
        assert_eq!(alert_icon_name("Error"), "ICON_CANCEL_LARGE");
    }

    #[test]
    fn draw_dispatch() {
        let mut reg = IconRegistry::new();
        reg.def_internal_icon("ICON_ADD", DrawInfo::SvgMono { theme_color: None });
        let params = IconDrawParams { mono_border: true, ..Default::default() };
        let actions = icon_draw_size(&mut reg, "ICON_ADD", &params);
        match &actions[0] {
            IconDrawAction::Svg { outline_intensity, .. } => {
                assert!((outline_intensity - 0.3).abs() < 1e-6)
            }
            other => panic!("{other:?}"),
        }
        assert!(icon_draw_size(&mut reg, ICON_NONE, &params).is_empty());
        let bands = vector_icon_draw(
            VectorIcon::Colorset(1),
            0.0,
            0.0,
            15.0,
            16.0,
            1.0,
            None,
            &VectorTheme::default(),
        );
        assert_eq!(bands.len(), 3);
    }
}
