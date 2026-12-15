//! Knife Project operator (`MESH_OT_knife_project`), mirroring
//! `editmesh_knife_project.cc`: wire/boundary outlines of other selected
//! (non-edit) objects are projected to screen-space polygons and used as
//! knife cuts on the edit objects; afterwards only tagged faces stay
//! selected, in face select mode.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_knife_project.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectKind { Mesh, Font, CurvesLegacy, Surf, #[default] Other }
impl ObjectKind {
    pub fn yields_polys(self, has_eval_data: bool) -> bool {
        has_eval_data || matches!(self, ObjectKind::Mesh | ObjectKind::Font
            | ObjectKind::CurvesLegacy | ObjectKind::Surf)
    }
    pub fn needs_temp_mesh_free(self, has_eval_data: bool) -> bool {
        !has_eval_data && matches!(self, ObjectKind::Font
            | ObjectKind::CurvesLegacy | ObjectKind::Surf)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CutterObject {
    pub kind: ObjectKind, pub in_edit_mode: bool, pub has_eval_data: bool,
    pub wire_loops: Vec<Vec<[f32; 3]>>, pub boundary_loops: Vec<Vec<[f32; 3]>>,
    pub cyclic: Vec<bool>, pub proj: [[f32; 4]; 2],
}

fn project(proj: &[[f32; 4]; 2], co: [f32; 3]) -> [f32; 2] {
    let mut out = [0.0f32; 2];
    for (i, row) in proj.iter().enumerate() {
        out[i] = row[0] * co[0] + row[1] * co[1] + row[2] * co[2] + row[3];
    }
    out
}

/// Wire loops first, then boundary; cyclic loops repeat the first point.
pub fn knifeproject_poly_from_object(ob: &CutterObject) -> Vec<Vec<[f32; 2]>> {
    if !ob.kind.yields_polys(ob.has_eval_data) { return Vec::new(); }
    let mut polys = Vec::new();
    for (i, lp) in ob.wire_loops.iter().chain(ob.boundary_loops.iter()).enumerate() {
        if lp.is_empty() { continue; }
        let mut poly: Vec<[f32; 2]> = lp.iter().map(|&co| project(&ob.proj, co)).collect();
        if ob.cyclic.get(i).copied().unwrap_or(false) { poly.push(poly[0]); }
        polys.push(poly);
    }
    polys
}

#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub face_selected: Vec<bool>, pub face_tagged: Vec<bool>,
    pub vert_selected: Vec<bool>, pub edge_selected: Vec<bool>,
    pub select_mode: [bool; 3],
}
#[derive(Clone, Debug, Default)]
pub struct KnifeProjectResult {
    pub polys: Vec<Vec<[f32; 2]>>, pub cut_through: bool,
    pub error: Option<&'static str>,
}

pub fn knifeproject_exec(cutters: &[CutterObject], edit_objects: &mut [EditObject],
    cut_through: bool) -> (OperatorStatus, KnifeProjectResult) {
    let mut polys = Vec::new();
    for ob in cutters {
        if ob.in_edit_mode { continue; }
        polys.extend(knifeproject_poly_from_object(ob));
    }
    if polys.is_empty() {
        return (OperatorStatus::Cancelled, KnifeProjectResult { polys, cut_through,
            error: Some("No other selected objects have wire or boundary edges to use for projection") });
    }
    // EDBM_mesh_knife(vc, objects, polys, true, cut_through) in upstream;
    // stand-in records polys/cut_through, trusts face_tagged as its output.
    for ob in edit_objects.iter_mut() {
        ob.vert_selected.iter_mut().for_each(|s| *s = false);
        ob.edge_selected.iter_mut().for_each(|s| *s = false);
        for (sel, tagged) in ob.face_selected.iter_mut().zip(ob.face_tagged.iter()) {
            *sel = *tagged;
        }
        ob.select_mode = [false, false, true];
    }
    (OperatorStatus::Finished, KnifeProjectResult { polys, cut_through, error: None })
}

/// Even-odd point-in-polygon over a projected cutter outline.
pub fn point_in_poly(poly: &[[f32; 2]], p: [f32; 2]) -> bool {
    let n = poly.len();
    if n < 3 { return false; }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if (yi > p[1]) != (yj > p[1]) {
            let x = xi + (p[1] - yi) / (yj - yi) * (xj - xi);
            if p[0] < x { inside = !inside; }
        }
        j = i;
    }
    inside
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str }
pub const MESH_OT_KNIFE_PROJECT: OperatorDef = OperatorDef {
    name: "Knife Project", idname: "MESH_OT_knife_project",
    description: "Use other objects outlines and boundaries to project knife cuts",
    poll: "ED_operator_editmesh_region_view3d", flags: "REGISTER|UNDO|BLOCKING" };
pub const CUT_THROUGH_PROP: (&str, &str, bool) =
    ("cut_through", "Cut through all faces, not just visible ones", false);

#[cfg(test)]
mod tests {
    use super::*;
    fn cutter() -> CutterObject {
        CutterObject { kind: ObjectKind::Mesh, in_edit_mode: false, has_eval_data: false,
            wire_loops: vec![vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]],
            boundary_loops: vec![], cyclic: vec![true],
            proj: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]] }
    }
    #[test]
    fn cyclic_poly_and_point_test() {
        let polys = knifeproject_poly_from_object(&cutter());
        assert_eq!(polys[0].len(), 4);
        assert_eq!(polys[0][0], polys[0][3]);
        assert!(point_in_poly(&polys[0], [0.8, 0.1]));
        assert!(!point_in_poly(&polys[0], [0.1, 0.8]));
    }
    #[test]
    fn exec_selects_tagged_only() {
        let mut edit = vec![EditObject { face_selected: vec![true, true],
            face_tagged: vec![false, true], vert_selected: vec![true],
            edge_selected: vec![true], select_mode: [true, true, true] }];
        let (st, res) = knifeproject_exec(&[cutter()], &mut edit, true);
        assert_eq!(st, OperatorStatus::Finished);
        assert!(res.cut_through);
        assert_eq!(edit[0].face_selected, vec![false, true]);
        assert_eq!(edit[0].select_mode, [false, false, true]);
    }
    #[test]
    fn no_cutters_error() {
        let (st, res) = knifeproject_exec(&[], &mut [], false);
        assert_eq!(st, OperatorStatus::Cancelled);
        assert!(res.error.is_some());
    }
}
