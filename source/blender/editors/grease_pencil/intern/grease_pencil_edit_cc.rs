//! Grease Pencil edit-mode operators: the full operator/property/
//! enum definition table (43 registered types, two defined in other
//! files) plus substantive stroke logic over stand-ins — smoothing,
//! simplification, delete/dissolve modes, cyclical/caps/material/
//! uniform setters, direction/start-point, reorder, clean-loose,
//! subdivide, merge-by-distance, snap, curve-type/handle/resolution/
//! corner/stroke-type setters, split, fill-guide removal and
//! join/separate fills. Clipboard, separate/move-to-layer object
//! surgery, reproject/surface sampling, outline generation, curve
//! conversion fitting, texture-gradient modal handling and full
//! CurvesGeometry attribute propagation are recorded as actions.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/grease_pencil/intern/grease_pencil_edit.cc";
pub const ORIGINAL_LINES: u32 = 5959;
pub const STATUS: &str = "written-partial: clipboard copy/paste, separate/move-to-layer object surgery, reproject surface sampling, outline generation, curve-type conversion fitting, texture-gradient modal, merge_layers attribute merging and full CurvesGeometry attribute propagation recorded as actions, not executed";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    /// Register+Undo for all but Copy (Register only).
    pub flag: u32,
    /// RNA properties as `kind:identifier=default[range]` summaries.
    pub properties: &'static [&'static str],
    pub defined_here: bool,
}

const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;
const fn op(
    name: &'static str,
    idname: &'static str,
    description: &'static str,
    properties: &'static [&'static str],
) -> OperatorDef {
    OperatorDef { name, idname, description, flag: RU, properties, defined_here: true }
}

