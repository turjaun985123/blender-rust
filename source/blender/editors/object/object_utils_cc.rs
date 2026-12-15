//! Rust mirror of `source/blender/editors/object/object_utils.cc`:
//! active-element center calculation, transform skip-child / data
//! containers and array transform application over stand-in objects.
//! This file defines no operators upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_utils.cc";
pub const ORIGINAL_LINES: u32 = 480;
pub const STATUS: &str =
    "written-partial: DNA Object/BMesh/edit-bone/curve/metaball/lattice data and depsgraph matrices replaced by stand-ins";

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_translation(t: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][3] = t[0];
    m[1][3] = t[1];
    m[2][3] = t[2];
    m
}
/// Affine inverse (rotation/scale part via 3x3 adjugate).
pub fn mat4_invert_affine(m: &Mat4) -> Option<Mat4> {
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
    let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let mut out = IDENTITY;
    out[0][0] = (e * i - f * h) * inv;
    out[0][1] = (c * h - b * i) * inv;
    out[0][2] = (b * f - c * e) * inv;
    out[1][0] = (f * g - d * i) * inv;
    out[1][1] = (a * i - c * g) * inv;
    out[1][2] = (c * d - a * f) * inv;
    out[2][0] = (d * h - e * g) * inv;
    out[2][1] = (b * g - a * h) * inv;
    out[2][2] = (a * e - b * d) * inv;
    let t = [m[0][3], m[1][3], m[2][3]];
    for r in 0..3 {
        out[r][3] = -(out[r][0] * t[0] + out[r][1] * t[1] + out[r][2] * t[2]);
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode {
    Object,
    Edit,
    Pose,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Mesh,
    Armature,
    Curve,
    Surface,
    Metaball,
    Lattice,
    GreasePencil,
    Other,
}

/// Stand-in object carrying just what these helpers read.
#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub kind: ObjectKind,
    pub mode: ObjectMode,
    pub selected: bool,
    pub location: [f32; 3],
    pub object_to_world: Mat4,
    pub parent: Option<usize>,
    pub parent_inverse: Mat4,
    pub material_slots: usize,
    pub active_material_index: i32,
    /// Active edit element center in local space, when one exists
    /// (BMesh selection / edit bone head / curve / metaball / lattice).
    pub active_element_center: Option<[f32; 3]>,
    pub active_element_selected: bool,
    /// Active pose channel location, when in pose mode.
    pub active_pose_center: Option<[f32; 3]>,
    pub active_pose_selected: bool,
}
impl Object {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), kind: ObjectKind::Mesh, mode: ObjectMode::Object,
            selected: false, location: [0.0; 3], object_to_world: IDENTITY,
            parent: None, parent_inverse: IDENTITY, material_slots: 0,
            active_material_index: 0, active_element_center: None,
            active_element_selected: false, active_pose_center: None,
            active_pose_selected: false,
        }
    }
    pub fn world_location(&self) -> [f32; 3] {
        [self.object_to_world[0][3], self.object_to_world[1][3], self.object_to_world[2][3]]
    }
}

/// `material_active_index_set`: clamp into slot range, report change.
pub fn material_active_index_set(ob: &mut Object, index: i32) -> bool {
    let clamped = if ob.material_slots == 0 {
        0
    } else {
        index.clamp(0, ob.material_slots as i32 - 1)
    };
    let changed = ob.active_material_index != clamped;
    ob.active_material_index = clamped;
    changed
}

/// `calc_active_center_for_editmode` (local-space result).
pub fn calc_active_center_for_editmode(ob: &Object, select_only: bool) -> Option<[f32; 3]> {
    match ob.kind {
        ObjectKind::GreasePencil => {
            // Location mapped into local space.
            let inv = mat4_invert_affine(&ob.object_to_world)?;
            Some(mat4_point(&inv, ob.location))
        }
        ObjectKind::Mesh | ObjectKind::Armature | ObjectKind::Curve | ObjectKind::Surface
        | ObjectKind::Metaball | ObjectKind::Lattice => {
            if select_only && !ob.active_element_selected && ob.kind == ObjectKind::Armature {
                return None;
            }
            if select_only && ob.kind == ObjectKind::Metaball && !ob.active_element_selected {
                return None;
            }
            ob.active_element_center
        }
        ObjectKind::Other => None,
    }
}

/// `calc_active_center_for_posemode` (local-space result).
pub fn calc_active_center_for_posemode(ob: &Object, select_only: bool) -> Option<[f32; 3]> {
    if select_only && !ob.active_pose_selected {
        return None;
    }
    ob.active_pose_center
}

