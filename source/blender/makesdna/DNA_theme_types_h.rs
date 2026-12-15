// Rust port of upstream Blender file `source/blender/makesdna/DNA_theme_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_theme_types.h";
pub const ORIGINAL_LINES: u32 = 573;
pub const STATUS: &str = "written";

// Upstream macros (DNA_theme_types.h) read the global UserDef `U`:
//   #define UI_SCALE_FAC ((void)0, U.scale_factor)
//   #define UI_INV_SCALE_FAC ((void)0, U.inv_scale_factor)
//   #define UI_ICON_SIZE ((float)16 * U.scale_factor)
// No global U exists in this standalone module; ported as functions of
// the scale factor so callers pass U.scale_factor explicitly.
pub fn UI_SCALE_FAC(scale_factor: f32) -> f32 { scale_factor }
pub fn UI_INV_SCALE_FAC(inv_scale_factor: f32) -> f32 { inv_scale_factor }
pub fn UI_ICON_SIZE(scale_factor: f32) -> f32 { 16.0 * scale_factor }

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// UI scale factor (original macro reads the global UserDef;
/// here the factor is passed in explicitly).
pub fn ui_scale_fac(scale_factor: f32) -> f32 { scale_factor }

/// Inverse UI scale factor (original macro reads the global UserDef).
pub fn ui_inv_scale_fac(inv_scale_factor: f32) -> f32 { inv_scale_factor }

/// Icon size in pixels at the given UI scale (original macro).
pub fn ui_icon_size(scale_factor: f32) -> f32 { 16.0 * scale_factor }

/// First per-space theme block (original macro).
pub fn ui_themespace_start(btheme: &bTheme) -> &ThemeSpace { &btheme.space_properties }

/// All 18 contiguous per-space theme blocks, properties through spreadsheet
/// (original start/end macros; repr(C) keeps same-typed neighbours contiguous).
pub fn ui_themespaces(btheme: &bTheme) -> &[ThemeSpace] {
    // SAFETY: the 18 ThemeSpace fields are consecutive in bTheme (repr(C)),
    // so a slice of that length starting at the first stays inside btheme.
    unsafe { core::slice::from_raw_parts(&btheme.space_properties, 18) }
}


