//! Paint runtime state: construction/destruction.
//!
//! Upstream this file is only a default constructor and a destructor that
//! frees the previous-brush asset reference. In Rust the owned
//! `Option<AssetWeakReference>` frees itself on drop, so the work here is
//! the type definition (duplicated from the paint types header) with its
//! default values, plus small accessors for the previous-brush reference.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/paint_runtime.cc";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: GPU overlay textures, OCIO colorspace pointer and \
    WM paint cursor represented as opaque ids/flags (no GPU/WM in a self-contained file)";

/// Which essentials brush library a paint mode draws from.
/// Values verified against `BKE_paint_types.hh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum AssetCategory {
    #[default]
    Invalid = 0,
    CurvesSculpt = 1,
    GPencilDraw = 2,
    GPencilSculpt = 3,
    GPencilVertex = 4,
    GPencilWeight = 5,
    MeshSculpt = 6,
    MeshTexture = 7,
    MeshVertex = 8,
    MeshWeight = 9,
}

/// Weak reference to a brush asset (library type + relative identifier).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_type: i32,
    pub asset_library_identifier: Option<String>,
    pub relative_asset_identifier: Option<String>,
}

/// Cached brush-texture overlay snapshot (texture itself is GPU-side).
#[derive(Clone, Copy, Debug, Default)]
pub struct TexSnapshot {
    /// Opaque GPU texture handle, 0 = none.
    pub overlay_texture: u64,
    pub winx: i32,
    pub winy: i32,
    pub old_size: i32,
    pub old_zoom: f32,
    pub old_col: bool,
}

/// Cached cursor overlay snapshot.
#[derive(Clone, Copy, Debug, Default)]
pub struct CursorSnapshot {
    pub overlay_texture: u64,
    pub size: i32,
    pub zoom: i32,
    pub curve_preset: i32,
}

/// Overlay invalidation/override flags (values from `BKE_paint_types.hh`).
pub mod overlay_flags {
    pub const INVALID_TEXTURE_PRIMARY: u8 = 1;
    pub const INVALID_TEXTURE_SECONDARY: u8 = 1 << 2;
    pub const INVALID_CURVE: u8 = 1 << 3;
    pub const INVALID_MASK: u8 =
        INVALID_TEXTURE_PRIMARY | INVALID_TEXTURE_SECONDARY | INVALID_CURVE;
    pub const OVERRIDE_CURSOR: u8 = 1 << 4;
    pub const OVERRIDE_PRIMARY: u8 = 1 << 5;
    pub const OVERRIDE_SECONDARY: u8 = 1 << 6;
    pub const OVERRIDE_MASK: u8 = OVERRIDE_CURSOR | OVERRIDE_PRIMARY | OVERRIDE_SECONDARY;
}

/// Per-paint-mode runtime data, never saved to file.
#[derive(Debug, Default)]
pub struct PaintRuntime {
    pub initialized: bool,
    pub ob_mode: u16,
    pub asset_category: AssetCategory,
    /// Freed on drop (the upstream destructor's only job).
    pub previous_active_brush_reference: Option<AssetWeakReference>,

    pub last_rake: [f32; 2],
    pub last_rake_angle: f32,

    pub last_stroke_valid: bool,
    pub average_stroke_accum: [f32; 3],
    pub average_stroke_counter: i32,

    /// View-plane brush rotation; 0 = x right, y up, negative Y follows the
    /// stroke tangent.
    pub brush_rotation: f32,

    // Cursor-drawing / texture-sampling communication below.
    pub draw_anchored: bool,
    pub anchored_size: i32,
    /// Spacing-curve accumulation normalization factor.
    pub overlap_factor: f32,
    pub stroke_active: bool,
    pub last_location: [f32; 3],
    pub last_hit: bool,
    pub anchored_initial_mouse: [f32; 2],
    /// Brush radius pre-multiplied with pressure (anchored radius if anchored).
    pub pixel_radius: f32,
    pub initial_pixel_radius: f32,
    pub start_pixel_radius: f32,
    pub size_pressure_value: f32,
    pub tex_mouse: [f32; 2],
    pub mask_tex_mouse: [f32; 2],
    pub do_linear_conversion: bool,
    /// Opaque colorspace handle, 0 = none.
    pub colorspace: u64,
    /// Opaque window-manager paint cursor handle, 0 = none.
    pub paint_cursor: u64,

    pub overlay_flags: u8,
    pub primary_snap: Option<TexSnapshot>,
    pub secondary_snap: Option<TexSnapshot>,
    pub cursor_snap: Option<CursorSnapshot>,
}

impl PaintRuntime {
    /// Default construction, as upstream.
    pub fn new() -> Self {
        Self::default()
    }

    /// Remember the previously active brush (replacing any older reference,
    /// which is dropped/freed).
    pub fn set_previous_brush_reference(&mut self, reference: AssetWeakReference) {
        self.previous_active_brush_reference = Some(reference);
    }

    pub fn clear_previous_brush_reference(&mut self) {
        self.previous_active_brush_reference = None;
    }

    /// Fresh overlay snapshots, as after cursor reinitialisation.
    pub fn reinitialize_snapshots(&mut self) {
        self.primary_snap = Some(TexSnapshot::default());
        self.secondary_snap = Some(TexSnapshot::default());
        self.cursor_snap = Some(CursorSnapshot::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_upstream() {
        let rt = PaintRuntime::new();
        assert!(!rt.initialized);
        assert_eq!(rt.ob_mode, 0);
        assert_eq!(rt.asset_category, AssetCategory::Invalid);
        assert!(rt.previous_active_brush_reference.is_none());
        assert_eq!(rt.overlay_flags, 0);
        assert!(rt.primary_snap.is_none());
    }

    #[test]
    fn previous_reference_set_and_clear() {
        let mut rt = PaintRuntime::new();
        rt.set_previous_brush_reference(AssetWeakReference {
            relative_asset_identifier: Some("brushes/x.blend/Brush/Draw".into()),
            ..Default::default()
        });
        assert!(rt.previous_active_brush_reference.is_some());
        rt.clear_previous_brush_reference();
        assert!(rt.previous_active_brush_reference.is_none());
    }

    #[test]
    fn snapshots_reinitialize() {
        let mut rt = PaintRuntime::new();
        rt.reinitialize_snapshots();
        assert!(rt.primary_snap.is_some() && rt.cursor_snap.is_some());
        assert_eq!(overlay_flags::INVALID_MASK, 1 | 4 | 8);
    }
}