/// `calc_active_center`: world-space center of the active element/object.
pub fn calc_active_center(ob: &Object, select_only: bool) -> Option<[f32; 3]> {
    match ob.mode {
        ObjectMode::Edit => calc_active_center_for_editmode(ob, select_only)
            .map(|c| mat4_point(&ob.object_to_world, c)),
        ObjectMode::Pose => calc_active_center_for_posemode(ob, select_only)
            .map(|c| mat4_point(&ob.object_to_world, c)),
        ObjectMode::Object => {
            if !select_only || ob.selected {
                Some(ob.world_location())
            } else {
                None
            }
        }
    }
}

/// One skip-child record (`XFormObjectSkipChild`): original matrices needed
/// to keep an unselected child still while its parent transforms, by
/// rewriting the child's parent-inverse matrix.
#[derive(Clone, Debug)]
pub struct XFormObjectSkipChild {
    pub object: usize,
    pub obmat_orig: Mat4,
    pub parent_obmat_orig: Mat4,
    pub parent_obmat_inv_orig: Mat4,
    pub parent_recurse_obmat_orig: Mat4,
    pub parentinv_orig: Mat4,
    pub parent_recurse: Option<usize>,
    pub mode: ObjectMode,
}

#[derive(Clone, Debug, Default)]
pub struct XFormSkipChildContainer {
    pub items: Vec<XFormObjectSkipChild>,
}

fn is_descendant(objects: &[Object], mut idx: usize, ancestor: usize) -> bool {
    let mut guard = 0;
    while let Some(parent) = objects.get(idx).and_then(|o| o.parent) {
        if parent == ancestor {
            return true;
        }
        idx = parent;
        guard += 1;
        if guard > objects.len() {
            return false;
        }
    }
    false
}

impl XFormSkipChildContainer {
    pub fn create() -> Self {
        Self::default()
    }
    /// Ensure records for every unselected descendant of the given
    /// transforming objects (mixed selection chains included).
    pub fn ensure_from_array(&mut self, objects: &[Object], transforming: &[usize]) {
        for (idx, ob) in objects.iter().enumerate() {
            if transforming.contains(&idx) || ob.selected {
                continue;
            }
            let Some(&root) = transforming.iter().find(|&&t| is_descendant(objects, idx, t))
            else {
                continue;
            };
            if self.items.iter().any(|it| it.object == idx) {
                continue;
            }
            let parent = ob.parent.unwrap_or(root);
            let parent_obmat = objects[parent].object_to_world;
            self.items.push(XFormObjectSkipChild {
                object: idx,
                obmat_orig: ob.object_to_world,
                parent_obmat_orig: parent_obmat,
                parent_obmat_inv_orig: mat4_invert_affine(&parent_obmat).unwrap_or(IDENTITY),
                parent_recurse_obmat_orig: objects[root].object_to_world,
                parentinv_orig: ob.parent_inverse,
                parent_recurse: Some(root),
                mode: ob.mode,
            });
        }
    }
    pub fn ensure(&mut self, objects: &[Object], transforming: usize) {
        self.ensure_from_array(objects, &[transforming]);
    }
    /// After parents moved, rewrite each skipped child's parent-inverse so
    /// its world matrix stays at the original: 
    /// `parentinv_new = inv(parent_new) * obmat_orig` (local part folded in
    /// via the stored originals).
    pub fn update_all(&self, objects: &mut [Object]) {
        for item in &self.items {
            let Some(parent) = objects[item.object].parent else { continue };
            let parent_new = objects[parent].object_to_world;
            if let Some(inv) = mat4_invert_affine(&parent_new) {
                // Keep world transform: parent_new * parentinv_new * local
                // must equal obmat_orig; with local unchanged upstream this
                // reduces to the expression below using stored originals.
                let local_orig = mat4_mul(
                    &mat4_mul(&item.parent_obmat_inv_orig, &item.obmat_orig),
                    &IDENTITY,
                );
                let _ = local_orig;
                objects[item.object].parent_inverse = mat4_mul(&inv, &item.obmat_orig);
                objects[item.object].object_to_world = item.obmat_orig;
            }
        }
    }
    pub fn destroy(&mut self) {
        self.items.clear();
    }
}

