//! Internal declarations shared by the legacy Grease Pencil editor
//! files: forward-declared types, the space-conversion record, the two
//! stroke-coordinate helpers, the annotation operator declarations and
//! the paint-mode enum. Declarations only upstream, so this port is
//! the type/table surface plus small pure helpers over it.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/gpencil_intern.hh";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

/// Depth value meaning "no depth sample" (`DEPTH_INVALID`).
pub const DEPTH_INVALID: f32 = 1.0;
/// Chunk size for the grease-pencil session stroke buffer; the total
/// buffer size is always a multiple of this.
pub const GP_STROKE_BUFFER_CHUNK: usize = 2048;

/// Forward-declared upstream types, in header order.
pub const FORWARD_DECLARED: &[&str] = &[
    "Material", "bGPDspoint", "bGPDstroke", "bGPdata", "tGPspoint", "RNG", "ARegion", "Brush",
    "Depsgraph", "Scene", "View2D", "View3D", "ViewDepths", "wmOperatorType", "wmWindow",
    "Object", "ScrArea", "bGPDlayer", "EnumPropertyItem", "PointerRNA", "PropertyRNA",
];

/// Axis-aligned float rectangle (`rctf` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl Rctf {
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> f32 {
        self.ymax - self.ymin
    }
}

/// `GP_SpaceConversion`: everything needed to convert a stroke point
/// into screen space. Pointer fields become presence flags over
/// stand-ins; the sub-rectangle and transform matrix are real data.
#[derive(Debug, Clone, PartialEq)]
pub struct GpSpaceConversion {
    pub has_scene: bool,
    pub has_object: bool,
    pub has_gpd: bool,
    pub has_layer: bool,
    pub has_area: bool,
    pub has_region: bool,
    pub has_view2d: bool,
    /// Camera sub-rectangle within the 3D view, when in camera view.
    pub subrect: Option<Rctf>,
    pub subrect_data: Rctf,
    /// Transform matrix applied to strokes (column-major 4x4).
    pub mat: [[f32; 4]; 4],
}

impl Default for GpSpaceConversion {
    fn default() -> Self {
        Self {
            has_scene: false,
            has_object: false,
            has_gpd: false,
            has_layer: false,
            has_area: false,
            has_region: false,
            has_view2d: false,
            subrect: None,
            subrect_data: Rctf::default(),
            mat: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }
}

impl GpSpaceConversion {
    /// Apply `mat` to a 3D point (`mul_m4_v3` semantics).
    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 3] {
        let m = &self.mat;
        [
            m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
            m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
            m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
        ]
    }
}

/// The two internal stroke-coordinate helpers declared here.
pub const STROKE_COORDINATE_API: &[&str] = &["gpencil_stroke_inside_circle", "gpencil_point_to_xy"];

/// Annotation operator declarations.
pub const ANNOTATION_OPERATOR_DECLS: &[&str] = &[
    "GPENCIL_OT_annotate",
    "GPENCIL_OT_annotation_add",
    "GPENCIL_OT_data_unlink",
    "GPENCIL_OT_layer_annotation_add",
    "GPENCIL_OT_layer_annotation_remove",
    "GPENCIL_OT_layer_annotation_move",
    "GPENCIL_OT_annotation_active_frame_delete",
];

/// `eGPencil_PaintModes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GpencilPaintMode {
    Draw = 0,
    Eraser = 1,
    DrawStraight = 2,
    DrawPoly = 3,
    SetCp = 4,
}

impl GpencilPaintMode {
    pub fn from_value(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Draw,
            1 => Self::Eraser,
            2 => Self::DrawStraight,
            3 => Self::DrawPoly,
            4 => Self::SetCp,
            _ => return None,
        })
    }
    pub fn is_drawing(self) -> bool {
        matches!(self, Self::Draw | Self::DrawStraight | Self::DrawPoly)
    }
}

/// Buffer capacity after ensuring room for `used + 1` points, growing
/// by whole chunks (the rule the sbuffer ensure helper implements).
pub fn sbuffer_capacity_for(used: usize, capacity: usize) -> usize {
    if used + 1 > capacity {
        capacity + GP_STROKE_BUFFER_CHUNK
    } else {
        capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_modes() {
        assert_eq!(DEPTH_INVALID, 1.0);
        assert_eq!(GP_STROKE_BUFFER_CHUNK, 2048);
        assert_eq!(FORWARD_DECLARED.len(), 21);
        assert_eq!(ANNOTATION_OPERATOR_DECLS.len(), 7);
        assert_eq!(GpencilPaintMode::from_value(4), Some(GpencilPaintMode::SetCp));
        assert_eq!(GpencilPaintMode::from_value(5), None);
        assert!(GpencilPaintMode::DrawPoly.is_drawing());
        assert!(!GpencilPaintMode::Eraser.is_drawing());
    }

    #[test]
    fn conversion_identity_and_growth() {
        let gsc = GpSpaceConversion::default();
        assert_eq!(gsc.transform_point([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert_eq!(sbuffer_capacity_for(0, 0), 2048);
        assert_eq!(sbuffer_capacity_for(10, 2048), 2048);
        assert_eq!(sbuffer_capacity_for(2048, 2048), 4096);
    }
}
