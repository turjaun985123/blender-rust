//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/grease_pencil_io.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/grease_pencil_io.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: context/region/view3d/scene types replaced by stand-in ids; SVG/PDF entry points behind GreasePencilIoProvider trait";

/// Stand-in IO context. Upstream the constructor derives scene and
/// depsgraph from the Blender context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IoContext {
    pub reports: Option<u64>,
    pub context: u64,
    pub region: Option<u64>,
    pub view3d: Option<u64>,
    pub region_view3d: Option<u64>,
    pub scene: Option<u64>,
    pub depsgraph: Option<u64>,
}
impl IoContext {
    pub fn new(
        context: u64, region: Option<u64>, view3d: Option<u64>,
        region_view3d: Option<u64>, reports: Option<u64>,
        scene: Option<u64>, depsgraph: Option<u64>,
    ) -> Self {
        Self { reports, context, region, view3d, region_view3d, scene, depsgraph }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImportParams {
    pub scale: f32,
    pub frame_number: i32,
    pub resolution: i32,
    pub use_scene_unit: bool,
    pub recenter_bounds: bool,
}
impl Default for ImportParams {
    fn default() -> Self {
        Self {
            scale: 1.0, frame_number: 1, resolution: 10,
            use_scene_unit: false, recenter_bounds: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ExportStatus {
    Ok = 0,
    NoFramesSelected = 1,
    InvalidActiveObjectType = 2,
    FileWriteError = 3,
    UnknownError = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectMode { Active = 0, Selected = 1, Visible = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FrameMode { Active = 0, Selected = 1, Scene = 2 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExportParams {
    pub object: Option<u64>,
    pub select_mode: SelectMode,
    pub frame_mode: FrameMode,
    pub export_stroke_materials: bool,
    pub export_fill_materials: bool,
    /// Clip drawings to camera size when exporting in camera view.
    pub use_clip_camera: bool,
    /// Enforce uniform stroke width by averaging radius.
    pub use_uniform_width: bool,
    /// Outline resample distance; disabled if zero.
    pub outline_resample_length: f32,
}
impl Default for ExportParams {
    fn default() -> Self {
        Self {
            object: None,
            select_mode: SelectMode::Active,
            frame_mode: FrameMode::Active,
            export_stroke_materials: true,
            export_fill_materials: true,
            use_clip_camera: false,
            use_uniform_width: false,
            outline_resample_length: 0.0,
        }
    }
}

/// SVG/PDF import/export entry points.
pub trait GreasePencilIoProvider {
    fn import_svg(&mut self, context: &IoContext, params: &ImportParams, filepath: &str) -> bool;
    fn export_svg(
        &mut self, context: &IoContext, params: &ExportParams, scene: u64, filepath: &str,
    ) -> ExportStatus;
    fn export_pdf(
        &mut self, context: &IoContext, params: &ExportParams, scene: u64, filepath: &str,
    ) -> bool;
}