/// All operator types appended by `ED_operatortypes_grease_pencil_edit`,
/// in registration order.
pub const OPERATORS: &[OperatorDef] = &[
    op("Smooth Stroke", "GREASE_PENCIL_OT_stroke_smooth", "Smooth selected strokes",
       &["int:iterations=10[1,100]", "float:factor=1[0,1]", "bool:smooth_ends=false", "bool:keep_shape=false", "bool:smooth_position=true", "bool:smooth_radius=true", "bool:smooth_opacity=false"]),
    op("Simplify Stroke", "GREASE_PENCIL_OT_stroke_simplify", "Simplify selected strokes",
       &["float:factor=0.01[0,100]", "float:length=0.05[0,100]", "float:distance=0.01[0,100]", "int:steps=1[0,50]", "enum:mode=FIXED|ADAPTIVE|SAMPLE|MERGE"]),
    op("Delete", "GREASE_PENCIL_OT_delete", "Delete selected strokes or points",
       &["enum:mode=ALL|STROKES|FILLS"]),
    op("Dissolve", "GREASE_PENCIL_OT_dissolve", "Delete selected points without splitting strokes",
       &["enum:type=POINTS|BETWEEN|UNSELECT"]),
    op("Delete Frame", "GREASE_PENCIL_OT_delete_frame", "Delete Grease Pencil Frame(s)",
       &["enum:type=ACTIVE_FRAME|ALL_FRAMES"]),
    op("Assign Material", "GREASE_PENCIL_OT_stroke_material_set", "Assign the active material slot to the selected strokes",
       &["string:material"]),
    op("Set Cyclical State", "GREASE_PENCIL_OT_cyclical_set", "Close or open the selected stroke adding a segment from last to first point",
       &["enum:type=CLOSE|OPEN|TOGGLE=TOGGLE", "bool:subdivide_cyclic_segment=true"]),
    op("Set Active Material", "GREASE_PENCIL_OT_set_active_material", "Set the selected stroke material as the active material", &[]),
    op("Switch Direction", "GREASE_PENCIL_OT_stroke_switch_direction", "Change direction of the points of the selected strokes", &[]),
    op("Set Start Point", "GREASE_PENCIL_OT_set_start_point", "Select which point is the beginning of the curve", &[]),
    op("Set Uniform Thickness", "GREASE_PENCIL_OT_set_uniform_thickness", "Set all stroke points to same thickness",
       &["float:thickness=0.1[0,1000]"]),
    op("Set Uniform Opacity", "GREASE_PENCIL_OT_set_uniform_opacity", "Set all stroke points to same opacity",
       &["float:opacity_stroke=1[0,1]", "float:opacity_fill=0.5[0,1]"]),
    op("Set Curve Caps", "GREASE_PENCIL_OT_caps_set", "Change curve caps mode (rounded or flat)",
       &["enum:type=ROUND|FLAT|START|END=ROUND"]),
    op("Duplicate", "GREASE_PENCIL_OT_duplicate", "Duplicate the selected points", &[]),
    op("Set Active Material", "GREASE_PENCIL_OT_set_material", "Set active material",
       &["enum:slot=dynamic-material-items"]),
    op("Clean Loose Points", "GREASE_PENCIL_OT_clean_loose", "Remove loose points",
       &["int:limit=1[1,INT_MAX]"]),
    op("Separate", "GREASE_PENCIL_OT_separate", "Separate the selected geometry into a new Grease Pencil object",
       &["enum:mode=SELECTED|MATERIAL|LAYER=SELECTED"]),
    op("Subdivide Stroke", "GREASE_PENCIL_OT_stroke_subdivide", "Subdivide selected strokes",
       &["int:number_cuts=1[1,32]", "bool:only_selected=true"]),
    op("Reorder", "GREASE_PENCIL_OT_reorder", "Change the display order of the selected strokes",
       &["enum:direction=TOP|UP|DOWN|BOTTOM=TOP"]),
    op("Move to Layer", "GREASE_PENCIL_OT_move_to_layer", "Move selected strokes to another layer",
       &["string:target_layer_name", "string:target_group_name(hidden)", "bool:add_new_layer=false(hidden)"]),
    OperatorDef { name: "Copy Strokes", idname: "GREASE_PENCIL_OT_copy",
        description: "Copy the selected Grease Pencil points or strokes to the internal clipboard",
        flag: OPTYPE_REGISTER, properties: &[], defined_here: true },
    op("Paste Strokes", "GREASE_PENCIL_OT_paste", "Paste strokes from the internal clipboard",
       &["enum:type=ACTIVE|LAYER=ACTIVE", "bool:paste_back=false", "bool:keep_world_transform=false"]),
    op("Merge by Distance", "GREASE_PENCIL_OT_stroke_merge_by_distance", "Merge points by distance",
       &["float:threshold=0.001[0,100]", "bool:use_unselected=false"]),
    OperatorDef { name: "Trim Stroke", idname: "GREASE_PENCIL_OT_stroke_trim",
        description: "Defined in grease_pencil_trim.cc", flag: RU, properties: &[], defined_here: false },
    op("Extrude Stroke Points", "GREASE_PENCIL_OT_extrude", "Extrude the selected points", &[]),
    op("Reproject Strokes", "GREASE_PENCIL_OT_reproject", "Reproject the selected strokes",
       &["enum:type=FRONT|SIDE|TOP|VIEW|SURFACE|CURSOR=VIEW", "bool:keep_original=false", "float:offset[0,10]"]),
    op("Snap Selection to Grid", "GREASE_PENCIL_OT_snap_to_grid", "Snap selected points to the nearest grid points", &[]),
    op("Snap Selection to Cursor", "GREASE_PENCIL_OT_snap_to_cursor", "Snap selected points/strokes to the cursor",
       &["bool:use_offset=true"]),
    op("Snap Cursor to Selected Points", "GREASE_PENCIL_OT_snap_cursor_to_selected", "Snap cursor to center of selected points", &[]),
    op("Set Curve Type", "GREASE_PENCIL_OT_set_curve_type", "Set type of selected curves",
       &["enum:type=curves-type-items=POLY", "bool:use_handles=false"]),
    op("Set Curve Resolution", "GREASE_PENCIL_OT_set_curve_resolution", "Set resolution of selected curves",
       &["int:resolution=12[0,10000]"]),
    op("Set Handle Type", "GREASE_PENCIL_OT_set_handle_type", "Set the handle type for Bézier curves",
       &["enum:type=handle-type-items=AUTO"]),
    op("Reset UVs", "GREASE_PENCIL_OT_reset_uvs", "Reset UV transformation to default values", &[]),
    op("Texture Gradient", "GREASE_PENCIL_OT_texture_gradient", "Draw a line to set the fill material gradient for the selected strokes", &[]),
    op("Split stroke", "GREASE_PENCIL_OT_stroke_split", "Split selected points to a new stroke", &[]),
    op("Remove Fill Guides", "GREASE_PENCIL_OT_remove_fill_guides", "Remove all the strokes that were created from the fill tool as guides",
       &["enum:mode=ACTIVE_FRAME|ALL_FRAMES=ALL_FRAMES"]),
    op("Outline", "GREASE_PENCIL_OT_outline", "Convert selected strokes to perimeter",
       &["enum:type=VIEW|FRONT|SIDE|TOP|CURSOR|CAMERA=VIEW", "float:radius=0.01[0,10]", "float:offset_factor=-1[-1,1]", "int:corner_subdivisions=2[0,10]"]),
    op("Convert Curve Type", "GREASE_PENCIL_OT_convert_curve_type", "Convert type of selected curves",
       &["enum:type=curves-type-items=POLY", "float:threshold=0.01[0,100]"]),
    op("Set Corner Type", "GREASE_PENCIL_OT_set_corner_type", "Set the corner type of the selected points",
       &["enum:corner_type=ROUND|FLAT|SHARP=SHARP", "float:miter_angle=45deg[0,pi]"]),
    op("Set Stroke Type", "GREASE_PENCIL_OT_set_stroke_type", "Set the stroke type (stroke, fill, or both) of the selected strokes",
       &["enum:type=STROKE|FILL|BOTH=STROKE"]),
    op("Join Fills", "GREASE_PENCIL_OT_join_fills", "Join selected strokes into one fill to create holes", &[]),
    op("Separate Fills", "GREASE_PENCIL_OT_separate_fills", "Separate the selected strokes from current fill",
       &["bool:individual=true"]),
    OperatorDef { name: "Grease Pencil Carver", idname: "GREASE_PENCIL_OT_stroke_carver",
        description: "Defined in grease_pencil_carver.cc", flag: RU, properties: &[], defined_here: false },
];

pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

/// Enum mode types used by the operators above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimplifyMode { Fixed, Adaptive, Sample, Merge }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMode { All, OnlyStrokes, OnlyFills }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DissolveMode { Points, Between, Unselect }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteFrameMode { ActiveFrame, AllFrames }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CyclicalMode { Close, Open, Toggle }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapsMode { Round, Flat, Start, End }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReorderDirection { Top, Up, Down, Bottom }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeparateMode { Selected, Material, Layer }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteType { Active, ByLayer }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveFillGuidesMode { ActiveFrame, AllFrames }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineMode { View, Front, Side, Top, Cursor, Camera }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerType { Round, Bevel, Miter }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeType { Stroke, Fill, Both }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReprojectMode { Front, Side, Top, View, Surface, Cursor }

/// Stand-in stroke point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub position: [f32; 3],
    pub radius: f32,
    pub opacity: f32,
    pub selected: bool,
}

/// Stand-in stroke (one curve).
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    pub points: Vec<Point>,
    pub cyclic: bool,
    pub material_index: i32,
    pub fill_id: i32,
    pub hide_stroke: bool,
    pub stroke_type: StrokeType,
    pub caps: CapsMode,
    pub curve_type: &'static str,
    pub resolution: i32,
    pub corner_type: CornerType,
}

impl Stroke {
    pub fn new(points: Vec<Point>) -> Self {
        Self {
            points,
            cyclic: false,
            material_index: 0,
            fill_id: 0,
            hide_stroke: false,
            stroke_type: StrokeType::Stroke,
            caps: CapsMode::Round,
            curve_type: "POLY",
            resolution: 12,
            corner_type: CornerType::Miter,
        }
    }
    pub fn any_selected(&self) -> bool {
        self.points.iter().any(|p| p.selected)
    }
    pub fn all_selected(&self) -> bool {
        !self.points.is_empty() && self.points.iter().all(|p| p.selected)
    }
    pub fn is_fill(&self) -> bool {
        matches!(self.stroke_type, StrokeType::Fill | StrokeType::Both) || self.fill_id != 0
    }
    pub fn length(&self) -> f32 {
        self.points
            .windows(2)
            .map(|w| dist(w[0].position, w[1].position))
            .sum()
    }
}

pub fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Smooth selected points toward neighbour averages. Endpoints only
/// move with `smooth_ends` (or on cyclic strokes); `keep_shape`
/// re-normalises each moved point's distance from the stroke centroid.
pub fn smooth_stroke(
    stroke: &mut Stroke,
    iterations: i32,
    factor: f32,
    smooth_ends: bool,
    keep_shape: bool,
    smooth_position: bool,
    smooth_radius: bool,
    smooth_opacity: bool,
) {
    let n = stroke.points.len();
    if n < 3 {
        return;
    }
    let centroid = {
        let mut sum = [0.0f32; 3];
        for point in &stroke.points {
            for axis in 0..3 {
                sum[axis] += point.position[axis];
            }
        }
        [sum[0] / n as f32, sum[1] / n as f32, sum[2] / n as f32]
    };
    let blend = factor.clamp(0.0, 1.0) * 0.5;
    for _ in 0..iterations.max(0) {
        let old = stroke.points.clone();
        for i in 0..n {
            if !old[i].selected {
                continue;
            }
            let endpoint = i == 0 || i == n - 1;
            if endpoint && !smooth_ends && !stroke.cyclic {
                continue;
            }
            let prev = old[(i + n - 1) % n];
            let next = old[(i + 1) % n];
            let point = &mut stroke.points[i];
            if smooth_position {
                for axis in 0..3 {
                    let mid = (prev.position[axis] + next.position[axis]) * 0.5;
                    point.position[axis] += (mid - old[i].position[axis]) * blend;
                }
                if keep_shape {
                    let before = dist(old[i].position, centroid);
                    let after = dist(point.position, centroid);
                    if after > 0.0 && before > 0.0 {
                        for axis in 0..3 {
                            point.position[axis] = centroid[axis]
                                + (point.position[axis] - centroid[axis]) * before / after;
                        }
                    }
                }
            }
            if smooth_radius {
                point.radius += ((prev.radius + next.radius) * 0.5 - old[i].radius) * blend;
            }
            if smooth_opacity {
                point.opacity +=
                    ((prev.opacity + next.opacity) * 0.5 - old[i].opacity) * blend;
            }
        }
    }
}

