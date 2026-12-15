//! Space Edge Loops Evenly operator (`MESH_OT_space_edge_loops_evenly`).
//! Mirrors `editmesh_space_edge_loops_evenly.cc`: per edit-mode object,
//! require no selected faces, at least two selected edges, and at
//! least one pair of connected selected edges (a chain), then delegate
//! to the BMesh `space_edge_loops_evenly` operator with factor,
//! interpolation and per-axis locks. Warns like the relax operator
//! when nothing changed. Includes the custom redo-panel layout that
//! draws the axis locks as an X/Y/Z toggle row.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_space_edge_loops_evenly.cc";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written";

pub const SPACE_EDGE_LOOPS_EVENLY_INTERP_CUBIC: i32 = 0;
pub const SPACE_EDGE_LOOPS_EVENLY_INTERP_LINEAR: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const PROP_INTERPOLATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: SPACE_EDGE_LOOPS_EVENLY_INTERP_CUBIC, identifier: "CUBIC", name: "Cubic",
               description: "Natural cubic spline, smooth results" },
    EnumItem { value: SPACE_EDGE_LOOPS_EVENLY_INTERP_LINEAR, identifier: "LINEAR", name: "Linear",
               description: "Vertices are projected on existing edges" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceEdgeLoopsEvenlyProps {
    pub factor: f32,
    pub interpolation: i32,
    pub lock: [bool; 3],
}
impl Default for SpaceEdgeLoopsEvenlyProps {
    fn default() -> Self {
        Self { factor: 1.0, interpolation: SPACE_EDGE_LOOPS_EVENLY_INTERP_CUBIC, lock: [false; 3] }
    }
}
impl SpaceEdgeLoopsEvenlyProps {
    pub fn clamped(mut self) -> Self {
        self.factor = self.factor.clamp(0.0, 1.0); // PROP_FACTOR range
        if !PROP_INTERPOLATION_ITEMS.iter().any(|i| i.value == self.interpolation) {
            self.interpolation = SPACE_EDGE_LOOPS_EVENLY_INTERP_CUBIC;
        }
        self
    }
}

/// BMesh edge stand-in: endpoint vertex indices + selection flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct Edge {
    pub v1: usize,
    pub v2: usize,
    pub selected: bool,
}

/// `has_connected_selected_edges`: true iff some selected edge has an
/// endpoint incident to >= 2 selected edges (i.e. a chain exists).
/// Upstream counts with `BM_iter_elem_count_flag(..., true)` which
/// stops early once the count proves connectivity; same result here.
pub fn has_connected_selected_edges(edges: &[Edge]) -> bool {
    let selected_at = |v: usize| edges.iter().filter(|e| e.selected && (e.v1 == v || e.v2 == v)).count();
    edges.iter().filter(|e| e.selected)
        .any(|e| selected_at(e.v1) >= 2 || selected_at(e.v2) >= 2)
}

#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub edges: Vec<Edge>,
    pub totfacesel: i32,
    pub bmo_succeeds: bool,
    pub updated: bool,
    pub calc_looptris: bool,
    pub calc_normals: bool,
    pub bmo_call: Option<SpaceEdgeLoopsEvenlyProps>,
}
impl EditObject {
    pub fn totedgesel(&self) -> usize { self.edges.iter().filter(|e| e.selected).count() }
}

/// `edbm_space_edge_loops_evenly_exec`.
pub fn edbm_space_edge_loops_evenly_exec(
    objects: &mut [EditObject],
    props: SpaceEdgeLoopsEvenlyProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    let props = props.clamped();
    let (mut changed, mut has_edges, mut has_faces) = (false, false, false);
    for ob in objects.iter_mut() {
        if ob.totedgesel() > 0 { has_edges = true; }
        if ob.totfacesel > 0 { has_faces = true; continue; }
        // At least 2 connected edges are needed to form a chain; this
        // check isn't fool-proof since edges may be disconnected.
        if ob.totedgesel() < 2 { continue; }
        if !has_connected_selected_edges(&ob.edges) { continue; }
        ob.bmo_call = Some(props); // geom=BM_ELEM_SELECT, lock_x/y/z split out
        if !ob.bmo_succeeds { continue; }
        changed = true;
        ob.calc_looptris = true;
        ob.calc_normals = true;
        ob.updated = true;
    }
    if !changed {
        reports.push(if has_faces {
            "Operator requires separate edge loops, selected faces found"
        } else if !has_edges {
            "No edges selected"
        } else {
            "No edge loops found containing 2 or more edges"
        });
    }
    if changed { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}

/// One row of the custom operator UI (`edbm_space_edge_loops_evenly_ui`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiRow {
    /// `layout.prop(op->ptr, <id>)` with property split enabled.
    Prop(&'static str),
    /// Aligned row labelled "Lock" with X/Y/Z toggle buttons bound to
    /// indices 0/1/2 of the `lock` bool-array property.
    LockToggleRow { label: &'static str, toggles: [(&'static str, usize); 3] },
}

