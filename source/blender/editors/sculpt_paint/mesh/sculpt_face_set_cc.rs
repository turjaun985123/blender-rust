// Face set create/init/visibility/edit/gesture operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_face_set.cc";
pub const ORIGINAL_LINES: u32 = 2182;
pub const STATUS: &str = "written-partial: PBVH node tasks, SubdivCCG/BMesh storage, fairing solver, geometry deletion, cursor raycast and undo replaced by stand-in face arrays and plans";
pub type Float3 = [f32; 3];
pub const FACE_SET_NONE_ID: i32 = 0;
pub const FACE_SET_MIN_FADE: f32 = 0.05;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CreateMode { #[default] Masked = 0, Visible = 1, All = 2, Selection = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum InitMode {
    #[default] LooseParts = 0, Materials = 1, Normals = 2, UVSeams = 3,
    Creases = 4, SharpEdges = 5, BevelWeight = 6, FaceSetBoundaries = 8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum VisibilityMode { #[default] Toggle = 0, ShowActive = 1, HideActive = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum EditMode {
    #[default] Grow = 0, Shrink = 1, DeleteGeometry = 2,
    FairPositions = 3, FairTangency = 4,
}
/// Stand-in sculpt mesh data the operators act on.
#[derive(Clone, Debug, Default)]
pub struct FaceSetMesh {
    pub face_sets: Vec<i32>,
    pub hide_poly: Vec<bool>,
    pub face_mask: Vec<f32>,
    pub face_selected: Vec<bool>,
    pub face_material: Vec<i32>,
    pub face_normals: Vec<Float3>,
    /// Face adjacency (shared-edge neighbors).
    pub face_neighbors: Vec<Vec<usize>>,
    /// Boundary keys per shared edge are folded into neighbor pairs whose
    /// separation flag is set in `separated_pairs`.
    pub separated_pairs: Vec<(usize, usize)>,
    pub active_face_set: i32,
    pub color_seed: i32,
}
pub fn find_next_available_id(face_sets: &[i32]) -> i32 {
    let mut id = 1;
    while face_sets.contains(&id) { id += 1; }
    id
}
pub fn initialize_none_to_id(face_sets: &mut [i32], id: i32) {
    for set in face_sets.iter_mut() {
        if *set == FACE_SET_NONE_ID { *set = id; }
    }
}
/// Active face set under the cursor (stand-in: face index from raycast).
pub fn active_update_and_get(mesh: &mut FaceSetMesh, face_under_cursor: Option<usize>) -> i32 {
    if let Some(face) = face_under_cursor {
        if let Some(&id) = mesh.face_sets.get(face) {
            mesh.active_face_set = id;
        }
    }
    mesh.active_face_set
}
pub fn create_face_sets_mesh(face_sets: &mut Option<Vec<i32>>, face_count: usize) -> bool {
    if face_sets.is_none() {
        *face_sets = Some(vec![FACE_SET_NONE_ID; face_count]);
        true
    } else { false }
}
pub fn ensure_face_sets_bmesh(has_layer: &mut bool) -> i32 {
    *has_layer = true;
    0
}
pub fn duplicate_face_sets(face_sets: &[i32]) -> Vec<i32> { face_sets.to_vec() }
pub fn clear_face_sets(face_sets: &mut [i32]) {
    for set in face_sets.iter_mut() { *set = FACE_SET_NONE_ID; }
}
fn vert_unique(vert_face_sets: &[Vec<i32>], vert: usize) -> bool {
    let mut seen: Vec<i32> = Vec::new();
    if let Some(sets) = vert_face_sets.get(vert) {
        for &id in sets {
            if !seen.contains(&id) { seen.push(id); }
        }
    }
    seen.len() <= 1
}
pub fn filter_verts_with_unique_face_sets_mesh(vert_face_sets: &[Vec<i32>],
    unique: bool, verts: &[i32], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        if let Some(&v) = verts.get(i) {
            if v >= 0 && vert_unique(vert_face_sets, v as usize) != unique {
                *factor = 0.0;
            }
        }
    }
}
pub fn filter_verts_with_unique_face_sets_grids(vert_face_sets: &[Vec<i32>],
    unique: bool, grids: &[i32], factors: &mut [f32]) {
    filter_verts_with_unique_face_sets_mesh(vert_face_sets, unique, grids, factors);
}
pub fn filter_verts_with_unique_face_sets_bmesh(vert_face_sets: &[Vec<i32>],
    unique: bool, verts: &[i32], factors: &mut [f32]) {
    filter_verts_with_unique_face_sets_mesh(vert_face_sets, unique, verts, factors);
}
/// Post-change update plan (overlay redraw, PBVH tag).
pub fn face_sets_update(mesh: &FaceSetMesh) -> Vec<&'static str> {
    let _ = mesh;
    vec!["tag_pbvh_update", "tag_overlay_redraw"]
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext { pub sculpt_mode: bool, pub view3d: bool, pub has_object: bool }
pub fn sculpt_mode_poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
pub fn sculpt_mode_poll_view3d(ctx: &PollContext) -> bool {
    sculpt_mode_poll(ctx) && ctx.view3d
}
pub fn create_op_exec(mode: CreateMode, mesh: &mut FaceSetMesh) -> bool {
    let new_id = find_next_available_id(&mesh.face_sets);
    for i in 0..mesh.face_sets.len() {
        let assign = match mode {
            CreateMode::Masked => mesh.face_mask.get(i).copied().unwrap_or(0.0) > 0.5,
            CreateMode::Visible => !mesh.hide_poly.get(i).copied().unwrap_or(false),
            CreateMode::All => true,
            CreateMode::Selection => mesh.face_selected.get(i).copied().unwrap_or(false),
        };
        if assign { mesh.face_sets[i] = new_id; }
    }
    mesh.active_face_set = new_id;
    true
}
fn flood_fill(mesh: &FaceSetMesh, start: usize, assigned: &[bool],
    can_cross: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut region = Vec::new();
    let mut stack = vec![start];
    let mut seen = vec![false; mesh.face_sets.len()];
    seen[start] = true;
    while let Some(face) = stack.pop() {
        region.push(face);
        if let Some(neighbors) = mesh.face_neighbors.get(face) {
            for &n in neighbors {
                if n < seen.len() && !seen[n] && !assigned[n] && can_cross(face, n) {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
    }
    region
}
/// Init face sets by flood-filling regions separated per mode; `threshold`
/// applies to normals/crease/bevel modes (default 0.5, range 0..1).
pub fn init_op_exec(mode: InitMode, threshold: f32, mesh: &mut FaceSetMesh) -> bool {
    let separated = |a: usize, b: usize, mesh: &FaceSetMesh| -> bool {
        mesh.separated_pairs.contains(&(a, b)) || mesh.separated_pairs.contains(&(b, a))
    };
    let old_sets = mesh.face_sets.clone();
    let mut assigned = vec![false; mesh.face_sets.len()];
    let mut next_id = 1;
    for start in 0..mesh.face_sets.len() {
        if assigned[start] { continue; }
        // FaceSetBoundaries keeps existing ids per region where possible.
        let region = {
    let can_cross = |a: usize, b: usize| -> bool {
        match mode {
            InitMode::LooseParts => true,
            InitMode::Materials => {
                mesh.face_material.get(a) == mesh.face_material.get(b)
            }
            InitMode::Normals => {
                let (na, nb) = (mesh.face_normals.get(a).copied().unwrap_or([0.0; 3]),
                    mesh.face_normals.get(b).copied().unwrap_or([0.0; 3]));
                na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2] >= threshold
            }
            InitMode::FaceSetBoundaries => mesh.face_sets[a] == mesh.face_sets[b],
            InitMode::UVSeams | InitMode::Creases | InitMode::SharpEdges
            | InitMode::BevelWeight => !separated(a, b, mesh),
        }
    };
        flood_fill(mesh, start, &assigned, &can_cross)
        };
        let id = if mode == InitMode::FaceSetBoundaries
            && old_sets[start] != FACE_SET_NONE_ID {
            old_sets[start]
        } else {
            let id = next_id;
            next_id += 1;
            id
        };
        if id >= next_id { next_id = id + 1; }
        for face in region {
            mesh.face_sets[face] = id;
            assigned[face] = true;
        }
    }
    true
}
pub fn show_all(mesh: &mut FaceSetMesh) {
    for hide in mesh.hide_poly.iter_mut() { *hide = false; }
}
pub fn change_visibility_exec(mode: VisibilityMode, active_face_set: i32,
    mesh: &mut FaceSetMesh) -> bool {
    let any_hidden = mesh.hide_poly.iter().any(|h| *h);
    for i in 0..mesh.hide_poly.len() {
        let is_active = mesh.face_sets.get(i).copied().unwrap_or(0) == active_face_set;
        mesh.hide_poly[i] = match mode {
            // Toggle: if anything is hidden, show all; else hide others.
            VisibilityMode::Toggle => if any_hidden { false } else { !is_active },
            VisibilityMode::ShowActive => !is_active,
            VisibilityMode::HideActive => is_active,
        };
    }
    true
}
pub fn randomize_colors_exec(mesh: &mut FaceSetMesh) -> bool {
    mesh.color_seed = mesh.color_seed.wrapping_add(1);
    true
}
/// Deterministic viewport color for a face set id under a color seed.
pub fn face_set_color(id: i32, seed: i32) -> Float3 {
    let mut h = (id as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (seed as u64).wrapping_mul(0xBF58476D1CE4E5B9);
    let mut channel = || {
        h ^= h << 13; h ^= h >> 7; h ^= h << 17;
        0.25 + (h >> 40) as f32 / (1u64 << 24) as f32 * 0.75
    };
    [channel(), channel(), channel()]
}
pub fn edit_grow_shrink(mode: EditMode, active_face_set: i32,
    modify_hidden: bool, mesh: &mut FaceSetMesh) {
    let old = mesh.face_sets.clone();
    for i in 0..mesh.face_sets.len() {
        if !modify_hidden && mesh.hide_poly.get(i).copied().unwrap_or(false) {
            continue;
        }
        let neighbor_active = mesh.face_neighbors.get(i).map_or(false, |ns| {
            ns.iter().any(|&n| old.get(n).copied().unwrap_or(0) == active_face_set)
        });
        match mode {
            EditMode::Grow => {
                if old[i] != active_face_set && neighbor_active {
                    mesh.face_sets[i] = active_face_set;
                }
            }
            EditMode::Shrink => {
                if old[i] == active_face_set {
                    let neighbor_other = mesh.face_neighbors.get(i).map_or(false, |ns| {
                        ns.iter().any(|&n| old.get(n).copied().unwrap_or(0) != active_face_set)
                    });
                    if neighbor_other { mesh.face_sets[i] = FACE_SET_NONE_ID; }
                }
            }
            _ => {}
        }
    }
}
pub fn check_single_face_set(mesh: &FaceSetMesh) -> bool {
    let mut seen: Vec<i32> = Vec::new();
    for &id in &mesh.face_sets {
        if id != FACE_SET_NONE_ID && !seen.contains(&id) { seen.push(id); }
    }
    seen.len() <= 1
}
/// Delete-geometry plan: faces of the active set to remove.
pub fn delete_geometry(active_face_set: i32, mesh: &FaceSetMesh) -> Vec<usize> {
    mesh.face_sets.iter().enumerate()
        .filter(|(_, id)| **id == active_face_set).map(|(i, _)| i).collect()
}
/// Fairing plan: verts of the active set, depth by mode, scaled by strength.
#[derive(Clone, Debug)]
pub struct FairingPlan {
    pub faces: Vec<usize>,
    pub depth: &'static str,
    pub strength: f32,
}
pub fn edit_fairing(mode: EditMode, active_face_set: i32, strength: f32,
    mesh: &FaceSetMesh) -> FairingPlan {
    FairingPlan {
        faces: delete_geometry(active_face_set, mesh),
        depth: if mode == EditMode::FairTangency { "MESH_FAIRING_DEPTH_TANGENCY" }
            else { "MESH_FAIRING_DEPTH_POSITION" },
        strength,
    }
}
pub fn edit_is_operation_valid(mode: EditMode, mesh: &FaceSetMesh) -> bool {
    // Deleting the only face set would delete the whole mesh.
    !(mode == EditMode::DeleteGeometry && check_single_face_set(mesh))
}
#[derive(Clone, Debug)]
pub enum EditResult {
    Modified,
    DeleteFaces(Vec<usize>),
    Fair(FairingPlan),
    Cancelled,
}
pub fn edit_op_exec(mode: EditMode, active_face_set: i32, strength: f32,
    modify_hidden: bool, mesh: &mut FaceSetMesh) -> EditResult {
    if !edit_is_operation_valid(mode, mesh) { return EditResult::Cancelled; }
    match mode {
        EditMode::Grow | EditMode::Shrink => {
            edit_grow_shrink(mode, active_face_set, modify_hidden, mesh);
            EditResult::Modified
        }
        EditMode::DeleteGeometry => {
            EditResult::DeleteFaces(delete_geometry(active_face_set, mesh))
        }
        EditMode::FairPositions | EditMode::FairTangency => {
            EditResult::Fair(edit_fairing(mode, active_face_set, strength, mesh))
        }
    }
}
pub fn fill_factor_from_hide_and_mask(mesh: &FaceSetMesh, face_indices: &[i32],
    factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        let face = face_indices.get(i).copied().unwrap_or(-1);
        if face < 0 { *factor = 0.0; continue; }
        let hidden = mesh.hide_poly.get(face as usize).copied().unwrap_or(false);
        let mask = mesh.face_mask.get(face as usize).copied().unwrap_or(0.0);
        *factor = if hidden { FACE_SET_MIN_FADE }
            else { (1.0 - mask).max(FACE_SET_MIN_FADE) };
    }
}
pub fn calc_face_centers(faces: &[Vec<i32>], positions: &[Float3],
    face_indices: &[i32], centers: &mut [Float3]) {
    for (i, center) in centers.iter_mut().enumerate() {
        *center = [0.0; 3];
        let face = face_indices.get(i).copied().unwrap_or(-1);
        if face < 0 { continue; }
        if let Some(verts) = faces.get(face as usize) {
            let mut count = 0usize;
            for &v in verts {
                if let Some(p) = positions.get(v as usize) {
                    for a in 0..3 { center[a] += p[a]; }
                    count += 1;
                }
            }
            if count > 0 {
                for a in 0..3 { center[a] /= count as f32; }
            }
        }
    }
}
pub fn calc_face_indices_grids(grid_face_offsets: &[i32], grids: &[i32],
    face_indices: &mut [i32]) {
    for (i, out) in face_indices.iter_mut().enumerate() {
        *out = grids.get(i)
            .and_then(|&g| grid_face_offsets.get(g as usize)).copied().unwrap_or(-1);
    }
}
/// Gesture operation: assign a new face set to faces inside the gesture.
#[derive(Clone, Debug, Default)]
pub struct FaceSetOperation {
    pub new_face_set_id: i32,
    pub affected_faces: Vec<usize>,
}
pub fn gesture_begin(mesh: &FaceSetMesh) -> FaceSetOperation {
    FaceSetOperation {
        new_face_set_id: find_next_available_id(&mesh.face_sets),
        affected_faces: Vec::new(),
    }
}
pub fn gesture_apply_mesh(operation: &mut FaceSetOperation, mesh: &mut FaceSetMesh,
    face_inside: &[bool]) {
    for (i, inside) in face_inside.iter().enumerate() {
        if *inside && i < mesh.face_sets.len() {
            mesh.face_sets[i] = operation.new_face_set_id;
            operation.affected_faces.push(i);
        }
    }
}
pub fn gesture_apply_bmesh(operation: &mut FaceSetOperation, mesh: &mut FaceSetMesh,
    face_inside: &[bool]) {
    gesture_apply_mesh(operation, mesh, face_inside);
}
pub fn gesture_apply_for_symmetry_pass(operation: &mut FaceSetOperation,
    mesh: &mut FaceSetMesh, face_inside: &[bool]) {
    gesture_apply_mesh(operation, mesh, face_inside);
}
pub fn gesture_end(operation: &FaceSetOperation, mesh: &mut FaceSetMesh) {
    mesh.active_face_set = operation.new_face_set_id;
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub mode_items: &'static [(i32, &'static str)],
}
pub fn operator_table() -> Vec<OperatorType> {
    vec![
        OperatorType { name: "Create Face Set", idname: "SCULPT_OT_face_sets_create",
            description: "Create a new face set",
            flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
            mode_items: &[(0, "MASKED"), (1, "VISIBLE"), (2, "ALL"), (3, "SELECTION")] },
        OperatorType { name: "Init Face Sets", idname: "SCULPT_OT_face_sets_init",
            description: "Initializes all face sets in the mesh",
            flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
            mode_items: &[(0, "LOOSE_PARTS"), (1, "MATERIALS"), (2, "NORMALS"),
                (3, "UV_SEAMS"), (4, "CREASES"), (6, "BEVEL_WEIGHT"),
                (5, "SHARP_EDGES"), (8, "FACE_SET_BOUNDARIES")] },
        OperatorType { name: "Face Sets Visibility",
            idname: "SCULPT_OT_face_set_change_visibility",
            description: "Change the visibility of the face sets of the sculpt",
            flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"],
            mode_items: &[(0, "TOGGLE"), (1, "SHOW_ACTIVE"), (2, "HIDE_ACTIVE")] },
        OperatorType { name: "Randomize Face Sets Colors",
            idname: "SCULPT_OT_face_sets_randomize_colors",
            description: "Generates a new set of random colors to render the face sets in the viewport",
            flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], mode_items: &[] },
        OperatorType { name: "Edit Face Set", idname: "SCULPT_OT_face_set_edit",
            description: "Edits the current active face set",
            flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"],
            mode_items: &[(0, "GROW"), (1, "SHRINK"), (2, "DELETE_GEOMETRY"),
                (3, "FAIR_POSITIONS"), (4, "FAIR_TANGENCY")] },
        OperatorType { name: "Face Set Lasso Gesture",
            idname: "SCULPT_OT_face_set_polyline_gesture",
            description: "Add a face set in a shape defined by the cursor",
            flags: &["OPTYPE_DEPENDS_ON_CURSOR"], mode_items: &[] },
        OperatorType { name: "Face Set Box Gesture",
            idname: "SCULPT_OT_face_set_box_gesture",
            description: "Add a face set in a rectangle defined by the cursor",
            flags: &["OPTYPE_REGISTER"], mode_items: &[] },
        OperatorType { name: "Face Set Lasso Gesture",
            idname: "SCULPT_OT_face_set_lasso_gesture",
            description: "Add a face set in a shape defined by the cursor",
            flags: &["OPTYPE_DEPENDS_ON_CURSOR"], mode_items: &[] },
        OperatorType { name: "Face Set Line Gesture",
            idname: "SCULPT_OT_face_set_line_gesture",
            description: "Add a face set to one side of a line defined by the cursor",
            flags: &["OPTYPE_REGISTER"], mode_items: &[] },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> FaceSetMesh {
        FaceSetMesh {
            face_sets: vec![1, 1, 2, 2],
            hide_poly: vec![false; 4],
            face_mask: vec![1.0, 0.0, 0.0, 0.0],
            face_neighbors: vec![vec![1], vec![0, 2], vec![1, 3], vec![2]],
            active_face_set: 1,
            ..Default::default()
        }
    }
    #[test]
    fn create_init_visibility_edit() {
        let mut m = mesh();
        create_op_exec(CreateMode::Masked, &mut m);
        assert_eq!(m.face_sets[0], 3);
        let mut m2 = mesh();
        m2.face_material = vec![0, 0, 1, 1];
        init_op_exec(InitMode::Materials, 0.5, &mut m2);
        assert_eq!(m2.face_sets, vec![1, 1, 2, 2]);
        change_visibility_exec(VisibilityMode::HideActive, 1, &mut m2);
        assert_eq!(m2.hide_poly, vec![true, true, false, false]);
        let mut m3 = mesh();
        edit_grow_shrink(EditMode::Grow, 1, false, &mut m3);
        assert_eq!(m3.face_sets, vec![1, 1, 1, 2]);
        assert_eq!(operator_table().len(), 9);
    }
}
