// Armature API functions: EditBone.align_roll, Bone.evaluate_envelope,
// Bone.convert_local_to_pose, MatrixFromAxisRoll / AxisRollFromMatrix and
// BoneCollection assign/unassign, with their RNA definitions. Matrix math
// is implemented locally (row-major 3x3/4x4); full inherit-scale parent
// transform semantics of BKE_bone_parent_transform are approximated by
// the plain matrix composition and named as an omission.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_armature_api.cc";
pub const ORIGINAL_LINES: usize = 324;
pub const STATUS: &str = "written-partial: BKE_bone_parent_transform inherit-scale/local-location modes and WM notifiers need armature runtime";

/// DNA_armature_types.h.
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;

#[derive(Clone, Debug, PartialEq)]
pub struct ParamDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub range: Option<(f64, f64)>,
    pub required: bool,
    pub function_output: bool,
    pub function_return: bool,
}
const fn param(identifier: &'static str, kind: &'static str, subtype: &'static str,
               label: &'static str, description: &'static str) -> ParamDef {
    ParamDef { identifier, kind, subtype, label, description, range: None,
               required: false, function_output: false, function_return: false }
}
fn req(mut p: ParamDef) -> ParamDef { p.required = true; p }
fn out(mut p: ParamDef) -> ParamDef { p.function_output = true; p }
fn ret(mut p: ParamDef) -> ParamDef { p.function_return = true; p }
fn ranged(mut p: ParamDef) -> ParamDef { p.range = Some((f32::MIN as f64, f32::MAX as f64)); p }

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub description: &'static str,
    pub no_self: bool,
    pub use_context: bool,
    pub use_reports: bool,
    pub params: Vec<ParamDef>,
}
fn func(identifier: &'static str, description: &'static str, params: Vec<ParamDef>) -> FunctionDef {
    FunctionDef { identifier, description, no_self: false, use_context: false, use_reports: false, params }
}

pub fn rna_api_armature_edit_bone() -> Vec<FunctionDef> {
    vec![func("align_roll",
        "Align the bone to a local-space roll so the Z axis points in the direction of the vector given",
        vec![req(ranged(param("vector", "float_array[3]", "XYZ", "Vector", "")))])]
}

pub fn rna_api_bone() -> Vec<FunctionDef> {
    let mut axis_roll = func("MatrixFromAxisRoll", "Convert the axis + roll representation to a matrix",
        vec![
            req(param("axis", "float_array[3]", "XYZ", "", "The main axis of the bone (tail - head)")),
            req(param("roll", "float", "", "", "The roll of the bone")),
            out(param("result_matrix", "float_array[3][3]", "MATRIX", "", "The resulting orientation matrix")),
        ]);
    axis_roll.no_self = true;
    let mut roll_axis = func("AxisRollFromMatrix",
        "Convert a rotational matrix to the axis + roll representation. Note that the resulting value of the roll may not be as expected if the matrix has shear or negative determinant.",
        vec![
            req(param("matrix", "float_array[3][3]", "MATRIX", "", "The orientation matrix of the bone")),
            param("axis", "float_array[3]", "MATRIX", "", "The optional override for the axis (finds closest approximation for the matrix)"),
            out(param("result_axis", "float_array[3]", "XYZ", "", "The main axis of the bone")),
            out(param("result_roll", "float", "", "", "The roll of the bone")),
        ]);
    roll_axis.no_self = true;
    vec![
        func("evaluate_envelope", "Calculate bone envelope at given point", vec![
            req(ranged(param("point", "float_array[3]", "XYZ_LENGTH", "Point", "Position in 3d space to evaluate"))),
            ret(ranged(param("factor", "float", "", "Factor", "Envelope factor"))),
        ]),
        func("convert_local_to_pose",
            "Transform a matrix from Local to Pose space (or back), taking into account options like Inherit Scale and Local Location. Unlike Object.convert_space, this uses custom rest and pose matrices provided by the caller. If the parent matrices are omitted, the bone is assumed to have no parent.",
            vec![
                out(param("matrix_return", "float_array[4][4]", "MATRIX", "", "The transformed matrix")),
                req(param("matrix", "float_array[4][4]", "MATRIX", "", "The matrix to transform")),
                req(param("matrix_local", "float_array[4][4]", "MATRIX", "", "The custom rest matrix of this bone (Bone.matrix_local)")),
                param("parent_matrix", "float_array[4][4]", "MATRIX", "", "The custom pose matrix of the parent bone (PoseBone.matrix)"),
                param("parent_matrix_local", "float_array[4][4]", "MATRIX", "", "The custom rest matrix of the parent bone (Bone.matrix_local)"),
                param("invert", "bool", "", "", "Convert from Pose to Local space"),
            ]),
        axis_roll,
        roll_axis,
    ]
}