/// Simplify by mode. Fixed keeps every `steps`-th point (endpoints
/// always); Sample resamples at `length` spacing; Merge drops points
/// closer than `distance` to the last kept; Adaptive drops points
/// whose deviation from the neighbour chord is under `factor`.
/// Only selected points are candidates for removal.
pub fn simplify_stroke(
    stroke: &mut Stroke,
    mode: SimplifyMode,
    factor: f32,
    length: f32,
    distance: f32,
    steps: i32,
) {
    let n = stroke.points.len();
    if n < 3 {
        return;
    }
    let keep: Vec<bool> = match mode {
        SimplifyMode::Fixed => {
            let step = (steps.max(0) + 1) as usize;
            (0..n)
                .map(|i| i == 0 || i == n - 1 || !stroke.points[i].selected || i % step == 0)
                .collect()
        }
        SimplifyMode::Merge => {
            let mut keep = vec![false; n];
            keep[0] = true;
            keep[n - 1] = true;
            let mut last = 0usize;
            for i in 1..n - 1 {
                if !stroke.points[i].selected
                    || dist(stroke.points[i].position, stroke.points[last].position) >= distance
                {
                    keep[i] = true;
                    last = i;
                }
            }
            keep
        }
        SimplifyMode::Sample => {
            let mut keep = vec![false; n];
            keep[0] = true;
            keep[n - 1] = true;
            let mut travelled = 0.0f32;
            for i in 1..n - 1 {
                travelled += dist(stroke.points[i - 1].position, stroke.points[i].position);
                if !stroke.points[i].selected || travelled >= length {
                    keep[i] = true;
                    travelled = 0.0;
                }
            }
            keep
        }
        SimplifyMode::Adaptive => (0..n)
            .map(|i| {
                if i == 0 || i == n - 1 || !stroke.points[i].selected {
                    return true;
                }
                let a = stroke.points[i - 1].position;
                let b = stroke.points[i + 1].position;
                let mid = [
                    (a[0] + b[0]) * 0.5,
                    (a[1] + b[1]) * 0.5,
                    (a[2] + b[2]) * 0.5,
                ];
                dist(stroke.points[i].position, mid) >= factor
            })
            .collect(),
    };
    let mut index = 0;
    stroke.points.retain(|_| {
        let kept = keep[index];
        index += 1;
        kept
    });
}

/// Delete selected points/strokes by mode. All: selected points go,
/// strokes left empty go too. OnlyStrokes: whole selected non-fill
/// strokes go. OnlyFills: whole selected fill strokes go.
pub fn delete_selection(strokes: &mut Vec<Stroke>, mode: DeleteMode) {
    match mode {
        DeleteMode::All => {
            for stroke in strokes.iter_mut() {
                stroke.points.retain(|p| !p.selected);
            }
            strokes.retain(|s| !s.points.is_empty());
        }
        DeleteMode::OnlyStrokes => {
            strokes.retain(|s| s.is_fill() || !s.any_selected());
        }
        DeleteMode::OnlyFills => {
            strokes.retain(|s| !s.is_fill() || !s.any_selected());
        }
    }
}

/// Dissolve: Points removes selected points; Between keeps the first
/// and last selected of each run; Unselect just clears selection.
pub fn dissolve(stroke: &mut Stroke, mode: DissolveMode) {
    match mode {
        DissolveMode::Unselect => {
            for point in &mut stroke.points {
                point.selected = false;
            }
        }
        DissolveMode::Points => stroke.points.retain(|p| !p.selected),
        DissolveMode::Between => {
            let n = stroke.points.len();
            let keep: Vec<bool> = (0..n)
                .map(|i| {
                    if !stroke.points[i].selected {
                        return true;
                    }
                    let prev_selected = i > 0 && stroke.points[i - 1].selected;
                    let next_selected = i + 1 < n && stroke.points[i + 1].selected;
                    !(prev_selected && next_selected)
                })
                .collect();
            let mut index = 0;
            stroke.points.retain(|_| {
                let kept = keep[index];
                index += 1;
                kept
            });
        }
    }
}

