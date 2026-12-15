// Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_ops.cc`.
// Operator definitions verified against upstream; logic over stand-in loops.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_ops.cc";
pub const ORIGINAL_LINES: u32 = 2972;
pub const STATUS: &str = "written-partial: BMesh/UvElementMap, material node-tree image lookup, live-unwrap solver and keymap/macro registration replaced by stand-in loops and tables";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str,
                      pub name: &'static str, pub description: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str,
                         pub label: &'static str, pub default: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
                         pub description: &'static str, pub flag: u32,
                         pub properties: &'static [PropertyDef] }
const fn p(identifier: &'static str, kind: &'static str, label: &'static str,
           default: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, label, default }
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "UV_OT_move_on_axis", name: "Move on Axis",
        description: "Move UVs on an axis", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("type", "enum", "Type", "UDIM"), p("axis", "enum", "Axis", "X"),
                      p("distance", "int", "Distance", "1")] },
    OperatorDef { idname: "UV_OT_arrange_islands", name: "Arrange/Align Islands",
        description: "Arrange selected UV islands on a line",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("initial_position", "enum", "Initial Position", "BOUNDING_BOX"),
                      p("axis", "enum", "Axis", "Y"), p("align", "enum", "Align", "MIN"),
                      p("order", "enum", "Order", "LARGE_TO_SMALL"),
                      p("margin", "float", "Margin", "0.05")] },
    OperatorDef { idname: "UV_OT_align", name: "Align",
        description: "Aligns selected UV vertices on a line",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("axis", "enum", "Axis", "ALIGN_AUTO"),
                      p("position_mode", "enum", "Position Mode", "MEAN")] },
    OperatorDef { idname: "UV_OT_remove_doubles", name: "Merge UVs by Distance",
        description: "Selected UV vertices that are within a radius of each other are welded together",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("threshold", "float", "Merge Distance", "0.02"),
                      p("use_unselected", "bool", "Unselected", "false"),
                      p("use_shared_vertex", "bool", "Shared Vertex", "false")] },
    OperatorDef { idname: "UV_OT_weld", name: "Weld",
        description: "Weld selected UV vertices together",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorDef { idname: "UV_OT_snap_cursor", name: "Snap Cursor",
        description: "Snap cursor to target type", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("target", "enum", "Target", "PIXELS")] },
    OperatorDef { idname: "UV_OT_snap_selected", name: "Snap Selection",
        description: "Snap selected UV vertices to target type",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("target", "enum", "Target", "PIXELS")] },
    OperatorDef { idname: "UV_OT_pin", name: "Pin",
        description: "Set/clear selected UV vertices as anchored between multiple unwrap operations",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("clear", "bool", "Clear", "false"),
                      p("invert", "bool", "Invert", "false")] },
    OperatorDef { idname: "UV_OT_hide", name: "Hide Selected",
        description: "Hide (un)selected UV vertices", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("unselected", "bool", "Unselected", "false")] },
    OperatorDef { idname: "UV_OT_reveal", name: "Reveal Hidden",
        description: "Reveal all hidden UV vertices", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("select", "bool", "Select", "true")] },
    OperatorDef { idname: "UV_OT_cursor_set", name: "Set 2D Cursor",
        description: "Set 2D cursor location", flag: 0,
        properties: &[p("location", "float_array[2]", "Location", "(0, 0)")] },
    OperatorDef { idname: "UV_OT_seams_from_islands", name: "Seams from Islands",
        description: "Set mesh seams according to island setup in the UV editor",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("mark_seams", "bool", "Mark Seams", "true"),
                      p("mark_sharp", "bool", "Mark Sharp", "false")] },
    OperatorDef { idname: "UV_OT_mark_seam", name: "Mark Seam",
        description: "Mark selected UV edges as seams",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("clear", "bool", "Clear Seams", "false")] },
    OperatorDef { idname: "UV_OT_copy_mirrored_faces", name: "Copy Mirrored UV Coords",
        description: "Copy mirror UV coordinates based on a mirrored mesh",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &[p("mesh_axis", "enum", "Mesh Axis", "POS_X"),
                      p("uv_axis", "enum", "UV Axis", "X"),
                      p("precision", "int", "Precision", "3")] },
];
pub const MOVE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "DYNAMIC", name: "Dynamic", description: "Move by dynamic grid" },
    EnumItem { value: 1, identifier: "PIXEL", name: "Pixel", description: "Move by pixel" },
    EnumItem { value: 2, identifier: "UDIM", name: "UDIM", description: "Move by UDIM" },
];
pub const WELD_ALIGN_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "ALIGN_S", name: "Straighten", description: "Align UV vertices along the line defined by the endpoints" },
    EnumItem { value: 1, identifier: "ALIGN_T", name: "Straighten X", description: "Align UV vertices, moving them horizontally to the line defined by the endpoints" },
    EnumItem { value: 2, identifier: "ALIGN_U", name: "Straighten Y", description: "Align UV vertices, moving them vertically to the line defined by the endpoints" },
    EnumItem { value: 3, identifier: "ALIGN_AUTO", name: "Align Auto", description: "Automatically choose axis to align UV vertices on" },
    EnumItem { value: 4, identifier: "ALIGN_X", name: "Align X", description: "Align UV vertices on the X axis" },
    EnumItem { value: 5, identifier: "ALIGN_Y", name: "Align Y", description: "Align UV vertices on the Y axis" },
    EnumItem { value: 6, identifier: "WELD", name: "Weld", description: "Weld UV vertices together" },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvMoveType { Dynamic = 0, Pixel = 1, Udim = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvMoveDirection { X = 0, Y = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvWeldAlign { Straighten = 0, StraightenX = 1, StraightenY = 2,
                         AlignAuto = 3, AlignX = 4, AlignY = 5, Weld = 6 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvAlignPositionMode { Mean = 0, Min = 1, Max = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvAlignInitialPosition { BoundingBox = 0, UvTileGrid = 1, ActiveUdim = 2, Cursor = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvAlignIslandAxis { X = 0, Y = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvAlignIslandMode { Max = 0, Min = 1, Center = 2, None = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum UvAlignIslandOrder { LargeToSmall = 0, SmallToLarge = 1, Fixed = 2 }

#[derive(Clone, Copy, Debug)]
pub struct UvLoop {
    pub uv: [f32; 2], pub selected: bool, pub pinned: bool,
    pub face_hidden: bool, pub vert: usize, pub edge: usize,
    pub edge_selected: bool, pub seam: bool, pub sharp: bool,
    pub island: usize,
}
impl UvLoop {
    pub fn new(uv: [f32; 2], selected: bool) -> Self {
        Self { uv, selected, pinned: false, face_hidden: false, vert: 0, edge: 0,
               edge_selected: false, seam: false, sharp: false, island: 0 }
    }
    fn visible_selected(&self) -> bool { self.selected && !self.face_hidden }
}
pub fn ed_uvedit_test(has_edit_mesh_with_uvs: bool) -> bool { has_edit_mesh_with_uvs }
pub fn ed_uvedit_foreach_uv(loops: &mut [UvLoop], mut f: impl FnMut(&mut [f32; 2])) {
    for l in loops.iter_mut() { if l.visible_selected() { f(&mut l.uv); } }
}
pub fn ed_uvedit_minmax(loops: &[UvLoop]) -> Option<([f32; 2], [f32; 2])> {
    let mut min = [f32::MAX; 2]; let mut max = [f32::MIN; 2]; let mut any = false;
    for l in loops { if l.visible_selected() {
        any = true;
        for a in 0..2 { min[a] = min[a].min(l.uv[a]); max[a] = max[a].max(l.uv[a]); }
    } }
    if any { Some((min, max)) } else { None }
}
pub fn ed_uvedit_select_all(loops: &mut [UvLoop], select: bool) {
    for l in loops.iter_mut() { if !l.face_hidden { l.selected = select; } }
}
pub fn uvedit_median(loops: &[UvLoop]) -> Option<[f32; 2]> {
    let mut coords: Vec<[f32; 2]> = loops.iter()
        .filter(|l| l.visible_selected()).map(|l| l.uv).collect();
    if coords.is_empty() { return None; }
    let mut median = [0.0; 2];
    for a in 0..2 {
        coords.sort_by(|x, y| x[a].partial_cmp(&y[a]).unwrap());
        median[a] = coords[coords.len() / 2][a];
    }
    Some(median)
}
pub fn ed_uvedit_center(loops: &[UvLoop]) -> Option<[f32; 2]> {
    let (mut sum, mut n) = ([0.0f32; 2], 0usize);
    for l in loops { if l.visible_selected() {
        sum[0] += l.uv[0]; sum[1] += l.uv[1]; n += 1;
    } }
    if n == 0 { None } else { Some([sum[0] / n as f32, sum[1] / n as f32]) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotPoint { Median, Center, Cursor, IndividualOrigins }
pub fn ed_uvedit_center_from_pivot(loops: &[UvLoop], pivot: PivotPoint,
                                   cursor: [f32; 2]) -> Option<[f32; 2]> {
    match pivot {
        PivotPoint::Cursor => Some(cursor),
        PivotPoint::Median => uvedit_median(loops),
        _ => ed_uvedit_center(loops),
    }
}
pub fn uv_move_on_axis(loops: &mut [UvLoop], kind: UvMoveType, axis: UvMoveDirection,
                       distance: i32, image_size: [f32; 2], dynamic_step: f32) {
    let a = axis as usize;
    let step = match kind {
        UvMoveType::Udim => 1.0,
        UvMoveType::Pixel => if image_size[a] > 0.0 { 1.0 / image_size[a] } else { 0.0 },
        UvMoveType::Dynamic => dynamic_step,
    };
    ed_uvedit_foreach_uv(loops, |uv| uv[a] += step * distance as f32);
}
fn align_position(values: &[f32], mode: UvAlignPositionMode) -> f32 {
    match mode {
        UvAlignPositionMode::Mean => values.iter().sum::<f32>() / values.len() as f32,
        UvAlignPositionMode::Min => values.iter().copied().fold(f32::MAX, f32::min),
        UvAlignPositionMode::Max => values.iter().copied().fold(f32::MIN, f32::max),
    }
}
pub fn uv_align(loops: &mut [UvLoop], tool: UvWeldAlign, mode: UvAlignPositionMode) -> bool {
    let selected: Vec<[f32; 2]> = loops.iter()
        .filter(|l| l.visible_selected()).map(|l| l.uv).collect();
    if selected.is_empty() { return false; }
    match tool {
        UvWeldAlign::Weld => {
            let c = ed_uvedit_center(loops).unwrap();
            ed_uvedit_foreach_uv(loops, |uv| *uv = c);
        }
        UvWeldAlign::AlignX | UvWeldAlign::AlignY | UvWeldAlign::AlignAuto => {
            let axis = match tool {
                UvWeldAlign::AlignX => 0,
                UvWeldAlign::AlignY => 1,
                _ => {
                    let (min, max) = ed_uvedit_minmax(loops).unwrap();
                    if max[0] - min[0] >= max[1] - min[1] { 1 } else { 0 }
                }
            };
            let values: Vec<f32> = selected.iter().map(|uv| uv[axis]).collect();
            let target = align_position(&values, mode);
            ed_uvedit_foreach_uv(loops, |uv| uv[axis] = target);
        }
        UvWeldAlign::Straighten | UvWeldAlign::StraightenX | UvWeldAlign::StraightenY => {
            // Endpoints: pinned preferred, else extremes along principal axis.
            let (min, max) = ed_uvedit_minmax(loops).unwrap();
            let axis = if max[0] - min[0] >= max[1] - min[1] { 0 } else { 1 };
            let mut ends: Vec<[f32; 2]> = loops.iter()
                .filter(|l| l.visible_selected() && l.pinned).map(|l| l.uv).collect();
            if ends.len() < 2 {
                let mut sorted = selected.clone();
                sorted.sort_by(|x, y| x[axis].partial_cmp(&y[axis]).unwrap());
                ends = vec![sorted[0], sorted[sorted.len() - 1]];
            }
            let (p0, p1) = (ends[0], ends[ends.len() - 1]);
            let d = [p1[0] - p0[0], p1[1] - p0[1]];
            let len_sq = d[0] * d[0] + d[1] * d[1];
            if len_sq == 0.0 { return false; }
            ed_uvedit_foreach_uv(loops, |uv| {
                let t = ((uv[0] - p0[0]) * d[0] + (uv[1] - p0[1]) * d[1]) / len_sq;
                match tool {
                    UvWeldAlign::Straighten => *uv = [p0[0] + d[0] * t, p0[1] + d[1] * t],
                    UvWeldAlign::StraightenX => {
                        if d[1] != 0.0 { uv[0] = p0[0] + d[0] * (uv[1] - p0[1]) / d[1]; }
                    }
                    _ => if d[0] != 0.0 { uv[1] = p0[1] + d[1] * (uv[0] - p0[0]) / d[0]; },
                }
            });
        }
    }
    true
}
pub fn uv_weld(loops: &mut [UvLoop]) -> bool { uv_align(loops, UvWeldAlign::Weld,
                                                       UvAlignPositionMode::Mean) }
/// Merge selected UVs within threshold; returns number moved.
pub fn uv_remove_doubles(loops: &mut [UvLoop], threshold: f32,
                         use_unselected: bool, use_shared_vertex: bool) -> usize {
    let mut moved = 0;
    let targets: Vec<([f32; 2], usize)> = loops.iter()
        .filter(|l| !l.face_hidden && (l.selected || use_unselected))
        .map(|l| (l.uv, l.vert)).collect();
    for l in loops.iter_mut() {
        if !l.visible_selected() { continue; }
        let mut best: Option<([f32; 2], f32)> = None;
        for (tuv, tvert) in &targets {
            if use_shared_vertex && *tvert != l.vert { continue; }
            let d = ((l.uv[0] - tuv[0]).powi(2) + (l.uv[1] - tuv[1]).powi(2)).sqrt();
            if d > 0.0 && d <= threshold && best.map_or(true, |(_, bd)| d < bd) {
                best = Some((*tuv, d));
            }
        }
        if let Some((tuv, _)) = best { l.uv = tuv; moved += 1; }
    }
    moved
}
pub fn uv_snap_to_pixel(uv: &mut [f32; 2], width: f32, height: f32) {
    if width > 0.0 { uv[0] = (uv[0] * width).round() / width; }
    if height > 0.0 { uv[1] = (uv[1] * height).round() / height; }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapCursorTarget { Pixels = 0, Selected = 1, Origin = 2 }
pub fn uv_snap_cursor(cursor: &mut [f32; 2], target: SnapCursorTarget,
                      loops: &[UvLoop], image_size: [f32; 2]) -> bool {
    match target {
        SnapCursorTarget::Pixels => { uv_snap_to_pixel(cursor, image_size[0], image_size[1]); true }
        SnapCursorTarget::Selected => match ed_uvedit_center(loops) {
            Some(c) => { *cursor = c; true } None => false,
        },
        SnapCursorTarget::Origin => { *cursor = [0.0, 0.0]; true }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapSelectedTarget { Pixels = 0, Cursor = 1, CursorOffset = 2, AdjacentUnselected = 3 }
pub fn uv_snap_selected(loops: &mut [UvLoop], target: SnapSelectedTarget,
                        cursor: [f32; 2], image_size: [f32; 2]) -> bool {
    match target {
        SnapSelectedTarget::Pixels => {
            ed_uvedit_foreach_uv(loops, |uv| uv_snap_to_pixel(uv, image_size[0], image_size[1]));
            true
        }
        SnapSelectedTarget::Cursor => {
            ed_uvedit_foreach_uv(loops, |uv| *uv = cursor); true
        }
        SnapSelectedTarget::CursorOffset => {
            let center = match ed_uvedit_center(loops) { Some(c) => c, None => return false };
            let offset = [cursor[0] - center[0], cursor[1] - center[1]];
            ed_uvedit_foreach_uv(loops, |uv| { uv[0] += offset[0]; uv[1] += offset[1]; });
            true
        }
        SnapSelectedTarget::AdjacentUnselected => {
            // Snap each selected loop to the nearest unselected loop sharing its vertex.
            let unselected: Vec<(usize, [f32; 2])> = loops.iter()
                .filter(|l| !l.selected && !l.face_hidden).map(|l| (l.vert, l.uv)).collect();
            let mut any = false;
            for l in loops.iter_mut() {
                if !l.visible_selected() { continue; }
                if let Some((_, uv)) = unselected.iter().find(|(v, _)| *v == l.vert) {
                    l.uv = *uv; any = true;
                }
            }
            any
        }
    }
}
pub fn uv_pin(loops: &mut [UvLoop], clear: bool, invert: bool) {
    for l in loops.iter_mut() {
        if l.visible_selected() {
            l.pinned = if invert { !l.pinned } else { !clear };
        }
    }
}
pub fn uv_hide(loops: &mut [UvLoop], unselected: bool) -> bool {
    let mut any = false;
    for l in loops.iter_mut() {
        if !l.face_hidden && l.selected != unselected {
            l.face_hidden = true; any = true;
        }
    }
    any
}
pub fn uv_reveal(loops: &mut [UvLoop], select: bool) -> bool {
    let mut any = false;
    for l in loops.iter_mut() {
        if l.face_hidden { l.face_hidden = false; any = true; }
        if select { l.selected = true; }
    }
    any
}
pub fn uv_cursor_set(cursor: &mut [f32; 2], location: [f32; 2]) { *cursor = location; }
/// Mark edges between different islands (or to unselected) as seams/sharp.
pub fn uv_seams_from_islands(loops: &mut [UvLoop], mark_seams: bool, mark_sharp: bool) {
    // An edge is a boundary when its loops belong to different islands.
    let mut edge_islands: Vec<(usize, usize, bool)> = Vec::new();
    for l in loops.iter() {
        match edge_islands.iter_mut().find(|(e, _, _)| *e == l.edge) {
            Some(entry) => { if entry.1 != l.island { entry.2 = true; } }
            None => edge_islands.push((l.edge, l.island, false)),
        }
    }
    for l in loops.iter_mut() {
        let boundary = edge_islands.iter()
            .any(|(e, _, b)| *e == l.edge && *b);
        if boundary {
            if mark_seams { l.seam = true; }
            if mark_sharp { l.sharp = true; }
        }
    }
}
pub fn uv_mark_seam(loops: &mut [UvLoop], clear: bool) {
    for l in loops.iter_mut() {
        if l.edge_selected && !l.face_hidden { l.seam = !clear; }
    }
}
#[derive(Clone, Debug)]
pub struct IslandBounds { pub island: usize, pub min: [f32; 2], pub max: [f32; 2] }
pub fn island_bounds(loops: &[UvLoop]) -> Vec<IslandBounds> {
    let mut out: Vec<IslandBounds> = Vec::new();
    for l in loops.iter().filter(|l| l.visible_selected()) {
        match out.iter_mut().find(|b| b.island == l.island) {
            Some(b) => for a in 0..2 {
                b.min[a] = b.min[a].min(l.uv[a]); b.max[a] = b.max[a].max(l.uv[a]);
            },
            None => out.push(IslandBounds { island: l.island, min: l.uv, max: l.uv }),
        }
    }
    out
}
/// Arrange islands in a row/column with margin, aligned on the other axis.
pub fn uv_arrange_islands(loops: &mut [UvLoop], axis: UvAlignIslandAxis,
                          align: UvAlignIslandMode, order: UvAlignIslandOrder,
                          margin: f32, initial: [f32; 2]) -> bool {
    let mut bounds = island_bounds(loops);
    if bounds.is_empty() { return false; }
    let a = axis as usize; let other = 1 - a;
    let size = |b: &IslandBounds| (b.max[0] - b.min[0]) * (b.max[1] - b.min[1]);
    match order {
        UvAlignIslandOrder::LargeToSmall =>
            bounds.sort_by(|x, y| size(y).partial_cmp(&size(x)).unwrap()),
        UvAlignIslandOrder::SmallToLarge =>
            bounds.sort_by(|x, y| size(x).partial_cmp(&size(y)).unwrap()),
        UvAlignIslandOrder::Fixed => {}
    }
    let mut cursor = initial[a];
    for b in &bounds {
        let delta_a = cursor - b.min[a];
        let delta_other = match align {
            UvAlignIslandMode::Min => initial[other] - b.min[other],
            UvAlignIslandMode::Max => initial[other] - b.max[other],
            UvAlignIslandMode::Center =>
                initial[other] - (b.min[other] + b.max[other]) / 2.0,
            UvAlignIslandMode::None => 0.0,
        };
        for l in loops.iter_mut() {
            if l.visible_selected() && l.island == b.island {
                l.uv[a] += delta_a; l.uv[other] += delta_other;
            }
        }
        cursor += (b.max[a] - b.min[a]) + margin;
    }
    true
}
/// Copy UVs from mirrored vertices (matched by mirrored position list).
pub fn uv_copy_mirrored_faces(loops: &mut [UvLoop], mirror_of_vert: &[(usize, usize)],
                              uv_axis: usize) -> usize {
    let source: Vec<(usize, [f32; 2])> =
        loops.iter().map(|l| (l.vert, l.uv)).collect();
    let mut changed = 0;
    for l in loops.iter_mut() {
        if let Some((_, src_vert)) = mirror_of_vert.iter().find(|(v, _)| *v == l.vert) {
            if let Some((_, uv)) = source.iter().find(|(v, _)| v == src_vert) {
                let mut mirrored = *uv;
                mirrored[uv_axis] = 1.0 - mirrored[uv_axis];
                if l.uv != mirrored { l.uv = mirrored; changed += 1; }
            }
        }
    }
    changed
}
#[cfg(test)]
mod tests {
    use super::*;
    fn loops() -> Vec<UvLoop> {
        vec![UvLoop::new([0.0, 0.0], true), UvLoop::new([1.0, 0.2], true),
             UvLoop::new([0.5, 0.5], false)]
    }
    #[test] fn table_and_move() {
        assert_eq!(OPERATORS.len(), 14);
        assert_eq!(OPERATORS[0].properties[0].default, "UDIM");
        let mut l = loops();
        uv_move_on_axis(&mut l, UvMoveType::Udim, UvMoveDirection::X, 1, [0.0; 2], 0.0);
        assert_eq!(l[0].uv, [1.0, 0.0]);
        assert_eq!(l[2].uv, [0.5, 0.5]);
    }
    #[test] fn align_weld_snap_pin_hide() {
        let mut l = loops();
        assert!(uv_align(&mut l, UvWeldAlign::AlignY, UvAlignPositionMode::Mean));
        assert!((l[0].uv[1] - 0.1).abs() < 1e-6 && (l[1].uv[1] - 0.1).abs() < 1e-6);
        uv_pin(&mut l, false, false);
        assert!(l[0].pinned && !l[2].pinned);
        assert!(uv_hide(&mut l, false));
        assert!(l[0].face_hidden);
        assert!(uv_reveal(&mut l, true));
        assert!(l[2].selected);
        let mut cursor = [0.3, 0.7];
        assert!(uv_snap_cursor(&mut cursor, SnapCursorTarget::Origin, &l, [10.0, 10.0]));
        assert_eq!(cursor, [0.0, 0.0]);
    }
    #[test] fn arrange_and_remove_doubles() {
        let mut l = vec![UvLoop::new([0.0, 0.0], true), UvLoop::new([0.5, 0.5], true),
                         UvLoop::new([2.0, 0.0], true), UvLoop::new([2.5, 0.5], true)];
        l[2].island = 1; l[3].island = 1;
        assert!(uv_arrange_islands(&mut l, UvAlignIslandAxis::X,
            UvAlignIslandMode::Min, UvAlignIslandOrder::Fixed, 0.1, [0.0, 0.0]));
        assert!((l[2].uv[0] - 0.6).abs() < 1e-6);
        let mut d = vec![UvLoop::new([0.0, 0.0], true), UvLoop::new([0.01, 0.0], true)];
        assert_eq!(uv_remove_doubles(&mut d, 0.02, false, false), 2);
    }
}
