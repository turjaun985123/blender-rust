//! Rust port of `source/blender/nodes/intern/compositor_gizmos.cc`
//! (upstream 7d892b4e). Viewport/backdrop gizmos for compositor nodes
//! (box/ellipse mask, crop, glare, corner pin, split, viewer backdrop,
//! translate, transform, scale): visibility polls, matrix-space math,
//! and socket-value <-> gizmo conversions. Gizmo objects are stand-in
//! records; constants and conversion arithmetic mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/compositor_gizmos.cc";
pub const ORIGINAL_LINES: u32 = 2114;
pub const STATUS: &str =
    "written-partial: real wmGizmo creation/drawing and RNA property binding omitted (state/conversion stand-ins)";

pub const GIZMO_NODE_DEFAULT_DIMS: [f32; 2] = [64.0, 64.0];
pub const SPLIT_FALLBACK_DIMS: [f32; 2] = [1000.0, 1000.0];
/// Move-gizmo scale basis for glare/corner-pin handles.
pub const MOVE_GIZMO_SCALE_BASIS: f32 = 0.05 / 75.0;
pub const SPLIT_GIZMO_WIDTH: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoNodeKind {
    BoxMask,
    Crop,
    EllipseMask,
    Glare,
    CornerPin,
    Split,
    Translate,
    Transform,
    Scale,
    Viewer,
}

impl GizmoNodeKind {
    pub fn idname(self) -> &'static str {
        match self {
            GizmoNodeKind::BoxMask => "CompositorNodeBoxMask",
            GizmoNodeKind::Crop => "CompositorNodeCrop",
            GizmoNodeKind::EllipseMask => "CompositorNodeEllipseMask",
            GizmoNodeKind::Glare => "CompositorNodeGlare",
            GizmoNodeKind::CornerPin => "CompositorNodeCornerPin",
            GizmoNodeKind::Split => "CompositorNodeSplit",
            GizmoNodeKind::Translate => "CompositorNodeTranslate",
            GizmoNodeKind::Transform => "CompositorNodeTransform",
            GizmoNodeKind::Scale => "CompositorNodeScale",
            GizmoNodeKind::Viewer => "CompositorNodeViewer",
        }
    }

    pub fn from_idname(idname: &str) -> Option<Self> {
        [
            GizmoNodeKind::BoxMask,
            GizmoNodeKind::Crop,
            GizmoNodeKind::EllipseMask,
            GizmoNodeKind::Glare,
            GizmoNodeKind::CornerPin,
            GizmoNodeKind::Split,
            GizmoNodeKind::Translate,
            GizmoNodeKind::Transform,
            GizmoNodeKind::Scale,
            GizmoNodeKind::Viewer,
        ]
        .into_iter()
        .find(|kind| kind.idname() == idname)
    }

    /// Gizmo type created in each group's setup.
    pub fn gizmo_type(self) -> &'static str {
        match self {
            GizmoNodeKind::BoxMask
            | GizmoNodeKind::Crop
            | GizmoNodeKind::EllipseMask
            | GizmoNodeKind::Split
            | GizmoNodeKind::Scale
            | GizmoNodeKind::Transform => "GIZMO_GT_cage_2d",
            GizmoNodeKind::Glare
            | GizmoNodeKind::CornerPin
            | GizmoNodeKind::Translate
            | GizmoNodeKind::Viewer => "GIZMO_GT_move_3d",
        }
    }

    /// Cage transform flags: masks rotate, crop/split do not.
    pub fn cage_transform_flags(self) -> &'static [&'static str] {
        match self {
            GizmoNodeKind::BoxMask | GizmoNodeKind::EllipseMask => {
                &["TRANSLATE", "ROTATE", "SCALE"]
            }
            GizmoNodeKind::Crop => &["TRANSLATE", "SCALE"],
            _ => &[],
        }
    }
}

pub fn node_has_gizmo(idname: &str) -> bool {
    GizmoNodeKind::from_idname(idname).is_some()
}

/// Image dims, or the fallback when there is no valid image (avoids
/// dividing by zero dims).
pub fn safe_calc_dims(image_dims: Option<[i32; 2]>, fallback: [f32; 2]) -> [f32; 2] {
    match image_dims {
        Some([x, y]) if x > 0 && y > 0 => [x as f32, y as f32],
        _ => fallback,
    }
}