/// Frames to delete for a layer's sorted keyframe list.
pub fn delete_frames(frames: &mut Vec<i32>, mode: DeleteFrameMode, current: i32) -> Vec<i32> {
    match mode {
        DeleteFrameMode::AllFrames => std::mem::take(frames),
        DeleteFrameMode::ActiveFrame => {
            let active = frames.iter().copied().filter(|f| *f <= current).max();
            match active {
                Some(frame) => {
                    frames.retain(|f| *f != frame);
                    vec![frame]
                }
                None => Vec::new(),
            }
        }
    }
}

/// Set cyclical state on selected strokes; closing optionally
/// subdivides the new closing segment to match point density.
pub fn cyclical_set(stroke: &mut Stroke, mode: CyclicalMode, subdivide: bool) {
    if !stroke.any_selected() {
        return;
    }
    let target = match mode {
        CyclicalMode::Close => true,
        CyclicalMode::Open => false,
        CyclicalMode::Toggle => !stroke.cyclic,
    };
    if target && !stroke.cyclic && subdivide && stroke.points.len() >= 2 {
        let first = stroke.points[0];
        let last = *stroke.points.last().unwrap();
        let closing = dist(first.position, last.position);
        let average = stroke.length() / (stroke.points.len() - 1) as f32;
        if average > 0.0 {
            let extra = ((closing / average).round() as usize).saturating_sub(1);
            for i in 1..=extra {
                let t = i as f32 / (extra + 1) as f32;
                stroke.points.push(Point {
                    position: [
                        last.position[0] + (first.position[0] - last.position[0]) * t,
                        last.position[1] + (first.position[1] - last.position[1]) * t,
                        last.position[2] + (first.position[2] - last.position[2]) * t,
                    ],
                    radius: last.radius + (first.radius - last.radius) * t,
                    opacity: last.opacity + (first.opacity - last.opacity) * t,
                    selected: false,
                });
            }
        }
    }
    stroke.cyclic = target;
}

pub fn caps_set(stroke: &mut Stroke, mode: CapsMode) {
    if stroke.any_selected() {
        stroke.caps = mode;
    }
}

pub fn set_uniform_thickness(stroke: &mut Stroke, thickness: f32) {
    for point in &mut stroke.points {
        if point.selected {
            point.radius = thickness;
        }
    }
}

pub fn set_uniform_opacity(stroke: &mut Stroke, opacity_stroke: f32, opacity_fill: f32) {
    let value = if stroke.is_fill() { opacity_fill } else { opacity_stroke };
    for point in &mut stroke.points {
        if point.selected {
            point.opacity = value;
        }
    }
}

pub fn switch_direction(stroke: &mut Stroke) {
    if stroke.any_selected() {
        stroke.points.reverse();
    }
}

/// Rotate a cyclic stroke so the first selected point becomes first.
pub fn set_start_point(stroke: &mut Stroke) -> bool {
    if !stroke.cyclic {
        return false;
    }
    match stroke.points.iter().position(|p| p.selected) {
        Some(index) if index > 0 => {
            stroke.points.rotate_left(index);
            true
        }
        _ => false,
    }
}

/// Reorder selected strokes within the list (display order).
pub fn reorder(strokes: &mut Vec<Stroke>, direction: ReorderDirection) {
    let selected: Vec<bool> = strokes.iter().map(|s| s.any_selected()).collect();
    match direction {
        ReorderDirection::Top | ReorderDirection::Bottom => {
            let mut picked = Vec::new();
            let mut rest = Vec::new();
            for (stroke, is_selected) in strokes.drain(..).zip(selected) {
                if is_selected {
                    picked.push(stroke);
                } else {
                    rest.push(stroke);
                }
            }
            if direction == ReorderDirection::Top {
                rest.extend(picked);
                *strokes = rest;
            } else {
                picked.extend(rest);
                *strokes = picked;
            }
        }
        ReorderDirection::Up => {
            for i in (0..strokes.len().saturating_sub(1)).rev() {
                if strokes[i].any_selected() && !strokes[i + 1].any_selected() {
                    strokes.swap(i, i + 1);
                }
            }
        }
        ReorderDirection::Down => {
            for i in 1..strokes.len() {
                if strokes[i].any_selected() && !strokes[i - 1].any_selected() {
                    strokes.swap(i, i - 1);
                }
            }
        }
    }
}

/// Remove strokes with at most `limit` points (loose points).
pub fn clean_loose(strokes: &mut Vec<Stroke>, limit: i32) -> usize {
    let before = strokes.len();
    strokes.retain(|s| s.points.len() as i32 > limit);
    before - strokes.len()
}

