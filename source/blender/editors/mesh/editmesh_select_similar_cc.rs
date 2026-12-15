//! Select Similar operator (`MESH_OT_select_similar`).
//! Mirrors `editmesh_select_similar.cc`: extend the selection to
//! vertices/edges/faces whose property (normal, counts, length,
//! area, material, crease, ...) matches the already-selected elements
//! under an Equal/Greater/Less comparison with a threshold. The type
//! value ranges dispatch: <100 vertex, <200 edge, otherwise face.
//! Reference values are gathered from selected elements across all
//! edit-mode objects first, then every object is scanned.
//!
//! Stand-ins carry precomputed element properties (world-space where
//! upstream transforms them); KD-trees are replaced by linear nearest
//! searches with identical comparison semantics.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_select_similar.cc";
pub const ORIGINAL_LINES: u32 = 1394;
pub const STATUS: &str = "written-partial: KDTree acceleration, CustomData layer lookup, deform-group name resolution, and world-space normal/area transforms replaced by precomputed stand-in properties; Freestyle types kept in tables but WITH_FREESTYLE build gating not modelled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

pub const SIM_CMP_EQ: i32 = 0;
pub const SIM_CMP_GT: i32 = 1;
pub const SIM_CMP_LT: i32 = 2;

pub const SIMVERT_NORMAL: i32 = 0;
pub const SIMVERT_FACE: i32 = 1;
pub const SIMVERT_VGROUP: i32 = 2;
pub const SIMVERT_EDGE: i32 = 3;
pub const SIMVERT_CREASE: i32 = 4;

pub const SIMEDGE_LENGTH: i32 = 101;
pub const SIMEDGE_DIR: i32 = 102;
pub const SIMEDGE_FACE: i32 = 103;
pub const SIMEDGE_FACE_ANGLE: i32 = 104;
pub const SIMEDGE_CREASE: i32 = 105;
pub const SIMEDGE_BEVEL: i32 = 106;
pub const SIMEDGE_SEAM: i32 = 107;
pub const SIMEDGE_SHARP: i32 = 108;
pub const SIMEDGE_FREESTYLE: i32 = 109;

pub const SIMFACE_MATERIAL: i32 = 201;
pub const SIMFACE_AREA: i32 = 202;
pub const SIMFACE_SIDES: i32 = 203;
pub const SIMFACE_PERIMETER: i32 = 204;
pub const SIMFACE_NORMAL: i32 = 205;
pub const SIMFACE_COPLANAR: i32 = 206;
pub const SIMFACE_SMOOTH: i32 = 207;
pub const SIMFACE_FREESTYLE: i32 = 208;

#[derive(Clone, Copy, Debug)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}

pub const PROP_SIMILAR_COMPARE_TYPES: &[EnumItem] = &[
    EnumItem { value: SIM_CMP_EQ, identifier: "EQUAL", name: "Equal" },
    EnumItem { value: SIM_CMP_GT, identifier: "GREATER", name: "Greater" },
    EnumItem { value: SIM_CMP_LT, identifier: "LESS", name: "Less" },
];

