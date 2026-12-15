//! Voxel and QuadriFlow remesh operators.
//! Mirrors `object_remesh.cc`: the shared remesh poll with its refusal
//! messages, voxel remesh exec (isovalue, fix-poles, reproject flags),
//! the interactive voxel-size modal operator (grid-line caps, slow
//! shift-drag, confirm/cancel), manifold-consistency checking, and the
//! QuadriFlow job (target-face derivation, symmetry halving, status).

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_remesh.cc";
pub const ORIGINAL_LINES: u32 = 1221;
pub const STATUS: &str =
    "written-partial: OpenVDB voxel meshing, QuadriFlow solver, GPU grid drawing and wmJob threading omitted; poll/modal/target/manifold logic written over stand-ins";

pub const ME_REMESH_REPROJECT_VOLUME: u32 = 1 << 0;
pub const ME_REMESH_FIX_POLES: u32 = 1 << 1;
pub const ME_REMESH_REPROJECT_ATTRIBUTES: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Edit, Sculpt, Other }

#[derive(Clone, Debug)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[usize; 2]>,
    /// Per-corner vertex and edge indices.
    pub corner_verts: Vec<usize>,
    pub corner_edges: Vec<usize>,
    pub faces_num: usize,
    pub remesh_voxel_size: f32,
    pub remesh_voxel_adaptivity: f32,
    pub flag: u32,
    pub symmetry: u32,
    pub sharp_face_first: bool,
    pub smooth: bool,
    pub area: f32,
}
impl Default for Mesh {
    fn default() -> Self {
        Self { positions: Vec::new(), edges: Vec::new(), corner_verts: Vec::new(),
               corner_edges: Vec::new(), faces_num: 0, remesh_voxel_size: 0.1,
               remesh_voxel_adaptivity: 0.0, flag: 0, symmetry: 0,
               sharp_face_first: false, smooth: true, area: 0.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub is_mesh: bool,
    pub has_data: bool,
    pub editable: bool,
    pub data_editable: bool,
    pub data_is_override_library: bool,
    pub mode: ObjectMode,
    pub dyntopo_active: bool,
    pub uses_multires: bool,
    pub mesh: Mesh,
    pub recalc_geometry: bool,
    pub notified_data: bool,
    pub sculpt_undo_pushed: bool,
}
impl Object {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), is_mesh: true, has_data: true, editable: true,
               data_editable: true, data_is_override_library: false, mode: ObjectMode::Object,
               dyntopo_active: false, uses_multires: false, mesh: Mesh::default(),
               recalc_geometry: false, notified_data: false, sculpt_undo_pushed: false }
    }
}

/// `object_remesh_poll`, returning the poll message on refusal.
pub fn object_remesh_poll(ob: Option<&Object>) -> Result<(), &'static str> {
    let Some(ob) = ob else { return Err("") };
    if !ob.has_data { return Err(""); }
    if !ob.editable || !ob.data_editable || ob.data_is_override_library {
        return Err("The remesher cannot work on linked or override data");
    }
    if ob.mode == ObjectMode::Edit {
        return Err("The remesher cannot run from edit mode");
    }
    if ob.mode == ObjectMode::Sculpt && ob.dyntopo_active {
        return Err("The remesher cannot run with dyntopo activated");
    }
    if ob.uses_multires {
        return Err("The remesher cannot run with a Multires modifier in the modifier stack");
    }
    if !ob.is_mesh { return Err(""); }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Debug, Default)]
