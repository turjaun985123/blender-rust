//! Set Sharpness by Angle operator (`MESH_OT_set_sharpness_by_angle`).
//! Mirrors `editmesh_set_sharpness_by_angle.cc` (namespace
//! `blender::ed::mesh`): for each selected edge with exactly two
//! incident faces, mark it sharp when the angle between the face
//! normals is at least the limit angle, smooth otherwise. With
//! `extend`, already-sharp edges are left alone. Objects whose edges
//! actually changed get a loop-normal-space update, a depsgraph
//! geometry tag and a geometry notifier. Always finishes.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_set_sharpness_by_angle.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
}

/// One BMesh edge stand-in. `face_normals` is `Some((l1.f.no, l2.f.no))`
/// exactly when `BM_edge_loop_pair` succeeds (manifold edge with two
/// loops); `smooth` is the `BM_ELEM_SMOOTH` flag (sharp == !smooth).
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub selected: bool,
    pub smooth: bool,
    pub face_normals: Option<(Vec3, Vec3)>,
}
impl Edge {
    pub fn is_sharp(&self) -> bool { !self.smooth }
}

/// One edit-mode object; the bools record the post-change side effects.
#[derive(Clone, Debug, Default)]
pub struct EditObject {
    pub edges: Vec<Edge>,
    pub lnorspace_updated: bool,
    pub deg_tagged_geometry: bool,
    pub notified_geom_data: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct SetSharpnessProps {
    /// Limit angle in radians (RNA `PROP_ANGLE`).
    pub angle: f32,
    pub extend: bool,
}
impl Default for SetSharpnessProps {
    fn default() -> Self { Self { angle: 30.0f32.to_radians(), extend: false } }
}
impl SetSharpnessProps {
    /// RNA range 0.01..=180 degrees, soft range 1..=180 degrees.
    pub fn clamped(mut self) -> Self {
        self.angle = self.angle.clamp(0.01f32.to_radians(), std::f32::consts::PI);
        self
    }
}

/// `set_sharpness_by_angle_exec`.
pub fn set_sharpness_by_angle_exec(
    objects: &mut [EditObject],
    props: SetSharpnessProps,
) -> OperatorStatus {
    let props = props.clamped();
    let angle_limit_cos = props.angle.cos();
    for object in objects.iter_mut() {
        let mut changed = false;
        for e in object.edges.iter_mut() {
            if !e.selected { continue; }
            let prev_sharp = e.is_sharp();
            if props.extend && prev_sharp { continue; }
            let Some((n1, n2)) = e.face_normals else { continue };
            let angle_cos = n1.dot(n2);
            let sharp = angle_cos <= angle_limit_cos;
            e.smooth = !sharp;
            changed = changed || sharp != prev_sharp;
        }
        if changed {
            object.lnorspace_updated = true; // BKE_editmesh_lnorspace_update
            object.deg_tagged_geometry = true; // ID_RECALC_GEOMETRY
            object.notified_geom_data = true; // NC_GEOM | ND_DATA
        }
    }
    OperatorStatus::Finished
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

/// `MESH_OT_set_sharpness_by_angle`.
pub const MESH_OT_SET_SHARPNESS_BY_ANGLE: OperatorDef = OperatorDef {
    idname: "MESH_OT_set_sharpness_by_angle",
    name: "Set Sharpness by Angle",
    description: "Set edge sharpness based on the angle between neighboring faces",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    poll: "ED_operator_editmesh",
    exec: "set_sharpness_by_angle_exec",
    props: &[
        ("angle", "Angle", "", "PROP_ANGLE, default 30deg, range 0.01..=180deg, soft 1..=180deg"),
        ("extend", "Extend", "Add new sharp edges without clearing existing sharp edges", "default false"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn edge(selected: bool, smooth: bool, deg: Option<f32>) -> Edge {
        let normals = deg.map(|d| (Vec3([0.0, 0.0, 1.0]),
            Vec3([d.to_radians().sin(), 0.0, d.to_radians().cos()])));
        Edge { selected, smooth, face_normals: normals }
    }
    fn run(edges: Vec<Edge>, extend: bool) -> EditObject {
        let mut o = vec![EditObject { edges, ..Default::default() }];
        let p = SetSharpnessProps { extend, ..Default::default() };
        assert_eq!(set_sharpness_by_angle_exec(&mut o, p), OperatorStatus::Finished);
        o.into_iter().next().unwrap()
    }
    #[test]
    fn steep_edge_becomes_sharp_flat_stays_smooth() {
        let o = run(vec![edge(true, true, Some(90.0)), edge(true, true, Some(10.0))], false);
        assert!(o.edges[0].is_sharp() && !o.edges[1].is_sharp());
        assert!(o.lnorspace_updated && o.deg_tagged_geometry && o.notified_geom_data);
    }
    #[test]
    fn unselected_and_nonmanifold_untouched_no_side_effects() {
        let o = run(vec![edge(false, true, Some(90.0)), edge(true, true, None)], false);
        assert!(o.edges.iter().all(|e| !e.is_sharp()));
        assert!(!o.lnorspace_updated && !o.deg_tagged_geometry && !o.notified_geom_data);
    }
    #[test]
    fn extend_keeps_existing_sharp() {
        // Flat but already sharp: without extend it would clear.
        assert!(run(vec![edge(true, false, Some(0.0))], true).edges[0].is_sharp());
        assert!(!run(vec![edge(true, false, Some(0.0))], false).edges[0].is_sharp());
    }
    #[test]
    fn exactly_at_limit_is_sharp() {
        // angle_cos <= cos(limit): equality counts as sharp upstream.
        let o = run(vec![edge(true, true, Some(30.0))], false);
        assert!(o.edges[0].is_sharp());
    }
}