/// `prop_similar_types` (Freestyle entries are `WITH_FREESTYLE`-only
/// upstream; they are listed here and flagged in `STATUS`).
pub const PROP_SIMILAR_TYPES: &[EnumItem] = &[
    EnumItem { value: SIMVERT_NORMAL, identifier: "VERT_NORMAL", name: "Normal" },
    EnumItem { value: SIMVERT_FACE, identifier: "VERT_FACES", name: "Amount of Adjacent Faces" },
    EnumItem { value: SIMVERT_VGROUP, identifier: "VERT_GROUPS", name: "Vertex Groups" },
    EnumItem { value: SIMVERT_EDGE, identifier: "VERT_EDGES", name: "Amount of Connecting Edges" },
    EnumItem { value: SIMVERT_CREASE, identifier: "VERT_CREASE", name: "Vertex Crease" },
    EnumItem { value: SIMEDGE_LENGTH, identifier: "EDGE_LENGTH", name: "Length" },
    EnumItem { value: SIMEDGE_DIR, identifier: "EDGE_DIR", name: "Direction" },
    EnumItem { value: SIMEDGE_FACE, identifier: "EDGE_FACES", name: "Amount of Faces Around an Edge" },
    EnumItem { value: SIMEDGE_FACE_ANGLE, identifier: "EDGE_FACE_ANGLE", name: "Face Angles" },
    EnumItem { value: SIMEDGE_CREASE, identifier: "EDGE_CREASE", name: "Crease" },
    EnumItem { value: SIMEDGE_BEVEL, identifier: "EDGE_BEVEL", name: "Bevel" },
    EnumItem { value: SIMEDGE_SEAM, identifier: "EDGE_SEAM", name: "Seam" },
    EnumItem { value: SIMEDGE_SHARP, identifier: "EDGE_SHARP", name: "Sharpness" },
    EnumItem { value: SIMEDGE_FREESTYLE, identifier: "EDGE_FREESTYLE", name: "Freestyle Edge Marks" },
    EnumItem { value: SIMFACE_MATERIAL, identifier: "FACE_MATERIAL", name: "Material" },
    EnumItem { value: SIMFACE_AREA, identifier: "FACE_AREA", name: "Area" },
    EnumItem { value: SIMFACE_SIDES, identifier: "FACE_SIDES", name: "Polygon Sides" },
    EnumItem { value: SIMFACE_PERIMETER, identifier: "FACE_PERIMETER", name: "Perimeter" },
    EnumItem { value: SIMFACE_NORMAL, identifier: "FACE_NORMAL", name: "Normal" },
    EnumItem { value: SIMFACE_COPLANAR, identifier: "FACE_COPLANAR", name: "Coplanar" },
    EnumItem { value: SIMFACE_SMOOTH, identifier: "FACE_SMOOTH", name: "Flat/Smooth" },
    EnumItem { value: SIMFACE_FREESTYLE, identifier: "FACE_FREESTYLE", name: "Freestyle Face Marks" },
];

/// `mesh_select_similar_compare_int`: delta is candidate - reference
/// (upstream passes the difference against each reference count and
/// accepts if any reference matches).
pub fn mesh_select_similar_compare_int(delta: i32, compare: i32) -> bool {
    match compare {
        SIM_CMP_EQ => delta == 0,
        SIM_CMP_GT => delta > 0,
        SIM_CMP_LT => delta < 0,
        _ => false, // upstream asserts
    }
}

/// `ED_select_similar_compare_float` (select_utils.cc).
pub fn compare_float(delta: f32, thresh: f32, compare: i32) -> bool {
    debug_assert!(thresh >= 0.0);
    match compare {
        SIM_CMP_EQ => delta.abs() <= thresh,
        SIM_CMP_GT => delta + thresh >= 0.0,
        SIM_CMP_LT => delta - thresh <= 0.0,
        _ => false,
    }
}

/// `ED_select_similar_compare_float_tree`: Equal compares against the
/// nearest reference value, Greater against the smallest, Less
/// against the largest.
pub fn compare_float_tree(references: &[f32], value: f32, thresh: f32, compare: i32) -> bool {
    if references.is_empty() { return false; }
    let nearest = match compare {
        SIM_CMP_EQ => references.iter().copied()
            .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs())).unwrap(),
        SIM_CMP_GT => references.iter().copied().fold(f32::INFINITY, f32::min),
        SIM_CMP_LT => references.iter().copied().fold(f32::NEG_INFINITY, f32::max),
        _ => return false,
    };
    compare_float(value - nearest, thresh, compare)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn sub(self, o: Self) -> Self { Self([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]]) }
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
    pub fn len_sq(self) -> f32 { self.dot(self) }
    pub fn normalized(self) -> Self {
        let l = self.len_sq().sqrt();
        if l > 0.0 { Self([self.0[0] / l, self.0[1] / l, self.0[2] / l]) } else { self }
    }
    pub fn angle_to(self, o: Self) -> f32 {
        self.normalized().dot(o.normalized()).clamp(-1.0, 1.0).acos()
    }
}

/// Boolean-data accumulator (`SIMFACE_DATA_*` / `SIMEDGE_DATA_*`):
/// records whether selected elements showed true, false, or both.
/// When both were seen, every element matches and upstream selects
/// all without further comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataValue(pub u8);
impl DataValue {
    pub const NONE: Self = Self(0);
    pub const TRUE: u8 = 1 << 0;
    pub const FALSE: u8 = 1 << 1;
    pub const ALL: u8 = Self::TRUE | Self::FALSE;
    /// `face_data_value_set` / `edge_data_value_set`: returns true
    /// while the final value is still undecided (not ALL).
    pub fn set(&mut self, flag: bool) -> bool {
        self.0 |= if flag { Self::TRUE } else { Self::FALSE };
        self.0 != Self::ALL
    }
    pub fn is_all(&self) -> bool { self.0 == Self::ALL }
    pub fn wants_true(&self) -> bool { self.0 & Self::TRUE != 0 }
}