/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eUIFont_ID = i32;
pub const UIFONT_DEFAULT: eUIFont_ID = (0) as eUIFont_ID;
pub const UIFONT_CUSTOM1: eUIFont_ID = (2) as eUIFont_ID;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct uiFont {
    pub next: *mut uiFont,
    pub prev: *mut uiFont,
    pub filepath: [u8; 1024],
    pub blf_id: i16,
    pub uifont_id: i16,
}
impl uiFont {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        filepath: [0; 1024],
        blf_id: 0,
        uifont_id: 0,
    };
}
impl Default for uiFont {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct uiFontStyle {
    pub uifont_id: i16,
    pub _pad1: [u8; 2],
    pub points: f32,
    pub italic: i16,
    pub bold: i16,
    pub shadow_legacy: i16,
    pub shadx_legacy: i16,
    pub shady_legacy: i16,
    pub _pad0: [u8; 2],
    pub shadowalpha_legacy: f32,
    pub shadowcolor_legacy: f32,
    pub character_weight: i32,
}
impl uiFontStyle {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        uifont_id: 0,
        _pad1: [0; 2],
        points: 0.0,
        italic: 0,
        bold: 0,
        shadow_legacy: 0,
        shadx_legacy: 0,
        shady_legacy: 0,
        _pad0: [0; 2],
        shadowalpha_legacy: 0.0,
        shadowcolor_legacy: 0.0,
        character_weight: 0,
    };
}
impl Default for uiFontStyle {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct uiStyle {
    pub next: *mut uiStyle,
    pub prev: *mut uiStyle,
    pub name: [u8; 64],
    pub paneltitle: uiFontStyle,
    pub grouplabel: uiFontStyle,
    pub widget: uiFontStyle,
    pub tooltip: uiFontStyle,
    pub panelzoom: f32,
    pub minlabelchars: i16,
    pub minwidgetchars: i16,
    pub columnspace: i16,
    pub templatespace: i16,
    pub boxspace: i16,
    pub buttonspacex: i16,
    pub buttonspacey: i16,
    pub panelspace: i16,
    pub panelouter: i16,
    pub _pad0: [u8; 2],
}
impl uiStyle {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: [0; 64],
        paneltitle: uiFontStyle::DEFAULT_CONST,
        grouplabel: uiFontStyle::DEFAULT_CONST,
        widget: uiFontStyle::DEFAULT_CONST,
        tooltip: uiFontStyle::DEFAULT_CONST,
        panelzoom: 0.0,
        minlabelchars: 0,
        minwidgetchars: 0,
        columnspace: 0,
        templatespace: 0,
        boxspace: 0,
        buttonspacex: 0,
        buttonspacey: 0,
        panelspace: 0,
        panelouter: 0,
        _pad0: [0; 2],
    };
}
impl Default for uiStyle {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRegionsAssetShelf {
    pub back: [u8; 4],
    pub header_back: [u8; 4],
}
impl ThemeRegionsAssetShelf {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        back: [0; 4],
        header_back: [0; 4],
    };
}
impl Default for ThemeRegionsAssetShelf {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRegionsChannels {
    pub back: [u8; 4],
    pub text: [u8; 4],
    pub text_selected: [u8; 4],
    pub _pad0: [u8; 4],
}
impl ThemeRegionsChannels {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        back: [0; 4],
        text: [0; 4],
        text_selected: [0; 4],
        _pad0: [0; 4],
    };
}
impl Default for ThemeRegionsChannels {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRegionsScrubbing {
    pub back: [u8; 4],
    pub text: [u8; 4],
    pub time_marker: [u8; 4],
    pub time_marker_selected: [u8; 4],
}
impl ThemeRegionsScrubbing {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        back: [0; 4],
        text: [0; 4],
        time_marker: [0; 4],
        time_marker_selected: [0; 4],
    };
}
impl Default for ThemeRegionsScrubbing {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRegionsSidebars {
    pub back: [u8; 4],
    pub tab_back: [u8; 4],
}
impl ThemeRegionsSidebars {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        back: [0; 4],
        tab_back: [0; 4],
    };
}
impl Default for ThemeRegionsSidebars {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRegions {
    pub asset_shelf: ThemeRegionsAssetShelf,
    pub channels: ThemeRegionsChannels,
    pub scrubbing: ThemeRegionsScrubbing,
    pub sidebars: ThemeRegionsSidebars,
}
impl ThemeRegions {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        asset_shelf: ThemeRegionsAssetShelf::DEFAULT_CONST,
        channels: ThemeRegionsChannels::DEFAULT_CONST,
        scrubbing: ThemeRegionsScrubbing::DEFAULT_CONST,
        sidebars: ThemeRegionsSidebars::DEFAULT_CONST,
    };
}
impl Default for ThemeRegions {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeCommonAnim {
    pub playhead: [u8; 4],
    pub preview_range: [u8; 4],
    pub channels: [u8; 4],
    pub channels_sub: [u8; 4],
    pub channel_group: [u8; 4],
    pub channel_group_active: [u8; 4],
    pub channel: [u8; 4],
    pub channel_selected: [u8; 4],
    pub keyframe: [u8; 4],
    pub keyframe_extreme: [u8; 4],
    pub keyframe_breakdown: [u8; 4],
    pub keyframe_jitter: [u8; 4],
    pub keyframe_moving_hold: [u8; 4],
    pub keyframe_generated: [u8; 4],
    pub keyframe_selected: [u8; 4],
    pub keyframe_extreme_selected: [u8; 4],
    pub keyframe_breakdown_selected: [u8; 4],
    pub keyframe_jitter_selected: [u8; 4],
    pub keyframe_moving_hold_selected: [u8; 4],
    pub keyframe_generated_selected: [u8; 4],
    pub long_key: [u8; 4],
    pub long_key_selected: [u8; 4],
    pub scene_strip_range: [u8; 4],
    pub _pad0: [u8; 4],
}
impl ThemeCommonAnim {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        playhead: [0; 4],
        preview_range: [0; 4],
        channels: [0; 4],
        channels_sub: [0; 4],
        channel_group: [0; 4],
        channel_group_active: [0; 4],
        channel: [0; 4],
        channel_selected: [0; 4],
        keyframe: [0; 4],
        keyframe_extreme: [0; 4],
        keyframe_breakdown: [0; 4],
        keyframe_jitter: [0; 4],
        keyframe_moving_hold: [0; 4],
        keyframe_generated: [0; 4],
        keyframe_selected: [0; 4],
        keyframe_extreme_selected: [0; 4],
        keyframe_breakdown_selected: [0; 4],
        keyframe_jitter_selected: [0; 4],
        keyframe_moving_hold_selected: [0; 4],
        keyframe_generated_selected: [0; 4],
        long_key: [0; 4],
        long_key_selected: [0; 4],
        scene_strip_range: [0; 4],
        _pad0: [0; 4],
    };
}
impl Default for ThemeCommonAnim {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeCommonCurves {
    pub handle_free: [u8; 4],
    pub handle_auto: [u8; 4],
    pub handle_vect: [u8; 4],
    pub handle_align: [u8; 4],
    pub handle_auto_clamped: [u8; 4],
    pub handle_sel_free: [u8; 4],
    pub handle_sel_auto: [u8; 4],
    pub handle_sel_vect: [u8; 4],
    pub handle_sel_align: [u8; 4],
    pub handle_sel_auto_clamped: [u8; 4],
    pub handle_vertex: [u8; 4],
    pub handle_vertex_select: [u8; 4],
    pub handle_vertex_size: u8,
    pub _pad0: [u8; 3],
}
impl ThemeCommonCurves {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        handle_free: [0; 4],
        handle_auto: [0; 4],
        handle_vect: [0; 4],
        handle_align: [0; 4],
        handle_auto_clamped: [0; 4],
        handle_sel_free: [0; 4],
        handle_sel_auto: [0; 4],
        handle_sel_vect: [0; 4],
        handle_sel_align: [0; 4],
        handle_sel_auto_clamped: [0; 4],
        handle_vertex: [0; 4],
        handle_vertex_select: [0; 4],
        handle_vertex_size: 0,
        _pad0: [0; 3],
    };
}
impl Default for ThemeCommonCurves {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeCommon {
    pub anim: ThemeCommonAnim,
    pub curves: ThemeCommonCurves,
    pub _pad0: [u8; 4],
}
impl ThemeCommon {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        anim: ThemeCommonAnim::DEFAULT_CONST,
        curves: ThemeCommonCurves::DEFAULT_CONST,
        _pad0: [0; 4],
    };
}
impl Default for ThemeCommon {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct uiWidgetColors {
    pub outline: [u8; 4],
    pub outline_sel: [u8; 4],
    pub inner: [u8; 4],
    pub inner_sel: [u8; 4],
    pub item: [u8; 4],
    pub text: [u8; 4],
    pub text_sel: [u8; 4],
    pub shaded: u8,
    pub _pad0: [u8; 3],
    pub shadetop: i16,
    pub shadedown: i16,
    pub roundness: f32,
}
impl uiWidgetColors {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        outline: [0; 4],
        outline_sel: [0; 4],
        inner: [0; 4],
        inner_sel: [0; 4],
        item: [0; 4],
        text: [0; 4],
        text_sel: [0; 4],
        shaded: 0,
        _pad0: [0; 3],
        shadetop: 0,
        shadedown: 0,
        roundness: 0.0,
    };
}
impl Default for uiWidgetColors {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct uiWidgetStateColors {
    pub error: [u8; 4],
    pub warning: [u8; 4],
    pub info: [u8; 4],
    pub success: [u8; 4],
    pub inner_anim: [u8; 4],
    pub inner_anim_sel: [u8; 4],
    pub inner_key: [u8; 4],
    pub inner_key_sel: [u8; 4],
    pub inner_driven: [u8; 4],
    pub inner_driven_sel: [u8; 4],
    pub inner_overridden: [u8; 4],
    pub inner_overridden_sel: [u8; 4],
    pub inner_changed: [u8; 4],
    pub inner_changed_sel: [u8; 4],
    pub blend: f32,
    pub _pad0: [u8; 4],
}
impl uiWidgetStateColors {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        error: [0; 4],
        warning: [0; 4],
        info: [0; 4],
        success: [0; 4],
        inner_anim: [0; 4],
        inner_anim_sel: [0; 4],
        inner_key: [0; 4],
        inner_key_sel: [0; 4],
        inner_driven: [0; 4],
        inner_driven_sel: [0; 4],
        inner_overridden: [0; 4],
        inner_overridden_sel: [0; 4],
        inner_changed: [0; 4],
        inner_changed_sel: [0; 4],
        blend: 0.0,
        _pad0: [0; 4],
    };
}
impl Default for uiWidgetStateColors {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeUI {
    pub wcol_regular: uiWidgetColors,
    pub wcol_tool: uiWidgetColors,
    pub wcol_toolbar_item: uiWidgetColors,
    pub wcol_text: uiWidgetColors,
    pub wcol_radio: uiWidgetColors,
    pub wcol_option: uiWidgetColors,
    pub wcol_toggle: uiWidgetColors,
    pub wcol_num: uiWidgetColors,
    pub wcol_numslider: uiWidgetColors,
    pub wcol_tab: uiWidgetColors,
    pub wcol_curve: uiWidgetColors,
    pub wcol_menu: uiWidgetColors,
    pub wcol_pulldown: uiWidgetColors,
    pub wcol_menu_back: uiWidgetColors,
    pub wcol_menu_item: uiWidgetColors,
    pub wcol_tooltip: uiWidgetColors,
    pub wcol_box: uiWidgetColors,
    pub wcol_scroll: uiWidgetColors,
    pub wcol_progress: uiWidgetColors,
    pub wcol_list_item: uiWidgetColors,
    pub wcol_pie_menu: uiWidgetColors,
    pub wcol_state: uiWidgetStateColors,
    pub widget_emboss: [u8; 4],
    pub menu_shadow_fac: f32,
    pub menu_shadow_width: i16,
    pub editor_border: [u8; 4],
    pub editor_outline: [u8; 4],
    pub editor_outline_active: [u8; 4],
    pub transparent_checker_primary: [u8; 4],
    pub transparent_checker_secondary: [u8; 4],
    pub transparent_checker_size: u8,
    pub link: [u8; 4],
    pub text_shadow_type: u8,
    pub text_shadow_color: [u8; 4],
    pub text_shadow_offset: [i16; 2],
    pub icon_alpha: f32,
    pub icon_saturation: f32,
    pub widget_text_cursor: [u8; 4],
    pub xaxis: [u8; 4],
    pub yaxis: [u8; 4],
    pub zaxis: [u8; 4],
    pub waxis: [u8; 4],
    pub gizmo_hi: [u8; 4],
    pub gizmo_primary: [u8; 4],
    pub gizmo_secondary: [u8; 4],
    pub gizmo_view_align: [u8; 4],
    pub gizmo_a: [u8; 4],
    pub gizmo_b: [u8; 4],
    pub icon_scene: [u8; 4],
    pub icon_collection: [u8; 4],
    pub icon_object: [u8; 4],
    pub icon_object_data: [u8; 4],
    pub icon_modifier: [u8; 4],
    pub icon_shading: [u8; 4],
    pub icon_folder: [u8; 4],
    pub icon_autokey: [u8; 4],
    pub _pad3: [u8; 4],
    pub icon_border_intensity: f32,
    pub panel_roundness: f32,
    pub panel_header: [u8; 4],
    pub panel_back: [u8; 4],
    pub panel_sub_back: [u8; 4],
    pub panel_outline: [u8; 4],
    pub panel_title: [u8; 4],
    pub panel_text: [u8; 4],
    pub panel_active: [u8; 4],
}
impl ThemeUI {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        wcol_regular: uiWidgetColors::DEFAULT_CONST,
        wcol_tool: uiWidgetColors::DEFAULT_CONST,
        wcol_toolbar_item: uiWidgetColors::DEFAULT_CONST,
        wcol_text: uiWidgetColors::DEFAULT_CONST,
        wcol_radio: uiWidgetColors::DEFAULT_CONST,
        wcol_option: uiWidgetColors::DEFAULT_CONST,
        wcol_toggle: uiWidgetColors::DEFAULT_CONST,
        wcol_num: uiWidgetColors::DEFAULT_CONST,
        wcol_numslider: uiWidgetColors::DEFAULT_CONST,
        wcol_tab: uiWidgetColors::DEFAULT_CONST,
        wcol_curve: uiWidgetColors::DEFAULT_CONST,
        wcol_menu: uiWidgetColors::DEFAULT_CONST,
        wcol_pulldown: uiWidgetColors::DEFAULT_CONST,
        wcol_menu_back: uiWidgetColors::DEFAULT_CONST,
        wcol_menu_item: uiWidgetColors::DEFAULT_CONST,
        wcol_tooltip: uiWidgetColors::DEFAULT_CONST,
        wcol_box: uiWidgetColors::DEFAULT_CONST,
        wcol_scroll: uiWidgetColors::DEFAULT_CONST,
        wcol_progress: uiWidgetColors::DEFAULT_CONST,
        wcol_list_item: uiWidgetColors::DEFAULT_CONST,
        wcol_pie_menu: uiWidgetColors::DEFAULT_CONST,
        wcol_state: uiWidgetStateColors::DEFAULT_CONST,
        widget_emboss: [0; 4],
        menu_shadow_fac: 0.0,
        menu_shadow_width: 0,
        editor_border: [0; 4],
        editor_outline: [0; 4],
        editor_outline_active: [0; 4],
        transparent_checker_primary: [0; 4],
        transparent_checker_secondary: [0; 4],
        transparent_checker_size: 0,
        link: [0; 4],
        text_shadow_type: 0,
        text_shadow_color: [0; 4],
        text_shadow_offset: [0; 2],
        icon_alpha: 0.0,
        icon_saturation: 0.0,
        widget_text_cursor: [0; 4],
        xaxis: [0; 4],
        yaxis: [0; 4],
        zaxis: [0; 4],
        waxis: [0; 4],
        gizmo_hi: [0; 4],
        gizmo_primary: [0; 4],
        gizmo_secondary: [0; 4],
        gizmo_view_align: [0; 4],
        gizmo_a: [0; 4],
        gizmo_b: [0; 4],
        icon_scene: [0; 4],
        icon_collection: [0; 4],
        icon_object: [0; 4],
        icon_object_data: [0; 4],
        icon_modifier: [0; 4],
        icon_shading: [0; 4],
        icon_folder: [0; 4],
        icon_autokey: [0; 4],
        _pad3: [0; 4],
        icon_border_intensity: 0.0,
        panel_roundness: 0.0,
        panel_header: [0; 4],
        panel_back: [0; 4],
        panel_sub_back: [0; 4],
        panel_outline: [0; 4],
        panel_title: [0; 4],
        panel_text: [0; 4],
        panel_active: [0; 4],
    };
}
impl Default for ThemeUI {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSpace {
    pub back: [u8; 4],
    pub back_grad: [u8; 4],
    pub background_type: u8,
    pub _pad0: [u8; 3],
    pub text: [u8; 4],
    pub text_hi: [u8; 4],
    pub header: [u8; 4],
    pub shade1: [u8; 4],
    pub shade2: [u8; 4],
    pub hilite: [u8; 4],
    pub grid: [u8; 4],
    pub grid_major: [u8; 4],
    pub grid_axis_brightness: f32,
    pub view_overlay: [u8; 4],
    pub wire: [u8; 4],
    pub wire_edit: [u8; 4],
    pub select: [u8; 4],
    pub lamp: [u8; 4],
    pub speaker: [u8; 4],
    pub empty: [u8; 4],
    pub camera: [u8; 4],
    pub active: [u8; 4],
    pub transform: [u8; 4],
    pub vertex: [u8; 4],
    pub vertex_select: [u8; 4],
    pub vertex_active: [u8; 4],
    pub vertex_unreferenced: [u8; 4],
    pub edge: [u8; 4],
    pub edge_select: [u8; 4],
    pub edge_mode_select: [u8; 4],
    pub face: [u8; 4],
    pub face_select: [u8; 4],
    pub face_mode_select: [u8; 4],
    pub face_retopology: [u8; 4],
    pub face_back: [u8; 4],
    pub face_front: [u8; 4],
    pub extra_edge_len: [u8; 4],
    pub extra_edge_angle: [u8; 4],
    pub extra_face_angle: [u8; 4],
    pub extra_face_area: [u8; 4],
    pub normal: [u8; 4],
    pub vertex_normal: [u8; 4],
    pub loop_normal: [u8; 4],
    pub bone_solid: [u8; 4],
    pub bone_pose: [u8; 4],
    pub bone_pose_active: [u8; 4],
    pub bone_locked_weight: [u8; 4],
    pub strip: [u8; 4],
    pub strip_select: [u8; 4],
    pub before_current_frame: [u8; 4],
    pub after_current_frame: [u8; 4],
    pub time_gp_keyframe: [u8; 4],
    pub bevel: [u8; 4],
    pub seam: [u8; 4],
    pub sharp: [u8; 4],
    pub crease: [u8; 4],
    pub freestyle: [u8; 4],
    pub nurb_uline: [u8; 4],
    pub nurb_vline: [u8; 4],
    pub nurb_sel_uline: [u8; 4],
    pub nurb_sel_vline: [u8; 4],
    pub anim_interpolation_linear: [u8; 4],
    pub anim_interpolation_constant: [u8; 4],
    pub anim_interpolation_other: [u8; 4],
    pub keyborder: [u8; 4],
    pub keyborder_select: [u8; 4],
    pub _pad4: [u8; 3],
    pub console_output: [u8; 4],
    pub console_input: [u8; 4],
    pub console_info: [u8; 4],
    pub console_error: [u8; 4],
    pub console_cursor: [u8; 4],
    pub console_select: [u8; 4],
    pub vertex_size: u8,
    pub edge_width: u8,
    pub outline_width: u8,
    pub obcenter_dia: u8,
    pub facedot_size: u8,
    pub noodle_curving: u8,
    pub grid_levels: u8,
    pub _pad2: [u8; 2],
    pub dash_alpha: f32,
    pub syntaxl: [u8; 4],
    pub syntaxs: [u8; 4],
    pub syntaxb: [u8; 4],
    pub syntaxn: [u8; 4],
    pub syntaxv: [u8; 4],
    pub syntaxc: [u8; 4],
    pub syntaxd: [u8; 4],
    pub syntaxr: [u8; 4],
    pub line_numbers: [u8; 4],
    pub node_outline: [u8; 4],
    pub nodeclass_output: [u8; 4],
    pub nodeclass_filter: [u8; 4],
    pub nodeclass_vector: [u8; 4],
    pub nodeclass_texture: [u8; 4],
    pub nodeclass_shader: [u8; 4],
    pub nodeclass_script: [u8; 4],
    pub nodeclass_geometry: [u8; 4],
    pub nodeclass_attribute: [u8; 4],
    pub node_zone_simulation: [u8; 4],
    pub node_zone_repeat: [u8; 4],
    pub node_zone_foreach_geometry_element: [u8; 4],
    pub node_zone_closure: [u8; 4],
    pub simulated_frames: [u8; 4],
    pub movie: [u8; 4],
    pub movieclip: [u8; 4],
    pub mask: [u8; 4],
    pub image: [u8; 4],
    pub scene: [u8; 4],
    pub audio: [u8; 4],
    pub effect: [u8; 4],
    pub transition: [u8; 4],
    pub meta: [u8; 4],
    pub text_strip: [u8; 4],
    pub color_strip: [u8; 4],
    pub active_strip: [u8; 4],
    pub selected_strip: [u8; 4],
    pub text_strip_cursor: [u8; 4],
    pub selected_text: [u8; 4],
    pub keyframe_scale_fac: f32,
    pub editmesh_active: [u8; 4],
    pub _pad3: [u8; 1],
    pub clipping_border_3d: [u8; 4],
    pub marker_outline: [u8; 4],
    pub marker: [u8; 4],
    pub act_marker: [u8; 4],
    pub sel_marker: [u8; 4],
    pub dis_marker: [u8; 4],
    pub lock_marker: [u8; 4],
    pub bundle_solid: [u8; 4],
    pub path_before: [u8; 4],
    pub path_after: [u8; 4],
    pub path_keyframe_before: [u8; 4],
    pub path_keyframe_after: [u8; 4],
    pub camera_path: [u8; 4],
    pub camera_passepartout: [u8; 4],
    pub _pad1: [u8; 2],
    pub gp_wire_edit: [u8; 4],
    pub gp_vertex_size: u8,
    pub gp_vertex: [u8; 4],
    pub gp_vertex_select: [u8; 4],
    pub _pad11: [u8; 12],
    pub preview_back: [u8; 4],
    pub preview_stitch_face: [u8; 4],
    pub preview_stitch_edge: [u8; 4],
    pub preview_stitch_vert: [u8; 4],
    pub preview_stitch_stitchable: [u8; 4],
    pub preview_stitch_unstitchable: [u8; 4],
    pub preview_stitch_active: [u8; 4],
    pub uv_shadow: [u8; 4],
    pub match_: [u8; 4],
    pub selected_highlight: [u8; 4],
    pub selected_object: [u8; 4],
    pub active_object: [u8; 4],
    pub edited_object: [u8; 4],
    pub row_alternate: [u8; 4],
    pub skin_root: [u8; 4],
    pub anim_active: [u8; 4],
    pub anim_non_active: [u8; 4],
    pub nla_tweaking: [u8; 4],
    pub nla_tweakdupli: [u8; 4],
    pub nla_transition: [u8; 4],
    pub nla_transition_sel: [u8; 4],
    pub nla_meta: [u8; 4],
    pub nla_meta_sel: [u8; 4],
    pub nla_sound: [u8; 4],
    pub nla_sound_sel: [u8; 4],
    pub info_selected: [u8; 4],
    pub info_selected_text: [u8; 4],
    pub info_error_text: [u8; 4],
    pub info_warning_text: [u8; 4],
    pub info_info_text: [u8; 4],
    pub info_debug: [u8; 4],
    pub info_debug_text: [u8; 4],
    pub info_property: [u8; 4],
    pub info_property_text: [u8; 4],
    pub info_operator: [u8; 4],
    pub info_operator_text: [u8; 4],
    pub metadatabg: [u8; 4],
    pub metadatatext: [u8; 4],
}
impl ThemeSpace {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        back: [0; 4],
        back_grad: [0; 4],
        background_type: 0,
        _pad0: [0; 3],
        text: [0; 4],
        text_hi: [0; 4],
        header: [0; 4],
        shade1: [0; 4],
        shade2: [0; 4],
        hilite: [0; 4],
        grid: [0; 4],
        grid_major: [0; 4],
        grid_axis_brightness: 0.0,
        view_overlay: [0; 4],
        wire: [0; 4],
        wire_edit: [0; 4],
        select: [0; 4],
        lamp: [0; 4],
        speaker: [0; 4],
        empty: [0; 4],
        camera: [0; 4],
        active: [0; 4],
        transform: [0; 4],
        vertex: [0; 4],
        vertex_select: [0; 4],
        vertex_active: [0; 4],
        vertex_unreferenced: [0; 4],
        edge: [0; 4],
        edge_select: [0; 4],
        edge_mode_select: [0; 4],
        face: [0; 4],
        face_select: [0; 4],
        face_mode_select: [0; 4],
        face_retopology: [0; 4],
        face_back: [0; 4],
        face_front: [0; 4],
        extra_edge_len: [0; 4],
        extra_edge_angle: [0; 4],
        extra_face_angle: [0; 4],
        extra_face_area: [0; 4],
        normal: [0; 4],
        vertex_normal: [0; 4],
        loop_normal: [0; 4],
        bone_solid: [0; 4],
        bone_pose: [0; 4],
        bone_pose_active: [0; 4],
        bone_locked_weight: [0; 4],
        strip: [0; 4],
        strip_select: [0; 4],
        before_current_frame: [0; 4],
        after_current_frame: [0; 4],
        time_gp_keyframe: [0; 4],
        bevel: [0; 4],
        seam: [0; 4],
        sharp: [0; 4],
        crease: [0; 4],
        freestyle: [0; 4],
        nurb_uline: [0; 4],
        nurb_vline: [0; 4],
        nurb_sel_uline: [0; 4],
        nurb_sel_vline: [0; 4],
        anim_interpolation_linear: [0; 4],
        anim_interpolation_constant: [0; 4],
        anim_interpolation_other: [0; 4],
        keyborder: [0; 4],
        keyborder_select: [0; 4],
        _pad4: [0; 3],
        console_output: [0; 4],
        console_input: [0; 4],
        console_info: [0; 4],
        console_error: [0; 4],
        console_cursor: [0; 4],
        console_select: [0; 4],
        vertex_size: 0,
        edge_width: 0,
        outline_width: 0,
        obcenter_dia: 0,
        facedot_size: 0,
        noodle_curving: 0,
        grid_levels: 0,
        _pad2: [0; 2],
        dash_alpha: 0.0,
        syntaxl: [0; 4],
        syntaxs: [0; 4],
        syntaxb: [0; 4],
        syntaxn: [0; 4],
        syntaxv: [0; 4],
        syntaxc: [0; 4],
        syntaxd: [0; 4],
        syntaxr: [0; 4],
        line_numbers: [0; 4],
        node_outline: [0; 4],
        nodeclass_output: [0; 4],
        nodeclass_filter: [0; 4],
        nodeclass_vector: [0; 4],
        nodeclass_texture: [0; 4],
        nodeclass_shader: [0; 4],
        nodeclass_script: [0; 4],
        nodeclass_geometry: [0; 4],
        nodeclass_attribute: [0; 4],
        node_zone_simulation: [0; 4],
        node_zone_repeat: [0; 4],
        node_zone_foreach_geometry_element: [0; 4],
        node_zone_closure: [0; 4],
        simulated_frames: [0; 4],
        movie: [0; 4],
        movieclip: [0; 4],
        mask: [0; 4],
        image: [0; 4],
        scene: [0; 4],
        audio: [0; 4],
        effect: [0; 4],
        transition: [0; 4],
        meta: [0; 4],
        text_strip: [0; 4],
        color_strip: [0; 4],
        active_strip: [0; 4],
        selected_strip: [0; 4],
        text_strip_cursor: [0; 4],
        selected_text: [0; 4],
        keyframe_scale_fac: 0.0,
        editmesh_active: [0; 4],
        _pad3: [0; 1],
        clipping_border_3d: [0; 4],
        marker_outline: [0; 4],
        marker: [0; 4],
        act_marker: [0; 4],
        sel_marker: [0; 4],
        dis_marker: [0; 4],
        lock_marker: [0; 4],
        bundle_solid: [0; 4],
        path_before: [0; 4],
        path_after: [0; 4],
        path_keyframe_before: [0; 4],
        path_keyframe_after: [0; 4],
        camera_path: [0; 4],
        camera_passepartout: [0; 4],
        _pad1: [0; 2],
        gp_wire_edit: [0; 4],
        gp_vertex_size: 0,
        gp_vertex: [0; 4],
        gp_vertex_select: [0; 4],
        _pad11: [0; 12],
        preview_back: [0; 4],
        preview_stitch_face: [0; 4],
        preview_stitch_edge: [0; 4],
        preview_stitch_vert: [0; 4],
        preview_stitch_stitchable: [0; 4],
        preview_stitch_unstitchable: [0; 4],
        preview_stitch_active: [0; 4],
        uv_shadow: [0; 4],
        match_: [0; 4],
        selected_highlight: [0; 4],
        selected_object: [0; 4],
        active_object: [0; 4],
        edited_object: [0; 4],
        row_alternate: [0; 4],
        skin_root: [0; 4],
        anim_active: [0; 4],
        anim_non_active: [0; 4],
        nla_tweaking: [0; 4],
        nla_tweakdupli: [0; 4],
        nla_transition: [0; 4],
        nla_transition_sel: [0; 4],
        nla_meta: [0; 4],
        nla_meta_sel: [0; 4],
        nla_sound: [0; 4],
        nla_sound_sel: [0; 4],
        info_selected: [0; 4],
        info_selected_text: [0; 4],
        info_error_text: [0; 4],
        info_warning_text: [0; 4],
        info_info_text: [0; 4],
        info_debug: [0; 4],
        info_debug_text: [0; 4],
        info_property: [0; 4],
        info_property_text: [0; 4],
        info_operator: [0; 4],
        info_operator_text: [0; 4],
        metadatabg: [0; 4],
        metadatatext: [0; 4],
    };
}
impl Default for ThemeSpace {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eBackgroundGradientTypes = i32;
pub const TH_BACKGROUND_SINGLE_COLOR: eBackgroundGradientTypes = (0) as eBackgroundGradientTypes;
pub const TH_BACKGROUND_GRADIENT_LINEAR: eBackgroundGradientTypes = (1) as eBackgroundGradientTypes;
pub const TH_BACKGROUND_GRADIENT_RADIAL: eBackgroundGradientTypes = (2) as eBackgroundGradientTypes;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeWireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
    pub flag: i16,
    pub _pad0: [u8; 2],
}
impl ThemeWireColor {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        solid: [0; 4],
        select: [0; 4],
        active: [0; 4],
        flag: 0,
        _pad0: [0; 2],
    };
}
impl Default for ThemeWireColor {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eWireColor_Flags = i32;
pub const TH_WIRECOLOR_CONSTCOLS: eWireColor_Flags = ((1 << 0)) as eWireColor_Flags;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeCollectionColor {
    pub color: [u8; 4],
}
impl ThemeCollectionColor {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        color: [0; 4],
    };
}
impl Default for ThemeCollectionColor {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeStripColor {
    pub color: [u8; 4],
}
impl ThemeStripColor {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        color: [0; 4],
    };
}
impl Default for ThemeStripColor {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bTheme {
    pub next: *mut bTheme,
    pub prev: *mut bTheme,
    pub name: [u8; 64],
    pub filepath: [u8; 1024],
    pub tui: ThemeUI,
    pub regions: ThemeRegions,
    pub common: ThemeCommon,
    pub space_properties: ThemeSpace,
    pub space_view3d: ThemeSpace,
    pub space_file: ThemeSpace,
    pub space_graph: ThemeSpace,
    pub space_info: ThemeSpace,
    pub space_action: ThemeSpace,
    pub space_nla: ThemeSpace,
    pub space_sequencer: ThemeSpace,
    pub space_image: ThemeSpace,
    pub space_text: ThemeSpace,
    pub space_outliner: ThemeSpace,
    pub space_node: ThemeSpace,
    pub space_preferences: ThemeSpace,
    pub space_console: ThemeSpace,
    pub space_clip: ThemeSpace,
    pub space_topbar: ThemeSpace,
    pub space_statusbar: ThemeSpace,
    pub space_spreadsheet: ThemeSpace,
    pub tarm: [ThemeWireColor; 20],
    pub collection_color: [ThemeCollectionColor; 8],
    pub strip_color: [ThemeStripColor; 9],
    pub active_theme_area: i32,
}
impl bTheme {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: [0; 64],
        filepath: [0; 1024],
        tui: ThemeUI::DEFAULT_CONST,
        regions: ThemeRegions::DEFAULT_CONST,
        common: ThemeCommon::DEFAULT_CONST,
        space_properties: ThemeSpace::DEFAULT_CONST,
        space_view3d: ThemeSpace::DEFAULT_CONST,
        space_file: ThemeSpace::DEFAULT_CONST,
        space_graph: ThemeSpace::DEFAULT_CONST,
        space_info: ThemeSpace::DEFAULT_CONST,
        space_action: ThemeSpace::DEFAULT_CONST,
        space_nla: ThemeSpace::DEFAULT_CONST,
        space_sequencer: ThemeSpace::DEFAULT_CONST,
        space_image: ThemeSpace::DEFAULT_CONST,
        space_text: ThemeSpace::DEFAULT_CONST,
        space_outliner: ThemeSpace::DEFAULT_CONST,
        space_node: ThemeSpace::DEFAULT_CONST,
        space_preferences: ThemeSpace::DEFAULT_CONST,
        space_console: ThemeSpace::DEFAULT_CONST,
        space_clip: ThemeSpace::DEFAULT_CONST,
        space_topbar: ThemeSpace::DEFAULT_CONST,
        space_statusbar: ThemeSpace::DEFAULT_CONST,
        space_spreadsheet: ThemeSpace::DEFAULT_CONST,
        tarm: [ThemeWireColor::DEFAULT_CONST; 20],
        collection_color: [ThemeCollectionColor::DEFAULT_CONST; 8],
        strip_color: [ThemeStripColor::DEFAULT_CONST; 9],
        active_theme_area: 0,
    };
}
impl Default for bTheme {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = UI_SCALE_FAC;
        let _ = UI_INV_SCALE_FAC;
        let _ = UI_ICON_SIZE;
        assert_eq!(UIFONT_DEFAULT, (0) as eUIFont_ID);
        assert_eq!(UIFONT_CUSTOM1, (2) as eUIFont_ID);
        let _: eUIFont_ID = Default::default();
        let v = uiFont::default(); let _ = v.next;
        assert!(core::mem::size_of::<uiFont>() >= core::mem::align_of::<uiFont>());
        let v = uiFontStyle::default(); let _ = v.uifont_id;
        assert!(core::mem::size_of::<uiFontStyle>() >= core::mem::align_of::<uiFontStyle>());
        let v = uiStyle::default(); let _ = v.next;
        assert!(core::mem::size_of::<uiStyle>() >= core::mem::align_of::<uiStyle>());
        let v = ThemeRegionsAssetShelf::default(); let _ = v.back;
        assert!(core::mem::size_of::<ThemeRegionsAssetShelf>() >= core::mem::align_of::<ThemeRegionsAssetShelf>());
        let v = ThemeRegionsChannels::default(); let _ = v.back;
        assert!(core::mem::size_of::<ThemeRegionsChannels>() >= core::mem::align_of::<ThemeRegionsChannels>());
        let v = ThemeRegionsScrubbing::default(); let _ = v.back;
        assert!(core::mem::size_of::<ThemeRegionsScrubbing>() >= core::mem::align_of::<ThemeRegionsScrubbing>());
        let v = ThemeRegionsSidebars::default(); let _ = v.back;
        assert!(core::mem::size_of::<ThemeRegionsSidebars>() >= core::mem::align_of::<ThemeRegionsSidebars>());
        let v = ThemeRegions::default(); let _ = v.asset_shelf;
        assert!(core::mem::size_of::<ThemeRegions>() >= core::mem::align_of::<ThemeRegions>());
        let v = ThemeCommonAnim::default(); let _ = v.playhead;
        assert!(core::mem::size_of::<ThemeCommonAnim>() >= core::mem::align_of::<ThemeCommonAnim>());
        let v = ThemeCommonCurves::default(); let _ = v.handle_free;
        assert!(core::mem::size_of::<ThemeCommonCurves>() >= core::mem::align_of::<ThemeCommonCurves>());
        let v = ThemeCommon::default(); let _ = v.anim;
        assert!(core::mem::size_of::<ThemeCommon>() >= core::mem::align_of::<ThemeCommon>());
        let v = uiWidgetColors::default(); let _ = v.outline;
        assert!(core::mem::size_of::<uiWidgetColors>() >= core::mem::align_of::<uiWidgetColors>());
        let v = uiWidgetStateColors::default(); let _ = v.error;
        assert!(core::mem::size_of::<uiWidgetStateColors>() >= core::mem::align_of::<uiWidgetStateColors>());
        let v = ThemeUI::default(); let _ = v.wcol_regular;
        assert!(core::mem::size_of::<ThemeUI>() >= core::mem::align_of::<ThemeUI>());
        let v = ThemeSpace::default(); let _ = v.back;
        assert!(core::mem::size_of::<ThemeSpace>() >= core::mem::align_of::<ThemeSpace>());
        assert_eq!(TH_BACKGROUND_SINGLE_COLOR, (0) as eBackgroundGradientTypes);
        assert_eq!(TH_BACKGROUND_GRADIENT_LINEAR, (1) as eBackgroundGradientTypes);
        assert_eq!(TH_BACKGROUND_GRADIENT_RADIAL, (2) as eBackgroundGradientTypes);
        let _: eBackgroundGradientTypes = Default::default();
        let v = ThemeWireColor::default(); let _ = v.solid;
        assert!(core::mem::size_of::<ThemeWireColor>() >= core::mem::align_of::<ThemeWireColor>());
        assert_eq!(TH_WIRECOLOR_CONSTCOLS, ((1 << 0)) as eWireColor_Flags);
        let _: eWireColor_Flags = Default::default();
        let v = ThemeCollectionColor::default(); let _ = v.color;
        assert!(core::mem::size_of::<ThemeCollectionColor>() >= core::mem::align_of::<ThemeCollectionColor>());
        let v = ThemeStripColor::default(); let _ = v.color;
        assert!(core::mem::size_of::<ThemeStripColor>() >= core::mem::align_of::<ThemeStripColor>());
        let v = bTheme::default(); let _ = v.next;
        assert!(core::mem::size_of::<bTheme>() >= core::mem::align_of::<bTheme>());
    }
}