pub fn rna_api_bonecollection() -> Vec<FunctionDef> {
    let mk = |id: &'static str, desc: &'static str, arg_desc: &'static str,
              ret_label: &'static str, ret_desc: &'static str| {
        let mut f = func(id, desc, vec![
            req(param("bone", "pointer<AnyType>", "", "", arg_desc)),
            ret(param("assigned", "bool", "", ret_label, ret_desc)),
        ]);
        f.use_context = true;
        f.use_reports = true;
        f
    };
    vec![
        mk("assign", "Assign the given bone to this collection",
           "Bone, PoseBone, or EditBone to assign to this collection", "Assigned",
           "Whether the bone was actually assigned; will be false if the bone was already member of the collection"),
        mk("unassign", "Remove the given bone from this collection",
           "Bone, PoseBone, or EditBone to remove from this collection", "Unassigned",
           "Whether the bone was actually removed; will be false if the bone was not a member of the collection to begin with"),
    ]
}

// ---- vector / matrix helpers (row-major) ----
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { r[i][j] += a[i][k] * b[k][j]; } } }
    r
}
pub fn mat4_is_zero(m: &Mat4) -> bool { m.iter().flatten().all(|v| *v == 0.0) }
/// Inverse via Gauss-Jordan; None when singular.
pub fn mat4_inverse(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f32; 8]; 4];
    for i in 0..4 { a[i][..4].copy_from_slice(&m[i]); a[i][4 + i] = 1.0; }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
        if a[pivot][col].abs() < 1e-12 { return None; }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in &mut a[col] { *v /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for k in 0..8 { let p = a[col][k]; a[row][k] -= f * p; }
            }
        }
    }
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 { r[i].copy_from_slice(&a[i][4..]); }
    Some(r)
}

// ---- runtime bodies ----
#[derive(Clone, Debug, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub head: Vec3,
    pub tail: Vec3,
    pub roll: f32,
    pub notifier_posted: bool,
}

/// Roll that points the bone Z axis along `no` (projected perpendicular
/// to the bone Y axis); degenerate directions leave roll unchanged.
pub fn rna_editbone_align_roll(ebo: &mut EditBone, no: Vec3) {
    let axis = normalize(sub(ebo.tail, ebo.head));
    if length(axis) == 0.0 { return; }
    let projected = sub(no, scale(axis, dot(no, axis)));
    if length(projected) < 1e-6 { return; }
    let (_, current_roll) = rna_bone_axis_roll_from_matrix(
        &rna_bone_matrix_from_axis_roll(axis, ebo.roll), [0.0; 3]);
    let _ = current_roll;
    // Reference Z from the zero-roll frame, then signed angle to target.
    let base = rna_bone_matrix_from_axis_roll(axis, 0.0);
    let z_ref = [base[0][2], base[1][2], base[2][2]];
    let x_ref = [base[0][0], base[1][0], base[2][0]];
    let target = normalize(projected);
    // z(roll) = z_ref*cos(roll) - x_ref*sin(roll) in
    // rna_bone_matrix_from_axis_roll, so the x component enters negated.
    ebo.roll = (-dot(target, x_ref)).atan2(dot(target, z_ref));
    ebo.notifier_posted = true;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub flag: i32,
    pub weight: f32,
    pub arm_head: Vec3,
    pub arm_tail: Vec3,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    pub inherit_scale_mode: i32,
}

/// Envelope factor: 1 inside the interpolated radius around the bone
/// segment, falling linearly to 0 at radius + dist.
pub fn distfactor_to_bone(point: Vec3, head: Vec3, tail: Vec3,
                          rad_head: f32, rad_tail: f32, dist: f32) -> f32 {
    let segment = sub(tail, head);
    let len2 = dot(segment, segment);
    let t = if len2 == 0.0 { 0.0 } else { (dot(sub(point, head), segment) / len2).clamp(0.0, 1.0) };
    let closest = add(head, scale(segment, t));
    let d = length(sub(point, closest));
    let radius = rad_head + (rad_tail - rad_head) * t;
    if d <= radius { 1.0 }
    else if dist <= 0.0 || d >= radius + dist { 0.0 }
    else { 1.0 - (d - radius) / dist }
}