#[derive(Clone, Debug, Default)]
pub struct VertElem {
    pub selected: bool,
    pub normal: Vec3,
    pub face_count: i32,
    pub edge_count: i32,
    /// Names of vertex groups with weight > 0.
    pub groups: Vec<String>,
    /// `crease_vert` layer value; `None` = layer absent (value 0).
    pub crease: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct EdgeElem {
    pub selected: bool,
    pub co1: Vec3,
    pub co2: Vec3,
    pub face_count: i32,
    /// Face angle in radians; `None` for non-manifold/boundary edges
    /// where upstream still records the computed angle — stand-ins
    /// should supply it whenever the edge has two faces.
    pub face_angle: Option<f32>,
    pub crease: Option<f32>,
    pub bevel: Option<f32>,
    pub seam: bool,
    pub sharp: bool,
    pub freestyle: Option<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct FaceElem {
    pub selected: bool,
    /// Material slot index; `None` = no material assigned.
    pub material: Option<i32>,
    pub area: f32,
    pub sides: i32,
    pub perimeter: f32,
    pub normal: Vec3,
    /// World-space plane (normal xyz, distance w) for coplanar tests.
    pub plane: [f32; 4],
    pub smooth: bool,
    pub freestyle: Option<bool>,
}

/// `face_to_plane`: plane from world normal and a point on the face.
pub fn face_to_plane(normal_world: Vec3, point_world: Vec3) -> [f32; 4] {
    let n = normal_world.normalized();
    [n.0[0], n.0[1], n.0[2], -n.dot(point_world)]
}

/// `edge_pos_direction_worldspace_get` over pre-transformed endpoints:
/// direction is made sign-canonical by upstream's caller via angle
/// checks against both orientations in the tree; here the raw
/// normalized direction is returned and matching accepts the
/// supplementary angle too (see `similar_edge_select_exec`).
pub fn edge_direction_worldspace(co1_world: Vec3, co2_world: Vec3) -> Vec3 {
    co2_world.sub(co1_world).normalized()
}

/// `edge_length_squared_worldspace_get`.
pub fn edge_length_squared_worldspace(co1_world: Vec3, co2_world: Vec3) -> f32 {
    co2_world.sub(co1_world).len_sq()
}

#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub verts: Vec<VertElem>,
    pub edges: Vec<EdgeElem>,
    pub faces: Vec<FaceElem>,
    /// Whether the object has any material slots (`ob->totcol > 0`).
    pub has_materials: bool,
    /// Records `DEG_id_tag_update(ID_RECALC_SELECT)` + notifier.
    pub notified_select: bool,
}
impl EditObject {
    pub fn totvertsel(&self) -> usize { self.verts.iter().filter(|v| v.selected).count() }
    pub fn totedgesel(&self) -> usize { self.edges.iter().filter(|e| e.selected).count() }
    pub fn totfacesel(&self) -> usize { self.faces.iter().filter(|f| f.selected).count() }
}

#[derive(Clone, Copy, Debug)]
pub struct SelectSimilarProps {
    pub ty: i32,
    pub compare: i32,
    pub threshold: f32,
}
impl Default for SelectSimilarProps {
    fn default() -> Self { Self { ty: SIMVERT_NORMAL, compare: SIM_CMP_EQ, threshold: 0.0 } }
}

fn any_match_int(references: &[i32], value: i32, compare: i32) -> bool {
    references.iter().any(|&r| mesh_select_similar_compare_int(value - r, compare))
}

fn nearest_dir_angle(references: &[Vec3], dir: Vec3) -> Option<f32> {
    references.iter().map(|&r| dir.angle_to(r)).fold(None, |acc: Option<f32>, a| {
        Some(acc.map_or(a, |b| b.min(a)))
    })
}

/// `similar_vert_select_exec`.
pub fn similar_vert_select_exec(
    objects: &mut [EditObject],
    props: SelectSimilarProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    if !objects.iter().any(|o| o.totvertsel() > 0) {
        reports.push("No vertex selected");
        return OperatorStatus::Cancelled;
    }
    let thresh_radians = props.threshold * std::f32::consts::PI + f32::EPSILON;
    // Gather reference values from selected verts in all objects.
    let mut normals: Vec<Vec3> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();
    let mut groups: Vec<String> = Vec::new();
    let mut creases: Vec<f32> = Vec::new();
    for ob in objects.iter() {
        if ob.totvertsel() == 0 { continue; }
        for v in ob.verts.iter().filter(|v| v.selected) {
            match props.ty {
                SIMVERT_NORMAL => normals.push(v.normal.normalized()),
                SIMVERT_FACE => counts.push(v.face_count),
                SIMVERT_EDGE => counts.push(v.edge_count),
                SIMVERT_VGROUP => {
                    for g in &v.groups {
                        if !groups.contains(g) { groups.push(g.clone()); }
                    }
                }
                SIMVERT_CREASE => creases.push(v.crease.unwrap_or(0.0)),
                _ => {}
            }
        }
    }
    for ob in objects.iter_mut() {
        let mut changed = false;
        for v in ob.verts.iter_mut() {
            if v.selected { continue; }
            let hit = match props.ty {
                SIMVERT_NORMAL => nearest_dir_angle(&normals, v.normal)
                    .is_some_and(|a| a <= thresh_radians),
                SIMVERT_FACE => any_match_int(&counts, v.face_count, props.compare),
                SIMVERT_EDGE => any_match_int(&counts, v.edge_count, props.compare),
                SIMVERT_VGROUP => v.groups.iter().any(|g| groups.contains(g)),
                SIMVERT_CREASE => compare_float_tree(
                    &creases, v.crease.unwrap_or(0.0), props.threshold, props.compare),
                _ => false,
            };
            if hit { v.selected = true; changed = true; }
        }
        if changed { ob.notified_select = true; }
    }
    OperatorStatus::Finished
}

/// `similar_edge_select_exec`.
pub fn similar_edge_select_exec(
    objects: &mut [EditObject],
    props: SelectSimilarProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    if !objects.iter().any(|o| o.totedgesel() > 0) {
        reports.push("No edge selected");
        return OperatorStatus::Cancelled;
    }
    let thresh_radians = props.threshold * std::f32::consts::PI + f32::EPSILON;
    let mut lengths: Vec<f32> = Vec::new();
    let mut dirs: Vec<Vec3> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();
    let mut angles: Vec<f32> = Vec::new();
    let mut values: Vec<f32> = Vec::new(); // crease / bevel
    let mut data = DataValue::NONE;
    for ob in objects.iter() {
        if ob.totedgesel() == 0 { continue; }
        for e in ob.edges.iter().filter(|e| e.selected) {
            match props.ty {
                SIMEDGE_LENGTH => lengths.push(
                    edge_length_squared_worldspace(e.co1, e.co2).sqrt()),
                SIMEDGE_DIR => dirs.push(edge_direction_worldspace(e.co1, e.co2)),
                SIMEDGE_FACE => counts.push(e.face_count),
                SIMEDGE_FACE_ANGLE => {
                    if let Some(a) = e.face_angle { angles.push(a); }
                }
                SIMEDGE_CREASE => values.push(e.crease.unwrap_or(0.0)),
                SIMEDGE_BEVEL => values.push(e.bevel.unwrap_or(0.0)),
                SIMEDGE_SEAM => { data.set(e.seam); }
                SIMEDGE_SHARP => { data.set(e.sharp); }
                SIMEDGE_FREESTYLE => { data.set(e.freestyle.unwrap_or(false)); }
                _ => {}
            }
        }
    }
    for ob in objects.iter_mut() {
        let mut changed = false;
        for e in ob.edges.iter_mut() {
            if e.selected { continue; }
            let hit = match props.ty {
                SIMEDGE_LENGTH => compare_float_tree(
                    &lengths,
                    edge_length_squared_worldspace(e.co1, e.co2).sqrt(),
                    props.threshold, props.compare),
                SIMEDGE_DIR => {
                    let d = edge_direction_worldspace(e.co1, e.co2);
                    // Edge direction is unsigned: accept either sense.
                    nearest_dir_angle(&dirs, d).is_some_and(|a| {
                        a <= thresh_radians || (std::f32::consts::PI - a) <= thresh_radians
                    })
                }
                SIMEDGE_FACE => any_match_int(&counts, e.face_count, props.compare),
                // Face angle always compares Equal upstream.
                SIMEDGE_FACE_ANGLE => e.face_angle.is_some_and(|a| {
                    compare_float_tree(&angles, a, props.threshold, SIM_CMP_EQ)
                }),
                SIMEDGE_CREASE => compare_float_tree(
                    &values, e.crease.unwrap_or(0.0), props.threshold, props.compare),
                SIMEDGE_BEVEL => compare_float_tree(
                    &values, e.bevel.unwrap_or(0.0), props.threshold, props.compare),
                SIMEDGE_SEAM => data.is_all() || e.seam == data.wants_true(),
                SIMEDGE_SHARP => data.is_all() || e.sharp == data.wants_true(),
                SIMEDGE_FREESTYLE => data.is_all()
                    || e.freestyle.unwrap_or(false) == data.wants_true(),
                _ => false,
            };
            if hit { e.selected = true; changed = true; }
        }
        if changed { ob.notified_select = true; }
    }
    OperatorStatus::Finished
}

/// `similar_face_select_exec`.
pub fn similar_face_select_exec(
    objects: &mut [EditObject],
    props: SelectSimilarProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    if !objects.iter().any(|o| o.totfacesel() > 0) {
        reports.push("No face selected");
        return OperatorStatus::Cancelled;
    }
    let thresh_radians = props.threshold * std::f32::consts::PI;
    let mut values: Vec<f32> = Vec::new(); // area / perimeter
    let mut sides: Vec<i32> = Vec::new();
    let mut materials: Vec<i32> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut planes: Vec<[f32; 4]> = Vec::new();
    let mut data = DataValue::NONE;
    for ob in objects.iter() {
        if ob.totfacesel() == 0 { continue; }
        if props.ty == SIMFACE_MATERIAL && !ob.has_materials { continue; }
        for f in ob.faces.iter().filter(|f| f.selected) {
            match props.ty {
                SIMFACE_MATERIAL => {
                    if let Some(m) = f.material {
                        if !materials.contains(&m) { materials.push(m); }
                    }
                }
                SIMFACE_AREA => values.push(f.area),
                SIMFACE_SIDES => sides.push(f.sides),
                SIMFACE_PERIMETER => values.push(f.perimeter),
                SIMFACE_NORMAL => normals.push(f.normal.normalized()),
                SIMFACE_COPLANAR => planes.push(f.plane),
                SIMFACE_SMOOTH => { data.set(f.smooth); }
                SIMFACE_FREESTYLE => { data.set(f.freestyle.unwrap_or(false)); }
                _ => {}
            }
        }
    }
    for ob in objects.iter_mut() {
        let mut changed = false;
        for f in ob.faces.iter_mut() {
            if f.selected { continue; }
            let hit = match props.ty {
                SIMFACE_MATERIAL => f.material.is_some_and(|m| materials.contains(&m)),
                SIMFACE_AREA => compare_float_tree(&values, f.area, props.threshold, props.compare),
                SIMFACE_SIDES => any_match_int(&sides, f.sides, props.compare),
                SIMFACE_PERIMETER => compare_float_tree(
                    &values, f.perimeter, props.threshold, props.compare),
                SIMFACE_NORMAL => nearest_dir_angle(&normals, f.normal)
                    .is_some_and(|a| a <= thresh_radians),
                SIMFACE_COPLANAR => planes.iter().any(|p| {
                    let dist_sq: f32 = (0..4).map(|i| (f.plane[i] - p[i]).powi(2)).sum();
                    dist_sq <= props.threshold * props.threshold
                        && (f.plane[3] - p[3]).abs() <= props.threshold
                        && Vec3([f.plane[0], f.plane[1], f.plane[2]])
                            .angle_to(Vec3([p[0], p[1], p[2]])) <= thresh_radians
                }),
                SIMFACE_SMOOTH => data.is_all() || f.smooth == data.wants_true(),
                SIMFACE_FREESTYLE => data.is_all()
                    || f.freestyle.unwrap_or(false) == data.wants_true(),
                _ => false,
            };
            if hit { f.selected = true; changed = true; }
        }
        if changed { ob.notified_select = true; }
    }
    OperatorStatus::Finished
}

/// `edbm_select_similar_exec`: syncs the threshold with the tool
/// settings' `select_thresh` (operator value wins when set), then
/// dispatches on the type range.
pub fn edbm_select_similar_exec(
    objects: &mut [EditObject],
    props: &mut SelectSimilarProps,
    threshold_is_set: bool,
    tool_select_thresh: &mut f32,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    if !threshold_is_set {
        props.threshold = *tool_select_thresh;
    } else {
        *tool_select_thresh = props.threshold;
    }
    if props.ty < 100 {
        similar_vert_select_exec(objects, *props, reports)
    } else if props.ty < 200 {
        similar_edge_select_exec(objects, *props, reports)
    } else {
        similar_face_select_exec(objects, *props, reports)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { Vertex, Edge, Face }

/// `select_similar_type_itemf`: items offered for the active select
/// mode; without an edit object (docs/i18n) all items are returned.
pub fn select_similar_type_itemf(mode: Option<SelectMode>) -> Vec<EnumItem> {
    let (lo, hi) = match mode {
        None => return PROP_SIMILAR_TYPES.to_vec(),
        Some(SelectMode::Vertex) => (SIMVERT_NORMAL, SIMEDGE_LENGTH - 1),
        Some(SelectMode::Edge) => (SIMEDGE_LENGTH, SIMFACE_MATERIAL - 1),
        Some(SelectMode::Face) => (SIMFACE_MATERIAL, SIMFACE_FREESTYLE),
    };
    PROP_SIMILAR_TYPES.iter().copied()
        .filter(|i| i.value >= lo && i.value <= hi).collect()
}

/// `edbm_select_similar_poll_property`: hide `compare` for vertex
/// groups, hide `threshold` unless the type uses it.
pub fn edbm_select_similar_poll_property(prop_id: &str, ty: i32) -> bool {
    match prop_id {
        "compare" => ty != SIMVERT_VGROUP,
        "threshold" => matches!(ty,
            SIMVERT_NORMAL | SIMEDGE_BEVEL | SIMEDGE_CREASE | SIMEDGE_DIR
            | SIMEDGE_LENGTH | SIMEDGE_FACE_ANGLE | SIMFACE_AREA
            | SIMFACE_PERIMETER | SIMFACE_NORMAL | SIMFACE_COPLANAR),
        _ => true,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub invoke: &'static str,
    pub exec: &'static str,
    pub poll_property: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str)],
}

/// `MESH_OT_select_similar`.
pub const MESH_OT_SELECT_SIMILAR: OperatorDef = OperatorDef {
    idname: "MESH_OT_select_similar",
    name: "Select Similar",
    description: "Select similar vertices, edges or faces by property types",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    poll: "ED_operator_editmesh",
    invoke: "WM_menu_invoke",
    exec: "edbm_select_similar_exec",
    poll_property: "edbm_select_similar_poll_property",
    props: &[
        ("type", "Type", "enum prop_similar_types, default VERT_NORMAL, items_func, i18n context mesh"),
        ("compare", "Compare", "enum EQUAL|GREATER|LESS, default EQUAL"),
        ("threshold", "Threshold", "range 0..=100000, soft 0..=1, step 0.01, precision 5"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn props(ty: i32, compare: i32, threshold: f32) -> SelectSimilarProps {
        SelectSimilarProps { ty, compare, threshold }
    }
    #[test]
    fn compare_semantics() {
        assert!(mesh_select_similar_compare_int(0, SIM_CMP_EQ));
        assert!(mesh_select_similar_compare_int(2, SIM_CMP_GT));
        assert!(!mesh_select_similar_compare_int(2, SIM_CMP_LT));
        // Tree: Greater compares against the smallest reference.
        assert!(compare_float_tree(&[1.0, 3.0], 2.0, 0.0, SIM_CMP_GT));
        assert!(!compare_float_tree(&[1.0, 3.0], 2.0, 0.0, SIM_CMP_LT));
        assert!(compare_float_tree(&[1.0, 3.0], 3.05, 0.1, SIM_CMP_EQ));
        assert!(!compare_float_tree(&[], 1.0, 1.0, SIM_CMP_EQ));
    }
    #[test]
    fn vert_by_edge_count_and_group() {
        let mut ob = EditObject::default();
        ob.verts = vec![
            VertElem { selected: true, edge_count: 4, groups: vec!["a".into()], ..Default::default() },
            VertElem { edge_count: 4, ..Default::default() },
            VertElem { edge_count: 3, groups: vec!["a".into()], ..Default::default() },
        ];
        let mut objects = vec![ob];
        let mut reports = Vec::new();
        similar_vert_select_exec(&mut objects, props(SIMVERT_EDGE, SIM_CMP_EQ, 0.0), &mut reports);
        assert!(objects[0].verts[1].selected && !objects[0].verts[2].selected);
        similar_vert_select_exec(&mut objects, props(SIMVERT_VGROUP, SIM_CMP_EQ, 0.0), &mut reports);
        assert!(objects[0].verts[2].selected);
    }
    #[test]
    fn edge_by_length_and_seam_both_values() {
        let mut ob = EditObject::default();
        let mk = |len: f32, selected: bool, seam: bool| EdgeElem {
            selected, seam, co2: Vec3([len, 0.0, 0.0]), ..Default::default()
        };
        ob.edges = vec![mk(1.0, true, true), mk(1.05, false, false), mk(2.0, false, true)];
        let mut objects = vec![ob];
        let mut reports = Vec::new();
        similar_edge_select_exec(&mut objects, props(SIMEDGE_LENGTH, SIM_CMP_EQ, 0.1), &mut reports);
        assert!(objects[0].edges[1].selected && !objects[0].edges[2].selected);
        // Selected seams are {true} only after first pass? Edge 1 was
        // selected by length and is not a seam, so data becomes ALL
        // and every edge matches.
        similar_edge_select_exec(&mut objects, props(SIMEDGE_SEAM, SIM_CMP_EQ, 0.0), &mut reports);
        assert!(objects[0].edges.iter().all(|e| e.selected));
    }
    #[test]
    fn face_by_sides_material_and_no_selection() {
        let mut ob = EditObject { has_materials: true, ..Default::default() };
        ob.faces = vec![
            FaceElem { selected: true, sides: 4, material: Some(1), ..Default::default() },
            FaceElem { sides: 4, material: Some(2), ..Default::default() },
            FaceElem { sides: 3, material: Some(1), ..Default::default() },
        ];
        let mut objects = vec![ob];
        let mut reports = Vec::new();
        similar_face_select_exec(&mut objects, props(SIMFACE_SIDES, SIM_CMP_EQ, 0.0), &mut reports);
        assert!(objects[0].faces[1].selected && !objects[0].faces[2].selected);
        let mut empty = vec![EditObject::default()];
        assert_eq!(similar_face_select_exec(&mut empty, props(SIMFACE_AREA, SIM_CMP_EQ, 0.0), &mut reports),
                   OperatorStatus::Cancelled);
        assert_eq!(reports.last(), Some(&"No face selected"));
    }
    #[test]
    fn dispatch_threshold_sync_and_poll_property() {
        let mut objects = vec![EditObject::default()];
        objects[0].verts = vec![VertElem { selected: true, ..Default::default() }];
        let mut p = props(SIMVERT_NORMAL, SIM_CMP_EQ, 0.5);
        let mut tool = 0.25;
        let mut reports = Vec::new();
        edbm_select_similar_exec(&mut objects, &mut p, false, &mut tool, &mut reports);
        assert_eq!(p.threshold, 0.25);
        edbm_select_similar_exec(&mut objects, &mut p, true, &mut tool, &mut reports);
        assert_eq!(tool, 0.25);
        assert!(!edbm_select_similar_poll_property("compare", SIMVERT_VGROUP));
        assert!(!edbm_select_similar_poll_property("threshold", SIMFACE_SIDES));
        assert!(edbm_select_similar_poll_property("threshold", SIMFACE_AREA));
        assert_eq!(select_similar_type_itemf(Some(SelectMode::Vertex)).len(), 5);
        assert_eq!(select_similar_type_itemf(None).len(), PROP_SIMILAR_TYPES.len());
    }
    #[test]
    fn data_value_accumulation() {
        let mut d = DataValue::NONE;
        assert!(d.set(true));
        assert!(!d.set(false));
        assert!(d.is_all() && d.wants_true());
    }
}