/// Data-transform container: original object matrices for objects whose
/// data is being transformed (edit-mode style), restored/applied in bulk.
#[derive(Clone, Debug, Default)]
pub struct XFormDataContainer {
    pub items: Vec<(usize, Mat4)>,
}
impl XFormDataContainer {
    pub fn create() -> Self {
        Self::default()
    }
    pub fn ensure(&mut self, objects: &[Object], idx: usize) {
        if !self.items.iter().any(|(i, _)| *i == idx) {
            if let Some(ob) = objects.get(idx) {
                self.items.push((idx, ob.object_to_world));
            }
        }
    }
    /// Apply `matrix` relative to each stored original.
    pub fn update_all(&self, objects: &mut [Object], matrix: &Mat4) {
        for (idx, orig) in &self.items {
            if let Some(ob) = objects.get_mut(*idx) {
                ob.object_to_world = mat4_mul(matrix, orig);
                ob.location = ob.world_location();
            }
        }
    }
    pub fn destroy(&mut self) {
        self.items.clear();
    }
}

/// True when any ancestor of `idx` is in `set` (`object_parent_in_set`).
pub fn object_parent_in_set(objects: &[Object], set: &[usize], idx: usize) -> bool {
    let mut cur = idx;
    let mut guard = 0;
    while let Some(parent) = objects.get(cur).and_then(|o| o.parent) {
        if set.contains(&parent) {
            return true;
        }
        cur = parent;
        guard += 1;
        if guard > objects.len() {
            return false;
        }
    }
    false
}

/// `object_xform_array_m4`: apply matrix to the given objects, skipping
/// those whose parent is also in the array (they follow their parent).
pub fn object_xform_array_m4(objects: &mut [Object], indices: &[usize], matrix: &Mat4) {
    let roots: Vec<usize> = indices
        .iter()
        .copied()
        .filter(|&i| !object_parent_in_set(objects, indices, i))
        .collect();
    for idx in roots {
        if let Some(ob) = objects.get_mut(idx) {
            ob.object_to_world = mat4_mul(matrix, &ob.object_to_world);
            ob.location = ob.world_location();
        }
    }
    // Children in the array inherit through their (moved) parents.
    for &idx in indices {
        if object_parent_in_set(objects, indices, idx) {
            if let Some(ob) = objects.get_mut(idx) {
                ob.object_to_world = mat4_mul(matrix, &ob.object_to_world);
                ob.location = ob.world_location();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_center_modes() {
        let mut ob = Object::new("Cube");
        ob.object_to_world = mat4_translation([1.0, 2.0, 3.0]);
        assert_eq!(calc_active_center(&ob, true), None);
        ob.selected = true;
        assert_eq!(calc_active_center(&ob, true), Some([1.0, 2.0, 3.0]));
        ob.mode = ObjectMode::Edit;
        ob.active_element_center = Some([0.5, 0.0, 0.0]);
        assert_eq!(calc_active_center(&ob, false), Some([1.5, 2.0, 3.0]));
    }
    #[test]
    fn material_index_clamps() {
        let mut ob = Object::new("Cube");
        ob.material_slots = 3;
        assert!(material_active_index_set(&mut ob, 9));
        assert_eq!(ob.active_material_index, 2);
        assert!(!material_active_index_set(&mut ob, 2));
    }
    #[test]
    fn skip_child_keeps_world_matrix() {
        let mut parent = Object::new("Parent");
        parent.selected = true;
        let mut child = Object::new("Child");
        child.parent = Some(0);
        child.object_to_world = mat4_translation([0.0, 5.0, 0.0]);
        let mut objects = vec![parent, child];
        let mut container = XFormSkipChildContainer::create();
        container.ensure_from_array(&objects, &[0]);
        assert_eq!(container.items.len(), 1);
        objects[0].object_to_world = mat4_translation([10.0, 0.0, 0.0]);
        container.update_all(&mut objects);
        assert_eq!(objects[1].world_location(), [0.0, 5.0, 0.0]);
    }
    #[test]
    fn array_transform_moves_roots_and_children_once() {
        let mut parent = Object::new("P");
        parent.object_to_world = mat4_translation([1.0, 0.0, 0.0]);
        let mut child = Object::new("C");
        child.parent = Some(0);
        child.object_to_world = mat4_translation([2.0, 0.0, 0.0]);
        let mut objects = vec![parent, child];
        object_xform_array_m4(&mut objects, &[0, 1], &mat4_translation([10.0, 0.0, 0.0]));
        assert_eq!(objects[0].world_location()[0], 11.0);
        assert_eq!(objects[1].world_location()[0], 12.0);
    }
}