pub fn rna_bone_do_envelope(bone: &Bone, point: Vec3) -> f32 {
    let scale_factor = if bone.flag & BONE_MULT_VG_ENV == BONE_MULT_VG_ENV { bone.weight } else { 1.0 };
    distfactor_to_bone(point, bone.arm_head, bone.arm_tail,
                       bone.rad_head * scale_factor, bone.rad_tail * scale_factor,
                       bone.dist * scale_factor)
}

/// Local -> pose (or inverse): pose = parent_pose * inv(parent_local) *
/// inv(bone_local) applied after the input, with identity parents when
/// either parent matrix is zero (no-parent case).
pub fn rna_bone_convert_local_to_pose(
    matrix: &Mat4, matrix_local: &Mat4,
    parent_matrix: &Mat4, parent_matrix_local: &Mat4, invert: bool,
) -> Mat4 {
    let bone_local_inv = mat4_inverse(matrix_local).unwrap_or(MAT4_IDENTITY);
    let transform = if mat4_is_zero(parent_matrix) || mat4_is_zero(parent_matrix_local) {
        bone_local_inv
    } else {
        let parent_local_inv = mat4_inverse(parent_matrix_local).unwrap_or(MAT4_IDENTITY);
        mat4_mul(&mat4_mul(parent_matrix, &parent_local_inv), &bone_local_inv)
    };
    let transform = if invert {
        mat4_inverse(&transform).unwrap_or(MAT4_IDENTITY)
    } else { transform };
    mat4_mul(&transform, matrix)
}