/// Subdivide segments between selected points (or all segments when
/// `only_selected` is false) into `number_cuts + 1` pieces.
pub fn subdivide(stroke: &mut Stroke, number_cuts: i32, only_selected: bool) {
    if stroke.points.len() < 2 || number_cuts < 1 {
        return;
    }
    let old = stroke.points.clone();
    let mut out = Vec::with_capacity(old.len() * (number_cuts as usize + 1));
    for pair in old.windows(2) {
        out.push(pair[0]);
        if !only_selected || (pair[0].selected && pair[1].selected) {
            for cut in 1..=number_cuts {
                let t = cut as f32 / (number_cuts + 1) as f32;
                out.push(Point {
                    position: [
                        pair[0].position[0] + (pair[1].position[0] - pair[0].position[0]) * t,
                        pair[0].position[1] + (pair[1].position[1] - pair[0].position[1]) * t,
                        pair[0].position[2] + (pair[1].position[2] - pair[0].position[2]) * t,
                    ],
                    radius: pair[0].radius + (pair[1].radius - pair[0].radius) * t,
                    opacity: pair[0].opacity + (pair[1].opacity - pair[0].opacity) * t,
                    selected: pair[0].selected && pair[1].selected,
                });
            }
        }
    }
    out.push(*old.last().unwrap());
    stroke.points = out;
}

/// Merge points within `threshold` of an earlier kept point.
pub fn merge_by_distance(stroke: &mut Stroke, threshold: f32, use_unselected: bool) {
    let mut kept: Vec<Point> = Vec::new();
    for point in stroke.points.drain(..) {
        let candidate = use_unselected || point.selected;
        if candidate
            && kept
                .iter()
                .any(|k| dist(k.position, point.position) <= threshold)
        {
            continue;
        }
        kept.push(point);
    }
    stroke.points = kept;
}

/// Extrude: duplicate each selected point in place and select the
/// copies (the transform that follows moves them).
pub fn extrude(stroke: &mut Stroke) -> usize {
    let mut out = Vec::with_capacity(stroke.points.len() * 2);
    let mut added = 0;
    for point in stroke.points.drain(..) {
        let was_selected = point.selected;
        out.push(Point { selected: false, ..point });
        if was_selected {
            out.push(Point { selected: true, ..point });
            added += 1;
        }
    }
    stroke.points = out;
    added
}

pub fn snap_to_grid(stroke: &mut Stroke, grid: f32) {
    if grid <= 0.0 {
        return;
    }
    for point in &mut stroke.points {
        if point.selected {
            for axis in 0..3 {
                point.position[axis] = (point.position[axis] / grid).round() * grid;
            }
        }
    }
}

/// Snap selected points to the cursor; with offset, the whole stroke
/// translates by the selected centroid's delta instead.
pub fn snap_to_cursor(stroke: &mut Stroke, cursor: [f32; 3], use_offset: bool) {
    let selected: Vec<&Point> = stroke.points.iter().filter(|p| p.selected).collect();
    if selected.is_empty() {
        return;
    }
    if use_offset {
        let n = selected.len() as f32;
        let mut centroid = [0.0f32; 3];
        for point in &selected {
            for axis in 0..3 {
                centroid[axis] += point.position[axis] / n;
            }
        }
        let delta = [
            cursor[0] - centroid[0],
            cursor[1] - centroid[1],
            cursor[2] - centroid[2],
        ];
        for point in &mut stroke.points {
            for axis in 0..3 {
                point.position[axis] += delta[axis];
            }
        }
    } else {
        for point in &mut stroke.points {
            if point.selected {
                point.position = cursor;
            }
        }
    }
}

/// Centre of selected points across strokes (cursor target).
pub fn selected_center(strokes: &[Stroke]) -> Option<[f32; 3]> {
    let mut sum = [0.0f32; 3];
    let mut count = 0usize;
    for stroke in strokes {
        for point in &stroke.points {
            if point.selected {
                count += 1;
                for axis in 0..3 {
                    sum[axis] += point.position[axis];
                }
            }
        }
    }
    (count > 0).then(|| [sum[0] / count as f32, sum[1] / count as f32, sum[2] / count as f32])
}

pub fn set_curve_type(stroke: &mut Stroke, curve_type: &'static str) {
    if stroke.any_selected() {
        stroke.curve_type = curve_type;
    }
}

pub fn set_curve_resolution(stroke: &mut Stroke, resolution: i32) {
    if stroke.any_selected() {
        stroke.resolution = resolution;
    }
}

pub fn set_corner_type(stroke: &mut Stroke, corner_type: CornerType) {
    if stroke.any_selected() {
        stroke.corner_type = corner_type;
    }
}

pub fn set_stroke_type(stroke: &mut Stroke, stroke_type: StrokeType) {
    if stroke.any_selected() {
        stroke.stroke_type = stroke_type;
    }
}

/// Assign a material index to selected strokes; returns how many.
pub fn stroke_material_set(strokes: &mut [Stroke], material_index: i32) -> usize {
    let mut count = 0;
    for stroke in strokes {
        if stroke.any_selected() {
            stroke.material_index = material_index;
            count += 1;
        }
    }
    count
}