pub const OPERATOR_UI_LAYOUT: &[UiRow] = &[
    UiRow::Prop("factor"),
    UiRow::Prop("interpolation"),
    UiRow::LockToggleRow { label: "Lock", toggles: [("X", 0), ("Y", 1), ("Z", 2)] },
];
pub const OPERATOR_UI_USE_PROPERTY_SPLIT: bool = true;

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub exec: &'static str,
    pub ui: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

/// `MESH_OT_space_edge_loops_evenly`.
pub const MESH_OT_SPACE_EDGE_LOOPS_EVENLY: OperatorDef = OperatorDef {
    idname: "MESH_OT_space_edge_loops_evenly",
    name: "Space Edge Loops Evenly",
    description: "Space the vertices in a regular distribution on the loop",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    poll: "ED_operator_editmesh",
    exec: "edbm_space_edge_loops_evenly_exec",
    ui: "edbm_space_edge_loops_evenly_ui",
    props: &[
        ("factor", "Factor", "Spacing effect factor", "PROP_FACTOR, default 1.0, range 0..=1, step 1"),
        ("interpolation", "Interpolation", "Algorithm used for interpolation", "CUBIC|LINEAR"),
        ("lock", "Lock", "Lock editing of the axis", "bool[3]"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn e(v1: usize, v2: usize, selected: bool) -> Edge { Edge { v1, v2, selected } }
    fn obj(edges: Vec<Edge>, faces: i32, ok: bool) -> EditObject {
        EditObject { edges, totfacesel: faces, bmo_succeeds: ok, ..Default::default() }
    }
    #[test]
    fn connected_chain_detection() {
        assert!(has_connected_selected_edges(&[e(0, 1, true), e(1, 2, true)]));
        assert!(!has_connected_selected_edges(&[e(0, 1, true), e(2, 3, true)]));
        assert!(!has_connected_selected_edges(&[e(0, 1, true), e(1, 2, false)]));
        assert!(!has_connected_selected_edges(&[]));
    }
    #[test]
    fn disconnected_pair_warns_without_bmo_call() {
        let (mut o, mut r) = (vec![obj(vec![e(0, 1, true), e(2, 3, true)], 0, true)], Vec::new());
        assert_eq!(edbm_space_edge_loops_evenly_exec(&mut o, Default::default(), &mut r),
                   OperatorStatus::Cancelled);
        assert!(r[0].contains("2 or more edges") && o[0].bmo_call.is_none());
    }
    #[test]
    fn chain_succeeds_and_passes_locks() {
        let (mut o, mut r) = (vec![obj(vec![e(0, 1, true), e(1, 2, true)], 0, true)], Vec::new());
        let p = SpaceEdgeLoopsEvenlyProps { factor: 2.0, lock: [true, false, true], ..Default::default() };
        assert_eq!(edbm_space_edge_loops_evenly_exec(&mut o, p, &mut r), OperatorStatus::Finished);
        let call = o[0].bmo_call.unwrap();
        assert_eq!(call.factor, 1.0);
        assert_eq!(call.lock, [true, false, true]);
        assert!(o[0].updated && o[0].calc_looptris && o[0].calc_normals);
    }
    #[test]
    fn faces_and_empty_reports() {
        let (mut o, mut r) = (vec![obj(vec![e(0, 1, true), e(1, 2, true)], 1, true)], Vec::new());
        edbm_space_edge_loops_evenly_exec(&mut o, Default::default(), &mut r);
        assert!(r[0].contains("selected faces found"));
        let (mut o, mut r) = (vec![obj(vec![], 0, true)], Vec::new());
        edbm_space_edge_loops_evenly_exec(&mut o, Default::default(), &mut r);
        assert_eq!(r, ["No edges selected"]);
    }
}