/// Matrix-space basis/origin with image dims (columns 0, 1 and origin).
pub fn matrix_space_with_image_dims(
    region_size: [f32; 2],
    zoom: f32,
    space_offset: [f32; 2],
    image_dims: [f32; 2],
    image_offset: [f32; 2],
) -> ([f32; 2], [f32; 2]) {
    let basis = [zoom * image_dims[0], zoom * image_dims[1]];
    let origin = [
        region_size[0] / 2.0 + space_offset[0]
            - ((image_dims[0] / 2.0 - image_offset[0] + 0.5) * zoom),
        region_size[1] / 2.0 + space_offset[1]
            - ((image_dims[1] / 2.0 - image_offset[1] + 0.5) * zoom),
    ];
    (basis, origin)
}

pub fn matrix_space(
    region_size: [f32; 2],
    zoom: f32,
    offset: [f32; 2],
) -> ([f32; 2], [f32; 2]) {
    (
        [zoom, zoom],
        [
            region_size[0] / 2.0 - offset[0] - 0.5 * zoom,
            region_size[1] / 2.0 - offset[1] - 0.5 * zoom,
        ],
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeSpaceState {
    pub backdrop_shown: bool,
    pub is_compositor_tree: bool,
    pub gizmo_hide: bool,
    pub gizmo_hide_active_node: bool,
}

pub fn node_gizmo_set_visible(state: NodeSpaceState) -> bool {
    state.backdrop_shown
        && state.is_compositor_tree
        && !state.gizmo_hide
        && !state.gizmo_hide_active_node
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageSpaceState {
    /// SI_MODE_VIEW or SI_MODE_MASK.
    pub view_or_mask_mode: bool,
    pub gizmo_hide_active_node: bool,
    pub image_is_viewer_composite: bool,
}

pub fn image_gizmo_set_visible(state: ImageSpaceState) -> bool {
    state.view_or_mask_mode && !state.gizmo_hide_active_node && state.image_is_viewer_composite
}

/// Poll: gizmo set visible and the active node is of the gizmo's type.
pub fn gizmo_poll(set_visible: bool, active_node_idname: Option<&str>, kind: GizmoNodeKind) -> bool {
    set_visible && active_node_idname == Some(kind.idname())
}

/// Syncing from the eval log is skipped while interacting (the log is
/// cleared at the start of each compositor evaluation).
pub fn should_sync_from_log(interacting: bool, evaluated_gizmo_node: bool) -> bool {
    !interacting && evaluated_gizmo_node
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBoxState {
    pub dims: [f32; 2],
    pub offset: [f32; 2],
    pub pixel_size: [f32; 2],
    pub hidden: bool,
}

impl Default for BBoxState {
    fn default() -> Self {
        Self {
            dims: GIZMO_NODE_DEFAULT_DIMS,
            offset: [0.0, 0.0],
            pixel_size: [1.0, 1.0],
            hidden: false,
        }
    }
}

impl BBoxState {
    /// Refresh from the input image log; hidden without a valid node.
    pub fn refresh(&mut self, image_dims: Option<[i32; 2]>, fallback: [f32; 2]) {
        self.dims = safe_calc_dims(image_dims, fallback);
        self.offset = [0.0, 0.0];
        self.hidden = false;
    }
}

/// Crop rect (x, y, width, height in pixels) from node inputs.
pub fn crop_rect_from_inputs(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    pixel_size: [f32; 2],
) -> [f32; 4] {
    let xmin = x as f32 * pixel_size[0];
    let ymin = y as f32 * pixel_size[1];
    [
        xmin,
        ymin,
        xmin + width as f32 * pixel_size[0],
        ymin + height as f32 * pixel_size[1],
    ]
}

/// Back to integer node inputs (rounded), undoing pixel size.
pub fn crop_inputs_from_rect(rect: [f32; 4], pixel_size: [f32; 2]) -> [i32; 4] {
    let xmin = rect[0] / pixel_size[0];
    let ymin = rect[1] / pixel_size[1];
    let width = (rect[2] - rect[0]) / pixel_size[0];
    let height = (rect[3] - rect[1]) / pixel_size[1];
    [
        xmin.round() as i32,
        ymin.round() as i32,
        width.round() as i32,
        height.round() as i32,
    ]
}

/// Rect center in gizmo matrix space: (center - 0.5) * dims.
pub fn rect_center_matrix_origin(rect: [f32; 4], dims: [f32; 2]) -> [f32; 2] {
    let center = [(rect[0] + rect[2]) / 2.0, (rect[1] + rect[3]) / 2.0];
    [(center[0] - 0.5) * dims[0], (center[1] - 0.5) * dims[1]]
}

/// Split position: normalized pos to gizmo offset and back, clamped to
/// the image dims.
pub fn split_offset_from_pos(pos: [f32; 2], dims: [f32; 2], offset: [f32; 2]) -> [f32; 3] {
    [
        (pos[0] - 0.5) * dims[0] + offset[0],
        (pos[1] - 0.5) * dims[1] + offset[1],
        0.0,
    ]
}

pub fn split_pos_from_offset(gizmo_offset: [f32; 2], dims: [f32; 2], offset: [f32; 2]) -> [f32; 2] {
    [
        ((gizmo_offset[0] - offset[0]) / dims[0] + 0.5).clamp(0.0, 1.0),
        ((gizmo_offset[1] - offset[1]) / dims[1] + 0.5).clamp(0.0, 1.0),
    ]
}

/// Translate gizmo offset from X/Y inputs and back.
pub fn translate_offset_get(x: f32, y: f32, state: &BBoxState) -> [f32; 3] {
    [
        x * state.pixel_size[0] + state.offset[0],
        y * state.pixel_size[1] + state.offset[1],
        0.0,
    ]
}

pub fn translate_offset_set(gizmo_offset: [f32; 2], state: &BBoxState) -> [f32; 2] {
    [
        (gizmo_offset[0] - state.offset[0]) / state.pixel_size[0],
        (gizmo_offset[1] - state.offset[1]) / state.pixel_size[1],
    ]
}

/// Scale node: absolute type converts through dims/pixel size.
pub fn scale_gizmo_get(
    value: [f32; 2],
    is_absolute: bool,
    dims: [f32; 2],
    pixel_size: [f32; 2],
) -> [f32; 2] {
    if is_absolute {
        [value[0] * pixel_size[0] / dims[0], value[1] * pixel_size[1] / dims[1]]
    } else {
        value
    }
}

pub fn scale_gizmo_set(
    scale: [f32; 2],
    is_absolute: bool,
    dims: [f32; 2],
    pixel_size: [f32; 2],
) -> [f32; 2] {
    if is_absolute {
        [scale[0] * dims[0] / pixel_size[0], scale[1] * dims[1] / pixel_size[1]]
    } else {
        scale
    }
}

/// Transform gizmo offset is rotated/scaled by the node transform
/// (stand-in: 2D rotation by `angle` radians).
pub fn transformed_offset(offset: [f32; 2], angle: f32, scale: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    let scaled = [offset[0] * scale[0], offset[1] * scale[1]];
    [scaled[0] * cos - scaled[1] * sin, scaled[0] * sin + scaled[1] * cos]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gizmo_node_table() {
        assert!(node_has_gizmo("CompositorNodeBoxMask"));
        assert!(node_has_gizmo("CompositorNodeViewer"));
        assert!(!node_has_gizmo("CompositorNodeBlur"));
        assert_eq!(GizmoNodeKind::Glare.gizmo_type(), "GIZMO_GT_move_3d");
        assert_eq!(
            GizmoNodeKind::BoxMask.cage_transform_flags(),
            &["TRANSLATE", "ROTATE", "SCALE"]
        );
    }

    #[test]
    fn dims_fallback() {
        assert_eq!(safe_calc_dims(Some([1920, 1080]), GIZMO_NODE_DEFAULT_DIMS), [1920.0, 1080.0]);
        assert_eq!(safe_calc_dims(None, GIZMO_NODE_DEFAULT_DIMS), [64.0, 64.0]);
        assert_eq!(safe_calc_dims(Some([0, 10]), SPLIT_FALLBACK_DIMS), [1000.0, 1000.0]);
    }

    #[test]
    fn crop_round_trip() {
        let rect = crop_rect_from_inputs(10, 20, 100, 50, [2.0, 2.0]);
        assert_eq!(rect, [20.0, 40.0, 220.0, 140.0]);
        assert_eq!(crop_inputs_from_rect(rect, [2.0, 2.0]), [10, 20, 100, 50]);
    }

    #[test]
    fn polls_and_scale() {
        assert!(gizmo_poll(true, Some("CompositorNodeCrop"), GizmoNodeKind::Crop));
        assert!(!gizmo_poll(false, Some("CompositorNodeCrop"), GizmoNodeKind::Crop));
        let scale = scale_gizmo_get([200.0, 100.0], true, [1000.0, 500.0], [1.0, 1.0]);
        assert_eq!(scale, [0.2, 0.2]);
        assert_eq!(
            scale_gizmo_set(scale, true, [1000.0, 500.0], [1.0, 1.0]),
            [200.0, 100.0]
        );
    }
}
