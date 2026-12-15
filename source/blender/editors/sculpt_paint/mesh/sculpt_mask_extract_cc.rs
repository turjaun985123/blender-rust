//! Mask / face-set extraction and mask slice operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_mask_extract.cc";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: BMesh conversion, object duplication, modifier stack (shrinkwrap/solidify/smooth) and notifiers replaced by extracted-face plans";
#[derive(Clone, Copy, Debug)]
pub struct GeometryExtractParams {
    pub active_face_set: i32,
    pub mask_threshold: f32,
    pub add_boundary_loop: bool,
    pub num_smooth_iterations: i32,
    pub apply_shrinkwrap: bool,
    pub add_solidify: bool,
}
impl Default for GeometryExtractParams {
    fn default() -> Self {
        Self { active_face_set: 0, mask_threshold: 0.5, add_boundary_loop: true,
            num_smooth_iterations: 4, apply_shrinkwrap: true, add_solidify: true }
    }
}
/// Stand-in mesh: faces as vert-index lists, per-vert mask, per-face set.
#[derive(Clone, Debug, Default)]
pub struct MeshStandIn {
    pub faces: Vec<Vec<i32>>,
    pub vert_mask: Vec<f32>,
    pub face_sets: Vec<i32>,
    pub sculpt_mode: bool,
    pub editable: bool,
}
pub fn geometry_extract_poll(mesh: &MeshStandIn) -> bool {
    mesh.sculpt_mode && mesh.editable
}
/// Tag faces to delete in the extracted copy (true = delete).
pub fn geometry_extract_tag_masked_faces(mesh: &MeshStandIn,
    params: &GeometryExtractParams) -> Vec<bool> {
    mesh.faces.iter().map(|face| {
        // Keep faces whose verts all meet the mask threshold.
        !face.iter().all(|&v| {
            mesh.vert_mask.get(v as usize).copied().unwrap_or(0.0) >= params.mask_threshold
        })
    }).collect()
}
pub fn geometry_extract_tag_face_set(mesh: &MeshStandIn,
    params: &GeometryExtractParams) -> Vec<bool> {
    mesh.faces.iter().enumerate().map(|(i, _)| {
        mesh.face_sets.get(i).copied().unwrap_or(0) != params.active_face_set
    }).collect()
}
/// Result plan of an extraction: kept faces plus modifier steps to apply.
#[derive(Clone, Debug, Default)]
pub struct ExtractPlan {
    pub kept_faces: Vec<usize>,
    pub boundary_loop: bool,
    pub smooth_iterations: i32,
    pub shrinkwrap: bool,
    pub solidify: bool,
    pub notifiers: Vec<&'static str>,
}
pub fn geometry_extract_apply(mesh: &MeshStandIn, delete_tags: &[bool],
    params: &GeometryExtractParams) -> ExtractPlan {
    ExtractPlan {
        kept_faces: delete_tags.iter().enumerate()
            .filter(|(_, d)| !**d).map(|(i, _)| i).collect(),
        boundary_loop: params.add_boundary_loop,
        smooth_iterations: params.num_smooth_iterations,
        shrinkwrap: params.apply_shrinkwrap,
        solidify: params.add_solidify,
        notifiers: vec!["NC_OBJECT|ND_MODIFIER", "NC_GEOM|ND_DATA"],
    }
    .with_mesh(mesh)
}
impl ExtractPlan {
    fn with_mesh(self, _mesh: &MeshStandIn) -> Self { self }
}
pub fn paint_mask_extract_exec(mesh: &MeshStandIn,
    params: &GeometryExtractParams) -> Option<ExtractPlan> {
    if !geometry_extract_poll(mesh) { return None; }
    let tags = geometry_extract_tag_masked_faces(mesh, params);
    Some(geometry_extract_apply(mesh, &tags, params))
}
pub fn face_set_extract_exec(mesh: &MeshStandIn,
    params: &GeometryExtractParams) -> Option<ExtractPlan> {
    if !geometry_extract_poll(mesh) { return None; }
    // Face-set extract forces boundary loop off, solidify on upstream.
    let mut params = *params;
    params.add_boundary_loop = false;
    params.add_solidify = true;
    params.num_smooth_iterations = 0;
    let tags = geometry_extract_tag_face_set(mesh, &params);
    Some(geometry_extract_apply(mesh, &tags, &params))
}
/// Slice: split faces into kept-on-original vs sliced-off by mask threshold.
#[derive(Clone, Debug, Default)]
pub struct SlicePlan {
    pub remaining_faces: Vec<usize>,
    pub sliced_faces: Vec<usize>,
    pub fill_holes: bool,
    pub new_object: bool,
}
pub fn slice_paint_mask(mesh: &MeshStandIn, mask_threshold: f32,
    fill_holes: bool, new_object: bool) -> SlicePlan {
    let tags = geometry_extract_tag_masked_faces(mesh,
        &GeometryExtractParams { mask_threshold, ..Default::default() });
    let mut plan = SlicePlan { fill_holes, new_object, ..Default::default() };
    for (i, delete) in tags.iter().enumerate() {
        if *delete { plan.remaining_faces.push(i); } else { plan.sliced_faces.push(i); }
    }
    plan
}
pub fn paint_mask_slice_exec(mesh: &MeshStandIn, mask_threshold: f32,
    fill_holes: bool, new_object: bool) -> Option<SlicePlan> {
    if !geometry_extract_poll(mesh) { return None; }
    Some(slice_paint_mask(mesh, mask_threshold, fill_holes, new_object))
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [(&'static str, &'static str)],
}
pub fn geometry_extract_props() -> &'static [(&'static str, &'static str)] {
    &[("add_boundary_loop", "true"), ("smooth_iterations", "4"),
        ("apply_shrinkwrap", "true"), ("add_solidify", "true")]
}
pub fn sculpt_ot_paint_mask_extract() -> OperatorType {
    OperatorType { name: "Mask Extract", idname: "SCULPT_OT_paint_mask_extract",
        description: "Create a new mesh object from the current paint mask",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        props: &[("mask_threshold", "0.5")] }
}
pub fn sculpt_ot_face_set_extract() -> OperatorType {
    OperatorType { name: "Face Set Extract", idname: "SCULPT_OT_face_set_extract",
        description: "Create a new mesh object from the selected face set",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"],
        props: &[] }
}
pub fn sculpt_ot_paint_mask_slice() -> OperatorType {
    OperatorType { name: "Mask Slice", idname: "SCULPT_OT_paint_mask_slice",
        description: "Slices the paint mask from the mesh",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        props: &[("mask_threshold", "0.5"), ("fill_holes", "true"),
            ("new_object", "true")] }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> MeshStandIn {
        MeshStandIn { faces: vec![vec![0, 1, 2], vec![1, 3, 2]],
            vert_mask: vec![1.0, 1.0, 1.0, 0.0], face_sets: vec![7, 8],
            sculpt_mode: true, editable: true }
    }
    #[test]
    fn extract_and_slice() {
        let plan = paint_mask_extract_exec(&mesh(), &GeometryExtractParams::default()).unwrap();
        assert_eq!(plan.kept_faces, vec![0]);
        let fs = face_set_extract_exec(&mesh(),
            &GeometryExtractParams { active_face_set: 8, ..Default::default() }).unwrap();
        assert_eq!(fs.kept_faces, vec![1]);
        assert!(!fs.boundary_loop && fs.solidify);
        let slice = paint_mask_slice_exec(&mesh(), 0.5, true, true).unwrap();
        assert_eq!(slice.sliced_faces, vec![0]);
        assert_eq!(slice.remaining_faces, vec![1]);
    }
}
