//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_paint_types.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Paint mode / asset category enums, overlay flags, paint runtime.
//! Omissions: GPU texture handles in snapshots (presence flags).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_paint_types.hh";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum PaintMode {
    Sculpt = 0, Vertex = 1, Weight = 2, Texture3D = 3, Texture2D = 4,
    GPencil = 6, VertexGPencil = 7, SculptGPencil = 8, WeightGPencil = 9,
    SculptCurves = 10, Invalid = 11,
}
impl PaintMode {
    pub fn is_grease_pencil(&self) -> bool {
        matches!(self, Self::GPencil | Self::VertexGPencil | Self::SculptGPencil | Self::WeightGPencil)
    }
    pub fn from_i8(v: i8) -> Self {
        match v { 0 => Self::Sculpt, 1 => Self::Vertex, 2 => Self::Weight,
            3 => Self::Texture3D, 4 => Self::Texture2D, 6 => Self::GPencil,
            7 => Self::VertexGPencil, 8 => Self::SculptGPencil,
            9 => Self::WeightGPencil, 10 => Self::SculptCurves, _ => Self::Invalid }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AssetCategory {
    Invalid = 0, CurvesSculpt = 1, GPencilDraw = 2, GPencilSculpt = 3,
    GPencilVertex = 4, GPencilWeight = 5, MeshSculpt = 6, MeshTexture = 7,
    MeshVertex = 8, MeshWeight = 9,
}
impl AssetCategory {
    pub fn from_paint_mode(mode: PaintMode) -> Self {
        match mode {
            PaintMode::Sculpt => Self::MeshSculpt,
            PaintMode::Vertex => Self::MeshVertex,
            PaintMode::Weight => Self::MeshWeight,
            PaintMode::Texture3D | PaintMode::Texture2D => Self::MeshTexture,
            PaintMode::GPencil => Self::GPencilDraw,
            PaintMode::VertexGPencil => Self::GPencilVertex,
            PaintMode::SculptGPencil => Self::GPencilSculpt,
            PaintMode::WeightGPencil => Self::GPencilWeight,
            PaintMode::SculptCurves => Self::CurvesSculpt,
            PaintMode::Invalid => Self::Invalid,
        }
    }
}
pub mod overlay_control_flags {
    pub const INVALID_TEXTURE_PRIMARY: u8 = 1;
    pub const INVALID_TEXTURE_SECONDARY: u8 = 1 << 2;
    pub const INVALID_CURVE: u8 = 1 << 3;
    pub const INVALID_MASK: u8 = INVALID_TEXTURE_PRIMARY | INVALID_TEXTURE_SECONDARY | INVALID_CURVE;
    pub const OVERRIDE_CURSOR: u8 = 1 << 4;
    pub const OVERRIDE_PRIMARY: u8 = 1 << 5;
    pub const OVERRIDE_SECONDARY: u8 = 1 << 6;
    pub const OVERRIDE_MASK: u8 = OVERRIDE_CURSOR | OVERRIDE_PRIMARY | OVERRIDE_SECONDARY;
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TexSnapshot {
    pub has_overlay_texture: bool,
    pub winx: i32, pub winy: i32, pub old_size: i32,
    pub old_zoom: f32, pub old_col: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct CursorSnapshot {
    pub has_overlay_texture: bool,
    pub size: i32, pub zoom: i32, pub curve_preset: i32,
}
#[derive(Clone, Debug)]
pub struct PaintRuntime {
    pub initialized: bool,
    pub ob_mode: u16,
    pub asset_category: AssetCategory,
    pub has_previous_active_brush_reference: bool,
    pub last_rake: [f32; 2],
    pub last_rake_angle: f32,
    pub last_stroke_valid: bool,
    pub average_stroke_accum: [f32; 3],
    pub average_stroke_counter: i32,
    pub brush_rotation: f32,
    pub draw_anchored: bool,
    pub anchored_size: i32,
    pub overlap_factor: f32,
    pub stroke_active: bool,
    pub last_location: [f32; 3],
    pub last_hit: bool,
    pub anchored_initial_mouse: [f32; 2],
    pub pixel_radius: f32,
    pub initial_pixel_radius: f32,
    pub start_pixel_radius: f32,
    pub size_pressure_value: f32,
    pub tex_mouse: [f32; 2],
    pub mask_tex_mouse: [f32; 2],
    pub overlay_flags: u8,
    pub tex_snapshot: TexSnapshot,
    pub cursor_snapshot: CursorSnapshot,
}
impl Default for PaintRuntime {
    fn default() -> Self {
        Self { initialized: false, ob_mode: 0, asset_category: AssetCategory::Invalid,
            has_previous_active_brush_reference: false, last_rake: [0.0; 2],
            last_rake_angle: 0.0, last_stroke_valid: false,
            average_stroke_accum: [0.0; 3], average_stroke_counter: 0,
            brush_rotation: 0.0, draw_anchored: false, anchored_size: 0,
            overlap_factor: 0.0, stroke_active: false, last_location: [0.0; 3],
            last_hit: false, anchored_initial_mouse: [0.0; 2], pixel_radius: 0.0,
            initial_pixel_radius: 0.0, start_pixel_radius: 0.0,
            size_pressure_value: 0.0, tex_mouse: [0.0; 2], mask_tex_mouse: [0.0; 2],
            overlay_flags: 0, tex_snapshot: TexSnapshot::default(),
            cursor_snapshot: CursorSnapshot::default() }
    }
}
impl PaintRuntime {
    pub fn invalidate_overlay_tex(&mut self) {
        self.overlay_flags |= overlay_control_flags::INVALID_TEXTURE_PRIMARY
            | overlay_control_flags::INVALID_TEXTURE_SECONDARY;
    }
    pub fn invalidate_cursor_overlay(&mut self) {
        self.overlay_flags |= overlay_control_flags::INVALID_CURVE;
    }
    pub fn invalidate_overlay_all(&mut self) {
        self.overlay_flags |= overlay_control_flags::INVALID_MASK;
    }
    pub fn get_overlay_flags(&self) -> u8 { self.overlay_flags }
    pub fn reset_overlay_flag(&mut self, flag: u8) { self.overlay_flags &= !flag; }
    pub fn set_overlay_brush_override(&mut self, flag: u8) {
        self.overlay_flags |= flag & overlay_control_flags::OVERRIDE_MASK;
    }
    pub fn stroke_average(&self) -> Option<[f32; 3]> {
        if self.average_stroke_counter == 0 { None } else {
            let n = self.average_stroke_counter as f32;
            Some([self.average_stroke_accum[0]/n, self.average_stroke_accum[1]/n,
                  self.average_stroke_accum[2]/n])
        }
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn modes_and_flags() {
    assert_eq!(AssetCategory::from_paint_mode(PaintMode::Sculpt), AssetCategory::MeshSculpt);
    let mut rt = PaintRuntime::default();
    rt.invalidate_overlay_all();
    assert_eq!(rt.get_overlay_flags() & overlay_control_flags::INVALID_MASK,
               overlay_control_flags::INVALID_MASK);
} }