pub struct Reports(pub Vec<String>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelRemeshPlan {
    pub voxel_size: f32,
    pub adaptivity: f32,
    pub isovalue: f32,
    pub fix_poles: bool,
    pub reproject_volume: bool,
    pub reproject_attributes: bool,
    /// Smooth shading for the result when attributes are not reprojected.
    pub smooth_result: Option<bool>,
}

/// Plan half of `voxel_remesh_exec`: validation and flag interpretation
/// that upstream does around `BKE_mesh_remesh_voxel`.
pub fn voxel_remesh_plan(reports: &mut Reports, mesh: &Mesh) -> Option<VoxelRemeshPlan> {
    if mesh.remesh_voxel_size <= 0.0 {
        reports.0.push("Voxel remesher cannot run with a voxel size of 0.0".into());
        return None;
    }
    if mesh.faces_num == 0 { return None; }
    let reproject_volume = mesh.flag & ME_REMESH_REPROJECT_VOLUME != 0;
    let reproject_attributes = mesh.flag & ME_REMESH_REPROJECT_ATTRIBUTES != 0;
    Some(VoxelRemeshPlan {
        voxel_size: mesh.remesh_voxel_size,
        adaptivity: mesh.remesh_voxel_adaptivity,
        isovalue: if reproject_volume { mesh.remesh_voxel_size * 0.3 } else { 0.0 },
        // Fix-poles only runs with zero adaptivity.
        fix_poles: mesh.flag & ME_REMESH_FIX_POLES != 0 && mesh.remesh_voxel_adaptivity <= 0.0,
        reproject_volume,
        reproject_attributes,
        smooth_result: if reproject_attributes { None } else { Some(!mesh.sharp_face_first) },
    })
}

pub fn voxel_remesh_exec(reports: &mut Reports, ob: &mut Object) -> OperatorStatus {
    let Some(plan) = voxel_remesh_plan(reports, &ob.mesh) else {
        return OperatorStatus::Cancelled;
    };
    if ob.mode == ObjectMode::Sculpt { ob.sculpt_undo_pushed = true; }
    if let Some(smooth) = plan.smooth_result { ob.mesh.smooth = smooth; }
    ob.recalc_geometry = true;
    ob.notified_data = true;
    OperatorStatus::Finished
}

// --- Interactive voxel size ----------------------------------------------

pub const VOXEL_SIZE_EDIT_MAX_GRIDS_LINES: f32 = 500.0;

#[derive(Clone, Debug)]
pub struct VoxelSizeEdit {
    pub init_voxel_size: f32,
    pub voxel_size: f32,
    pub voxel_size_min: f32,
    pub voxel_size_max: f32,
    /// Non-zero while shift (slow drag) is held.
    pub slow_voxel_size: f32,
    pub init_mouse_x: i32,
    pub header: String,
}
impl VoxelSizeEdit {
    /// Invoke: cap max by the preview-plane extent, min by the grid-line
    /// budget (max / 500), clamp the initial size into range.
    pub fn invoke(mesh_voxel_size: f32, preview_extent: f32, mouse_x: i32) -> Self {
        let max = preview_extent.max(0.0001);
        let min = max / VOXEL_SIZE_EDIT_MAX_GRIDS_LINES;
        let init = mesh_voxel_size.clamp(min.max(0.0001), max);
        let mut cd = Self { init_voxel_size: init, voxel_size: init,
            voxel_size_min: min, voxel_size_max: max, slow_voxel_size: 0.0,
            init_mouse_x: mouse_x, header: String::new() };
        cd.update_header();
        cd
    }
    pub fn update_header(&mut self) {
        self.header = format!("Voxel Size: {:.4}  (Enter: confirm, Esc: cancel)", self.voxel_size);
    }
    fn clamp_size(&mut self) {
        self.voxel_size = self.voxel_size
            .clamp(self.voxel_size_min.max(0.0001), self.voxel_size_max);
    }
    /// Mouse move: horizontal delta scaled by min size; shift slows it
    /// to 5% from the size captured when shift was pressed.
    pub fn mouse_move(&mut self, mouse_x: i32) {
        let d = (mouse_x - self.init_mouse_x) as f32 * self.voxel_size_min * 0.25;
        self.voxel_size = if self.slow_voxel_size != 0.0 {
            self.slow_voxel_size + d * 0.05
        } else {
            self.init_voxel_size + d
        };
        self.clamp_size();
        self.update_header();
    }
    pub fn shift_press(&mut self) { self.slow_voxel_size = self.voxel_size; }
    pub fn shift_release(&mut self) { self.slow_voxel_size = 0.0; }
    /// Number of grid lines the draw callback would emit (capped).
    pub fn grid_lines(&self) -> usize {
        ((self.voxel_size_max / self.voxel_size) as usize)
            .min(VOXEL_SIZE_EDIT_MAX_GRIDS_LINES as usize)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalEvent { MouseMove(i32), ShiftPress, ShiftRelease, Confirm, Cancel, Other }

/// Modal dispatch: Esc/right-click cancels (mesh size untouched),
/// Enter/left-click confirms into the mesh.
pub fn voxel_size_edit_modal(
    cd: &mut VoxelSizeEdit, mesh: &mut Mesh, event: ModalEvent,
) -> OperatorStatus {
    match event {
        ModalEvent::Cancel => OperatorStatus::Cancelled,
        ModalEvent::Confirm => {
            mesh.remesh_voxel_size = cd.voxel_size;
            OperatorStatus::Finished
        }
        ModalEvent::MouseMove(x) => { cd.mouse_move(x); OperatorStatus::RunningModal }
        ModalEvent::ShiftPress => { cd.shift_press(); OperatorStatus::RunningModal }
        ModalEvent::ShiftRelease => { cd.shift_release(); OperatorStatus::RunningModal }
        ModalEvent::Other => OperatorStatus::RunningModal,
    }
}

pub fn voxel_size_edit_poll(ob: Option<&Object>) -> bool {
    // Same gates as remesh, minus sculpt/dyntopo concerns upstream keeps.
    object_remesh_poll(ob).is_ok()
}

// --- QuadriFlow ------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum QuadriFlowStatus { Success = 1, Fail = 0, Canceled = -1, NonManifold = -2 }

pub const SYMMETRY_AXES_X: u32 = 1 << 0;
pub const SYMMETRY_AXES_Y: u32 = 1 << 1;
pub const SYMMETRY_AXES_Z: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadriFlowMode { Ratio, EdgeLength, Faces }
impl QuadriFlowMode {
    pub fn items() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("RATIO", "Ratio", "Specify target number of faces relative to the current mesh"),
            ("EDGE_LENGTH", "Edge Length", "Input target edge length in the new mesh"),
            ("FACES", "Faces", "Input target number of faces in the new mesh"),
        ]
    }
}

#[derive(Clone, Debug)]
pub struct QuadriFlowProps {
    pub mode: QuadriFlowMode,
    pub target_ratio: f32,
    pub target_edge_length: f32,
    pub target_faces: i32,
    /// Cached mesh area; negative means "not yet computed".
    pub mesh_area: f32,
    pub seed: i32,
    pub use_mesh_symmetry: bool,
    pub use_preserve_sharp: bool,
    pub use_preserve_boundary: bool,
    pub use_mesh_curvature: bool,
    pub preserve_attributes: bool,
    pub smooth_normals: bool,
}
impl Default for QuadriFlowProps {
    fn default() -> Self {
        Self { mode: QuadriFlowMode::Faces, target_ratio: 1.0, target_edge_length: 0.1,
               target_faces: 4000, mesh_area: -1.0, seed: 0, use_mesh_symmetry: true,
               use_preserve_sharp: false, use_preserve_boundary: false,
               use_mesh_curvature: false, preserve_attributes: false, smooth_normals: false }
    }
}

/// `quadriflow_check`: derive `target_faces` from ratio or edge length
/// (caching mesh area), then halve per symmetry axis for the job.
pub fn quadriflow_target_faces(props: &mut QuadriFlowProps, mesh: &Mesh) -> i32 {
    match props.mode {
        QuadriFlowMode::EdgeLength => {
            if props.mesh_area < 0.0 { props.mesh_area = mesh.area; }
            let edge = props.target_edge_length.max(1e-7);
            props.target_faces = (props.mesh_area / (edge * edge)) as i32;
        }
        QuadriFlowMode::Ratio => {
            props.target_faces = (mesh.faces_num as f32 * props.target_ratio) as i32;
        }
        QuadriFlowMode::Faces => {}
    }
    props.target_faces = props.target_faces.max(1);
    let mut job_faces = props.target_faces;
    if props.use_mesh_symmetry {
        for axis in [SYMMETRY_AXES_X, SYMMETRY_AXES_Y, SYMMETRY_AXES_Z] {
            if mesh.symmetry & axis != 0 { job_faces /= 2; }
        }
    }
    job_faces.max(1)
}

/// Which `target_*` property is editable for the current mode
/// (`quadriflow_poll_property` hides the inactive ones).
pub fn quadriflow_prop_visible(props: &QuadriFlowProps, prop: &str) -> bool {
    match prop {
        "target_ratio" => props.mode == QuadriFlowMode::Ratio,
        "target_edge_length" => props.mode == QuadriFlowMode::EdgeLength,
        "target_faces" => props.mode == QuadriFlowMode::Faces,
        _ => true,
    }
}

/// Manifold + consistent-winding check: no edge with >2 faces, no
/// flipped face (same corner vert twice on an edge), no wire edges,
/// no zero-length edges. Boundary edges count as manifold.
pub fn mesh_is_manifold_consistent(mesh: &Mesh) -> bool {
    let mut edge_faces = vec![0i32; mesh.edges.len()];
    let mut edge_vert: Vec<i64> = vec![-1; mesh.edges.len()];
    for (&vert, &edge) in mesh.corner_verts.iter().zip(&mesh.corner_edges) {
        if edge >= mesh.edges.len() { return false; }
        edge_faces[edge] += 1;
        if edge_faces[edge] > 2 { return false; }
        if edge_vert[edge] == -1 {
            edge_vert[edge] = vert as i64;
        } else if edge_vert[edge] == vert as i64 {
            return false; // flipped surface
        }
    }
    for (i, e) in mesh.edges.iter().enumerate() {
        if edge_faces[i] == 0 { return false; } // wire edge
        let (a, b) = (mesh.positions[e[0]], mesh.positions[e[1]]);
        if (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4) { return false; }
    }
    true
}

#[derive(Clone, Debug)]
pub struct QuadriFlowJob {
    pub target_faces: i32,
    pub seed: i32,
    pub symmetry_axes: u32,
    pub status: QuadriFlowStatus,
    pub is_nonblocking_job: bool,
    pub progress: f32,
}
impl QuadriFlowJob {
    pub fn new(props: &mut QuadriFlowProps, mesh: &Mesh, nonblocking: bool) -> Self {
        let target_faces = quadriflow_target_faces(props, mesh);
        Self { target_faces, seed: props.seed,
               symmetry_axes: if props.use_mesh_symmetry { mesh.symmetry } else { 0 },
               status: QuadriFlowStatus::Success, is_nonblocking_job: nonblocking, progress: 0.0 }
    }
    /// `quadriflow_break_job`: only nonblocking jobs poll the break flag.
    pub fn break_job(&mut self, global_break: bool) -> bool {
        if self.is_nonblocking_job && global_break {
            self.status = QuadriFlowStatus::Canceled;
            return true;
        }
        false
    }
    pub fn update_job(&mut self, progress: f32) { self.progress = progress.clamp(0.0, 1.0); }
}

pub fn quadriflow_remesh_exec(
    reports: &mut Reports, ob: &mut Object, props: &mut QuadriFlowProps,
) -> OperatorStatus {
    if !mesh_is_manifold_consistent(&ob.mesh) {
        reports.0.push("QuadriFlow remesh requires a manifold mesh".into());
        return OperatorStatus::Cancelled;
    }
    let job = QuadriFlowJob::new(props, &ob.mesh, false);
    if job.status != QuadriFlowStatus::Success { return OperatorStatus::Cancelled; }
    if props.smooth_normals { ob.mesh.smooth = true; }
    ob.recalc_geometry = true;
    ob.notified_data = true;
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_voxel_remesh", name: "Voxel Remesh",
        description: "Calculates a new manifold mesh based on the volume of the current mesh. All data layers will be lost",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { idname: "OBJECT_OT_voxel_size_edit", name: "Edit Voxel Size",
        description: "Modify the mesh voxel size interactively used in the voxel remesher",
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "OBJECT_OT_quadriflow_remesh", name: "QuadriFlow Remesh",
        description: "Create a new quad-based mesh using the surface data of the current mesh",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        props: &["use_mesh_symmetry", "use_preserve_sharp", "use_preserve_boundary",
                  "use_mesh_curvature", "preserve_attributes", "smooth_normals", "mode",
                  "target_ratio", "target_edge_length", "target_faces", "mesh_area", "seed"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> Mesh {
        // One quad: 4 verts, 4 edges, corners in order.
        Mesh { positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
               edges: vec![[0,1],[1,2],[2,3],[3,0]],
               corner_verts: vec![0,1,2,3], corner_edges: vec![0,1,2,3],
               faces_num: 1, area: 1.0, ..Default::default() }
    }
    #[test]
    fn poll_messages() {
        let mut ob = Object::new("Cube");
        assert!(object_remesh_poll(Some(&ob)).is_ok());
        ob.mode = ObjectMode::Edit;
        assert_eq!(object_remesh_poll(Some(&ob)), Err("The remesher cannot run from edit mode"));
        ob.mode = ObjectMode::Sculpt; ob.dyntopo_active = true;
        assert!(object_remesh_poll(Some(&ob)).unwrap_err().contains("dyntopo"));
        ob.dyntopo_active = false; ob.uses_multires = true;
        assert!(object_remesh_poll(Some(&ob)).unwrap_err().contains("Multires"));
    }
    #[test]
    fn voxel_plan_flags() {
        let mut r = Reports::default();
        let mut mesh = quad_mesh();
        mesh.flag = ME_REMESH_REPROJECT_VOLUME | ME_REMESH_FIX_POLES;
        let plan = voxel_remesh_plan(&mut r, &mesh).unwrap();
        assert!((plan.isovalue - 0.03).abs() < 1e-6);
        assert!(plan.fix_poles);
        mesh.remesh_voxel_adaptivity = 0.5;
        assert!(!voxel_remesh_plan(&mut r, &mesh).unwrap().fix_poles);
        mesh.remesh_voxel_size = 0.0;
        assert!(voxel_remesh_plan(&mut r, &mesh).is_none());
    }
    #[test]
    fn voxel_size_modal() {
        let mut mesh = quad_mesh();
        let mut cd = VoxelSizeEdit::invoke(0.1, 2.0, 100);
        assert!((cd.voxel_size_min - 0.004).abs() < 1e-6);
        assert_eq!(voxel_size_edit_modal(&mut cd, &mut mesh, ModalEvent::MouseMove(200)),
                   OperatorStatus::RunningModal);
        assert!(cd.voxel_size > 0.1);
        assert_eq!(voxel_size_edit_modal(&mut cd, &mut mesh, ModalEvent::Cancel),
                   OperatorStatus::Cancelled);
        assert_eq!(mesh.remesh_voxel_size, 0.1); // untouched on cancel
        voxel_size_edit_modal(&mut cd, &mut mesh, ModalEvent::Confirm);
        assert!(mesh.remesh_voxel_size > 0.1);
        assert!(cd.grid_lines() <= 500);
    }
    #[test]
    fn manifold_and_targets() {
        let mesh = quad_mesh();
        assert!(mesh_is_manifold_consistent(&mesh));
        let mut flipped = quad_mesh();
        flipped.corner_verts = vec![0, 0, 2, 3];
        assert!(!mesh_is_manifold_consistent(&flipped));
        let mut props = QuadriFlowProps { mode: QuadriFlowMode::EdgeLength,
            target_edge_length: 0.1, ..Default::default() };
        assert_eq!(quadriflow_target_faces(&mut props, &mesh), 100);
        let mut sym = quad_mesh();
        sym.symmetry = SYMMETRY_AXES_X | SYMMETRY_AXES_Y;
        let mut props = QuadriFlowProps { target_faces: 4000, ..Default::default() };
        assert_eq!(quadriflow_target_faces(&mut props, &sym), 1000);
        assert!(quadriflow_prop_visible(&props, "target_faces"));
        assert!(!quadriflow_prop_visible(&props, "target_ratio"));
    }
}
