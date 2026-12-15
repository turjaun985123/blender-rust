//! Relax Edge Loops operator (`MESH_OT_relax_edge_loops`).
//! Mirrors `editmesh_relax_edge_loops.cc`: per edit-mode object, skip
//! objects with faces selected or fewer than two edges selected, else
//! delegate to the BMesh `relax_edge_loops` operator over selected
//! edges. If nothing changed, warn why. The BMesh operator itself
//! (`bmo_relax_edge_loops.cc`) is a callback stand-in here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_relax_edge_loops.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

pub const RELAX_EDGE_LOOPS_INTERP_CUBIC: i32 = 0;
pub const RELAX_EDGE_LOOPS_INTERP_LINEAR: i32 = 1;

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
    EnumItem { value: RELAX_EDGE_LOOPS_INTERP_CUBIC, identifier: "CUBIC", name: "Cubic",
               description: "Natural cubic spline, smooth results" },
    EnumItem { value: RELAX_EDGE_LOOPS_INTERP_LINEAR, identifier: "LINEAR", name: "Linear",
               description: "Relax edge loops using linear interpolation" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelaxEdgeLoopsProps {
    pub interpolation: i32,
    pub iterations: i32,
    pub even_spacing: bool,
}
impl Default for RelaxEdgeLoopsProps {
    fn default() -> Self {
        Self { interpolation: RELAX_EDGE_LOOPS_INTERP_CUBIC, iterations: 1, even_spacing: true }
    }
}
impl RelaxEdgeLoopsProps {
    pub fn clamped(mut self) -> Self {
        self.iterations = self.iterations.clamp(1, 25);
        if !PROP_INTERPOLATION_ITEMS.iter().any(|i| i.value == self.interpolation) {
            self.interpolation = RELAX_EDGE_LOOPS_INTERP_CUBIC;
        }
        self
    }
}

/// One edit-mode object: BMesh selection counters plus records of the
/// `EDBM_op_callf` / `EDBM_update` calls. `bmo_succeeds` models whether
/// the BMesh operator found a relaxable loop.
#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub totedgesel: i32,
    pub totfacesel: i32,
    pub bmo_succeeds: bool,
    pub updated: bool,
    pub calc_looptris: bool,
    pub calc_normals: bool,
    pub bmo_call: Option<RelaxEdgeLoopsProps>,
}

/// `edbm_relax_edge_loops_exec`. Warnings go to `reports` (RPT_WARNING).
pub fn edbm_relax_edge_loops_exec(
    objects: &mut [EditObject],
    props: RelaxEdgeLoopsProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    let props = props.clamped();
    let (mut changed, mut has_edges, mut has_faces) = (false, false, false);
    for ob in objects.iter_mut() {
        if ob.totedgesel > 0 { has_edges = true; }
        if ob.totfacesel > 0 { has_faces = true; continue; }
        if ob.totedgesel < 2 { continue; }
        ob.bmo_call = Some(props); // geom=BM_ELEM_SELECT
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

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub exec: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

/// `MESH_OT_relax_edge_loops`.
pub const MESH_OT_RELAX_EDGE_LOOPS: OperatorDef = OperatorDef {
    idname: "MESH_OT_relax_edge_loops",
    name: "Relax Edge Loops",
    description: "Relax the loop, so it is smoother",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    poll: "ED_operator_editmesh",
    exec: "edbm_relax_edge_loops_exec",
    props: &[
        ("iterations", "Iterations", "Number of times the loop is relaxed", "default 1, range 1..=25"),
        ("even_spacing", "Space Evenly", "Distribute vertices at constant distances along the loop", "default true"),
        ("interpolation", "Interpolation", "Algorithm used for interpolation", "CUBIC|LINEAR"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn obj(edges: i32, faces: i32, ok: bool) -> EditObject {
        EditObject { totedgesel: edges, totfacesel: faces, bmo_succeeds: ok, ..Default::default() }
    }
    #[test]
    fn no_edges_warns() {
        let (mut o, mut r) = ([obj(0, 0, true)], Vec::new());
        assert_eq!(edbm_relax_edge_loops_exec(&mut o, Default::default(), &mut r), OperatorStatus::Cancelled);
        assert_eq!(r, ["No edges selected"]);
        assert!(o[0].bmo_call.is_none());
    }
    #[test]
    fn faces_skip_and_warn() {
        let (mut o, mut r) = ([obj(4, 2, true)], Vec::new());
        assert_eq!(edbm_relax_edge_loops_exec(&mut o, Default::default(), &mut r), OperatorStatus::Cancelled);
        assert!(r[0].contains("selected faces found") && !o[0].updated);
    }
    #[test]
    fn single_edge_not_loop_and_bmo_failure() {
        let (mut o, mut r) = ([obj(1, 0, true)], Vec::new());
        edbm_relax_edge_loops_exec(&mut o, Default::default(), &mut r);
        assert!(r[0].contains("2 or more edges"));
        let (mut o, mut r) = ([obj(5, 0, false)], Vec::new());
        assert_eq!(edbm_relax_edge_loops_exec(&mut o, Default::default(), &mut r), OperatorStatus::Cancelled);
        assert!(o[0].bmo_call.is_some() && !o[0].updated);
    }
    #[test]
    fn success_updates_clamps() {
        let (mut o, mut r) = ([obj(3, 0, true), obj(0, 1, true)], Vec::new());
        let p = RelaxEdgeLoopsProps { iterations: 99, ..Default::default() };
        assert_eq!(edbm_relax_edge_loops_exec(&mut o, p, &mut r), OperatorStatus::Finished);
        assert!(r.is_empty() && o[0].updated && o[0].calc_looptris && o[0].calc_normals);
        assert_eq!(o[0].bmo_call.unwrap().iterations, 25);
        assert!(!o[1].updated);
    }
}