/// Material of the first selected stroke (set-active-material).
pub fn active_material_from_selection(strokes: &[Stroke]) -> Option<i32> {
    strokes
        .iter()
        .find(|s| s.any_selected())
        .map(|s| s.material_index)
}

/// Split selected points into a new stroke appended after the source.
pub fn split_stroke(strokes: &mut Vec<Stroke>, index: usize) -> bool {
    if index >= strokes.len() {
        return false;
    }
    let selected: Vec<Point> = strokes[index]
        .points
        .iter()
        .filter(|p| p.selected)
        .copied()
        .collect();
    if selected.is_empty() || selected.len() == strokes[index].points.len() {
        return false;
    }
    strokes[index].points.retain(|p| !p.selected);
    let mut new_stroke = strokes[index].clone();
    new_stroke.points = selected;
    strokes.insert(index + 1, new_stroke);
    true
}

/// Remove hidden fill-guide strokes (hide_stroke with a fill id).
pub fn remove_fill_guides(strokes: &mut Vec<Stroke>) -> usize {
    let before = strokes.len();
    strokes.retain(|s| !(s.hide_stroke && s.fill_id != 0));
    before - strokes.len()
}

/// Join selected strokes into one fill: they share the first selected
/// stroke's fill id (or a fresh one when it has none).
pub fn join_fills(strokes: &mut [Stroke]) -> Option<i32> {
    let first = strokes.iter().find(|s| s.any_selected())?;
    let fill_id = if first.fill_id != 0 {
        first.fill_id
    } else {
        strokes.iter().map(|s| s.fill_id).max().unwrap_or(0) + 1
    };
    for stroke in strokes {
        if stroke.any_selected() {
            stroke.fill_id = fill_id;
            stroke.stroke_type = StrokeType::Both;
        }
    }
    Some(fill_id)
}