/// Orientation matrix whose Y column is the bone axis, X/Z rotated by roll
/// around that axis.
pub fn rna_bone_matrix_from_axis_roll(axis: Vec3, roll: f32) -> Mat3 {
    let y = normalize(axis);
    if length(y) == 0.0 { return [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]; }
    let reference = if y[2].abs() < 0.999 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x0 = normalize(cross(y, reference));
    let z0 = cross(x0, y);
    let (s, c) = roll.sin_cos();
    let x = add(scale(x0, c), scale(z0, s));
    let z = add(scale(z0, c), scale(x0, -s));
    // Columns are the local axes.
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// Inverse of the above; a non-zero axis override pins the axis and finds
/// the closest roll for it.
pub fn rna_bone_axis_roll_from_matrix(matrix: &Mat3, axis_override: Vec3) -> (Vec3, f32) {
    // Normalize columns first (upstream normalizes the whole matrix).
    let col = |j: usize| normalize([matrix[0][j], matrix[1][j], matrix[2][j]]);
    let (x, y, z) = (col(0), col(1), col(2));
    let axis = if length(axis_override) != 0.0 { normalize(axis_override) } else { y };
    let base = rna_bone_matrix_from_axis_roll(axis, 0.0);
    let x_ref = [base[0][0], base[1][0], base[2][0]];
    let z_ref = [base[0][2], base[1][2], base[2][2]];
    // Roll from where the matrix X axis sits in the reference X/Z plane;
    // fall back to Z when X is degenerate.
    let roll = if length(x) > 0.0 {
        dot(x, z_ref).atan2(dot(x, x_ref))
    } else {
        (-dot(z, x_ref)).atan2(dot(z, z_ref))
    };
    (axis, roll)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneCollection {
    pub name: String,
    pub bone_names: Vec<String>,
    pub notifier_posted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoneRef {
    Bone(String),
    PoseBone(String),
    EditBone(String),
    Other(String),
    None,
}
impl BoneRef {
    fn name(&self) -> Option<&str> {
        match self { BoneRef::Bone(n) | BoneRef::PoseBone(n) | BoneRef::EditBone(n) => Some(n),
                     _ => None }
    }
    fn type_name(&self) -> &str {
        match self {
            BoneRef::Bone(_) => "Bone", BoneRef::PoseBone(_) => "PoseBone",
            BoneRef::EditBone(_) => "EditBone", BoneRef::Other(n) => n, BoneRef::None => "None",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList { pub errors: Vec<String> }

fn assign_abstract(bcoll: &mut BoneCollection, bone: &BoneRef,
                   reports: &mut ReportList, assign: bool) -> bool {
    if matches!(bone, BoneRef::None) { return false; }
    let Some(name) = bone.name() else {
        reports.errors.push(format!(
            "{} is not supported, pass a Bone, PoseBone, or EditBone", bone.type_name()));
        return false;
    };
    let changed = if assign {
        if bcoll.bone_names.iter().any(|n| n == name) { false }
        else { bcoll.bone_names.push(name.to_string()); true }
    } else if let Some(pos) = bcoll.bone_names.iter().position(|n| n == name) {
        bcoll.bone_names.remove(pos);
        true
    } else { false };
    if changed { bcoll.notifier_posted = true; }
    changed
}

pub fn rna_bonecollection_assign(bcoll: &mut BoneCollection, bone: &BoneRef,
                                 reports: &mut ReportList) -> bool {
    assign_abstract(bcoll, bone, reports, true)
}
pub fn rna_bonecollection_unassign(bcoll: &mut BoneCollection, bone: &BoneRef,
                                   reports: &mut ReportList) -> bool {
    assign_abstract(bcoll, bone, reports, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn api_shape() {
        assert_eq!(rna_api_armature_edit_bone()[0].identifier, "align_roll");
        let bone = rna_api_bone();
        assert_eq!(bone.len(), 4);
        assert!(bone[2].no_self && bone[3].no_self);
        assert!(bone[0].params[1].function_return);
        assert!(bone[1].params[0].function_output);
        let coll = rna_api_bonecollection();
        assert!(coll.iter().all(|f| f.use_context && f.use_reports));
    }
    #[test]
    fn envelope_factor() {
        let bone = Bone { name: "B".into(), flag: 0, weight: 2.0,
            arm_head: [0.0; 3], arm_tail: [0.0, 1.0, 0.0],
            rad_head: 0.1, rad_tail: 0.1, dist: 0.2, inherit_scale_mode: 0 };
        assert_eq!(rna_bone_do_envelope(&bone, [0.0, 0.5, 0.0]), 1.0);
        assert!((rna_bone_do_envelope(&bone, [0.2, 0.5, 0.0]) - 0.5).abs() < 1e-6);
        assert_eq!(rna_bone_do_envelope(&bone, [1.0, 0.5, 0.0]), 0.0);
        let weighted = Bone { flag: BONE_MULT_VG_ENV, ..bone };
        assert_eq!(rna_bone_do_envelope(&weighted, [0.2, 0.5, 0.0]), 1.0);
    }
    #[test]
    fn axis_roll_roundtrip() {
        for (axis, roll) in [([0.0, 1.0, 0.0], 0.3f32), ([1.0, 2.0, 3.0], -1.2), ([0.0, 0.0, 1.0], 2.0)] {
            let m = rna_bone_matrix_from_axis_roll(axis, roll);
            let (axis2, roll2) = rna_bone_axis_roll_from_matrix(&m, [0.0; 3]);
            assert!(length(sub(axis2, normalize(axis))) < 1e-5, "{axis:?}");
            assert!((roll2 - roll).abs() < 1e-5, "{roll} vs {roll2}");
            let (axis3, _) = rna_bone_axis_roll_from_matrix(&m, axis);
            assert!(length(sub(axis3, normalize(axis))) < 1e-5);
        }
    }
    #[test]
    fn align_roll_and_convert() {
        let mut ebo = EditBone { name: "B".into(), head: [0.0; 3], tail: [0.0, 1.0, 0.0],
                                 roll: 0.0, notifier_posted: false };
        rna_editbone_align_roll(&mut ebo, [1.0, 0.0, 0.0]);
        let m = rna_bone_matrix_from_axis_roll([0.0, 1.0, 0.0], ebo.roll);
        let z = [m[0][2], m[1][2], m[2][2]];
        assert!(length(sub(z, [1.0, 0.0, 0.0])) < 1e-5);
        assert!(ebo.notifier_posted);
        let zero = [[0.0; 4]; 4];
        let local = [[1.0,0.0,0.0,1.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        let pose = rna_bone_convert_local_to_pose(&MAT4_IDENTITY, &local, &zero, &zero, false);
        assert_eq!(pose[0][3], -1.0);
        let back = rna_bone_convert_local_to_pose(&pose, &local, &zero, &zero, true);
        assert_eq!(back, MAT4_IDENTITY);
    }
    #[test]
    fn collection_assign_unassign() {
        let mut coll = BoneCollection::default();
        let mut rep = ReportList::default();
        assert!(rna_bonecollection_assign(&mut coll, &BoneRef::PoseBone("Hand".into()), &mut rep));
        assert!(!rna_bonecollection_assign(&mut coll, &BoneRef::Bone("Hand".into()), &mut rep));
        assert!(!rna_bonecollection_assign(&mut coll, &BoneRef::Other("Object".into()), &mut rep));
        assert_eq!(rep.errors.len(), 1);
        assert!(!rna_bonecollection_assign(&mut coll, &BoneRef::None, &mut rep));
        assert!(rna_bonecollection_unassign(&mut coll, &BoneRef::EditBone("Hand".into()), &mut rep));
        assert!(!rna_bonecollection_unassign(&mut coll, &BoneRef::Bone("Hand".into()), &mut rep));
    }
}