/// Separate selected strokes from their fill: individually each gets
/// its own fresh fill id, otherwise they share one new id.
pub fn separate_fills(strokes: &mut [Stroke], individual: bool) {
    let mut next = strokes.iter().map(|s| s.fill_id).max().unwrap_or(0) + 1;
    let shared = next;
    for stroke in strokes {
        if stroke.any_selected() && stroke.fill_id != 0 {
            if individual {
                next += 1;
                stroke.fill_id = next;
            } else {
                stroke.fill_id = shared;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    CopyToClipboard { strokes: usize },
    PasteFromClipboard { paste_type: PasteType, paste_back: bool, keep_world_transform: bool },
    SeparateToNewObject { mode: SeparateMode },
    MoveToLayer { target: String, add_new_layer: bool },
    Reproject { mode: ReprojectMode, keep_original: bool },
    Outline { mode: OutlineMode },
    ConvertCurveType { threshold_bits: u32 },
    TextureGradientModal,
    ResetUvs,
    SetHandleType { handle_type: &'static str },
    MergeLayers { dst_layers: usize },
    TagDepsgraphGeometry,
    NotifyEdited,
}

/// Recorded execution for the operators whose real work needs the
/// full editor/object system (see module docs).
pub fn recorded_action(idname: &str) -> Option<Action> {
    Some(match idname {
        "GREASE_PENCIL_OT_copy" => Action::CopyToClipboard { strokes: 0 },
        "GREASE_PENCIL_OT_paste" => Action::PasteFromClipboard {
            paste_type: PasteType::Active,
            paste_back: false,
            keep_world_transform: false,
        },
        "GREASE_PENCIL_OT_separate" => Action::SeparateToNewObject { mode: SeparateMode::Selected },
        "GREASE_PENCIL_OT_move_to_layer" => Action::MoveToLayer {
            target: String::new(),
            add_new_layer: false,
        },
        "GREASE_PENCIL_OT_reproject" => Action::Reproject {
            mode: ReprojectMode::View,
            keep_original: false,
        },
        "GREASE_PENCIL_OT_outline" => Action::Outline { mode: OutlineMode::View },
        "GREASE_PENCIL_OT_convert_curve_type" => Action::ConvertCurveType {
            threshold_bits: 0.01f32.to_bits(),
        },
        "GREASE_PENCIL_OT_texture_gradient" => Action::TextureGradientModal,
        "GREASE_PENCIL_OT_reset_uvs" => Action::ResetUvs,
        "GREASE_PENCIL_OT_set_handle_type" => Action::SetHandleType { handle_type: "AUTO" },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, selected: bool) -> Point {
        Point { position: [x, 0.0, 0.0], radius: 0.1, opacity: 1.0, selected }
    }
    fn stroke(xs: &[f32]) -> Stroke {
        Stroke::new(xs.iter().map(|x| point(*x, true)).collect())
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 43);
        assert_eq!(OPERATORS.iter().filter(|o| o.defined_here).count(), 41);
        let copy = operator_by_idname("GREASE_PENCIL_OT_copy").unwrap();
        assert_eq!(copy.flag, OPTYPE_REGISTER);
        assert!(operator_by_idname("GREASE_PENCIL_OT_reorder").is_some());
        assert!(recorded_action("GREASE_PENCIL_OT_outline").is_some());
        assert!(recorded_action("GREASE_PENCIL_OT_delete").is_none());
    }

    #[test]
    fn smooth_and_simplify() {
        let mut s = Stroke::new(vec![
            Point { position: [0.0, 0.0, 0.0], radius: 0.1, opacity: 1.0, selected: true },
            Point { position: [1.0, 1.0, 0.0], radius: 0.3, opacity: 1.0, selected: true },
            Point { position: [2.0, 0.0, 0.0], radius: 0.1, opacity: 1.0, selected: true },
        ]);
        smooth_stroke(&mut s, 1, 1.0, false, false, true, true, false);
        assert!(s.points[1].position[1] < 1.0);
        assert_eq!(s.points[0].position, [0.0, 0.0, 0.0]);

        let mut s = stroke(&[0.0, 1.0, 2.0, 3.0, 4.0]);
        simplify_stroke(&mut s, SimplifyMode::Fixed, 0.0, 0.0, 0.0, 1);
        assert_eq!(s.points.len(), 3);
        let mut s = stroke(&[0.0, 0.001, 1.0, 2.0]);
        simplify_stroke(&mut s, SimplifyMode::Merge, 0.0, 0.0, 0.01, 1);
        assert_eq!(s.points.len(), 3);
    }

    #[test]
    fn delete_dissolve_frames() {
        let mut fill = stroke(&[0.0, 1.0]);
        fill.stroke_type = StrokeType::Fill;
        let mut strokes = vec![stroke(&[0.0, 1.0]), fill];
        delete_selection(&mut strokes, DeleteMode::OnlyFills);
        assert_eq!(strokes.len(), 1);

        let mut s = stroke(&[0.0, 1.0, 2.0, 3.0]);
        dissolve(&mut s, DissolveMode::Between);
        assert_eq!(s.points.len(), 2);

        let mut frames = vec![1, 10, 20];
        assert_eq!(delete_frames(&mut frames, DeleteFrameMode::ActiveFrame, 15), vec![10]);
        assert_eq!(delete_frames(&mut frames, DeleteFrameMode::AllFrames, 15), vec![1, 20]);
        assert!(frames.is_empty());
    }

    #[test]
    fn setters_and_structure() {
        let mut s = stroke(&[0.0, 1.0, 2.0]);
        cyclical_set(&mut s, CyclicalMode::Toggle, false);
        assert!(s.cyclic);
        s.points[1].selected = true;
        s.points[0].selected = false;
        s.points[2].selected = false;
        assert!(set_start_point(&mut s));
        assert_eq!(s.points[0].position[0], 1.0);

        let mut strokes = vec![stroke(&[0.0]), stroke(&[1.0, 2.0]), stroke(&[3.0])];
        strokes[0].points[0].selected = false;
        strokes[2].points[0].selected = false;
        reorder(&mut strokes, ReorderDirection::Top);
        assert_eq!(strokes[2].points.len(), 2);
        assert_eq!(clean_loose(&mut strokes, 1), 2);

        let mut s = stroke(&[0.0, 2.0]);
        subdivide(&mut s, 1, true);
        assert_eq!(s.points.len(), 3);
        assert_eq!(s.points[1].position[0], 1.0);
        merge_by_distance(&mut s, 1.5, false);
        assert_eq!(s.points.len(), 2);
    }

    #[test]
    fn snap_split_fills() {
        let mut s = stroke(&[0.4, 1.6]);
        snap_to_grid(&mut s, 1.0);
        assert_eq!(s.points[0].position[0], 0.0);
        assert_eq!(s.points[1].position[0], 2.0);
        snap_to_cursor(&mut s, [10.0, 0.0, 0.0], true);
        assert_eq!(selected_center(&[s.clone()]), Some([10.0, 0.0, 0.0]));

        let mut strokes = vec![stroke(&[0.0, 1.0, 2.0])];
        strokes[0].points[2].selected = false;
        assert!(split_stroke(&mut strokes, 0));
        assert_eq!(strokes.len(), 2);

        let mut guide = stroke(&[0.0]);
        guide.hide_stroke = true;
        guide.fill_id = 1;
        let mut strokes = vec![guide, stroke(&[1.0])];
        assert_eq!(remove_fill_guides(&mut strokes), 1);
        let fill_id = join_fills(&mut strokes).unwrap();
        assert_eq!(strokes[0].fill_id, fill_id);
        separate_fills(&mut strokes, true);
        assert_ne!(strokes[0].fill_id, fill_id);
    }
}
