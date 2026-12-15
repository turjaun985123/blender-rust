//! B-Bone segment deform matrix: blend adjacent segment deform matrices.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.PoseBone.bbone_segment_matrix.0.py";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: bpy pose-bone/mesh/empty data access (matrix blend logic written)";
pub type Vec3 = [f64; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f64) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_len(a: Vec3) -> f64 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l = v_len(a); if l == 0.0 { a } else { v_scale(a, 1.0/l) } }
/// Row-major 4x4 matrix, matching mathutils element access `mat[row][col]`.
pub type Mat4 = [[f64; 4]; 4];
pub fn mat_identity() -> Mat4 { let mut m = [[0.0;4];4]; for i in 0..4 { m[i][i]=1.0; } m }
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 { let mut o=[[0.0;4];4];
    for i in 0..4 { for j in 0..4 { o[i][j]=(0..4).map(|k| a[i][k]*b[k][j]).sum(); } } o }
pub fn mat_vec(m: &Mat4, v: Vec3) -> Vec3 { let mut o=[0.0;3];
    for i in 0..3 { o[i]=m[i][0]*v[0]+m[i][1]*v[1]+m[i][2]*v[2]+m[i][3]; } o }
pub fn mat_translation(t: Vec3) -> Mat4 { let mut m=mat_identity(); m[0][3]=t[0]; m[1][3]=t[1]; m[2][3]=t[2]; m }
pub fn mat_scale(s: f64, axis: Option<Vec3>) -> Mat4 { let mut m=mat_identity();
    match axis { None => { for i in 0..3 { m[i][i]=s; } }
        Some(ax) => { let a=v_norm(ax); for i in 0..3 { for j in 0..3 {
            m[i][j]=(if i==j {1.0} else {0.0})+(s-1.0)*a[i]*a[j]; } } } } m }
pub fn mat_rotation(angle: f64, axis: char) -> Mat4 { let (c,s)=(angle.cos(),angle.sin()); let mut m=mat_identity();
    match axis { 'X' => { m[1][1]=c; m[1][2]=-s; m[2][1]=s; m[2][2]=c; }
        'Y' => { m[0][0]=c; m[0][2]=s; m[2][0]=-s; m[2][2]=c; }
        _ => { m[0][0]=c; m[0][1]=-s; m[1][0]=s; m[1][1]=c; } } m }
pub fn mat_transpose(m: &Mat4) -> Mat4 { let mut o=[[0.0;4];4];
    for i in 0..4 { for j in 0..4 { o[i][j]=m[j][i]; } } o }
/// Gauss-Jordan inverse; `None` for a singular matrix (mathutils raises instead).
pub fn mat_inverted(m: &Mat4) -> Option<Mat4> { let mut a=*m; let mut inv=mat_identity();
    for col in 0..4 { let piv=(col..4).max_by(|&x,&y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
        if a[piv][col].abs() < 1e-12 { return None; }
        a.swap(col,piv); inv.swap(col,piv); let d=a[col][col];
        for j in 0..4 { a[col][j]/=d; inv[col][j]/=d; }
        for row in 0..4 { if row!=col { let f=a[row][col];
            for j in 0..4 { a[row][j]-=f*a[col][j]; inv[row][j]-=f*inv[col][j]; } } } }
    Some(inv) }
pub fn mat_to_3x3(m: &Mat4) -> [[f64;3];3] { let mut o=[[0.0;3];3];
    for i in 0..3 { for j in 0..3 { o[i][j]=m[i][j]; } } o }
/// Quaternion in mathutils order `(w, x, y, z)`.
pub type Quat = [f64; 4];
pub fn quat_normalize(q: Quat) -> Quat { let l=(q.iter().map(|x| x*x).sum::<f64>()).sqrt();
    if l==0.0 { [1.0,0.0,0.0,0.0] } else { [q[0]/l,q[1]/l,q[2]/l,q[3]/l] } }
pub fn quat_mul(a: Quat, b: Quat) -> Quat { [
    a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
    a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
    a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
    a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]] }
pub fn quat_conjugate(q: Quat) -> Quat { [q[0],-q[1],-q[2],-q[3]] }
pub fn quat_axis_angle(axis: Vec3, angle: f64) -> Quat { let a=v_norm(axis); let s=(angle/2.0).sin();
    [(angle/2.0).cos(), a[0]*s, a[1]*s, a[2]*s] }
pub fn quat_to_mat(q_in: Quat) -> Mat4 { let q=quat_normalize(q_in); let (w,x,y,z)=(q[0],q[1],q[2],q[3]);
    let mut m=mat_identity();
    m[0][0]=1.0-2.0*(y*y+z*z); m[0][1]=2.0*(x*y-z*w); m[0][2]=2.0*(x*z+y*w);
    m[1][0]=2.0*(x*y+z*w); m[1][1]=1.0-2.0*(x*x+z*z); m[1][2]=2.0*(y*z-x*w);
    m[2][0]=2.0*(x*z-y*w); m[2][1]=2.0*(y*z+x*w); m[2][2]=1.0-2.0*(x*x+y*y); m }
pub fn mat_to_quat(m: &Mat4) -> Quat { let tr=m[0][0]+m[1][1]+m[2][2];
    let q=if tr>0.0 { let s=(tr+1.0).sqrt()*2.0;
        [s/4.0,(m[2][1]-m[1][2])/s,(m[0][2]-m[2][0])/s,(m[1][0]-m[0][1])/s] }
    else if m[0][0]>m[1][1] && m[0][0]>m[2][2] { let s=(1.0+m[0][0]-m[1][1]-m[2][2]).sqrt()*2.0;
        [(m[2][1]-m[1][2])/s,s/4.0,(m[0][1]+m[1][0])/s,(m[0][2]+m[2][0])/s] }
    else if m[1][1]>m[2][2] { let s=(1.0+m[1][1]-m[0][0]-m[2][2]).sqrt()*2.0;
        [(m[0][2]-m[2][0])/s,(m[0][1]+m[1][0])/s,s/4.0,(m[1][2]+m[2][1])/s] }
    else { let s=(1.0+m[2][2]-m[0][0]-m[1][1]).sqrt()*2.0;
        [(m[1][0]-m[0][1])/s,(m[0][2]+m[2][0])/s,(m[1][2]+m[2][1])/s,s/4.0] };
    quat_normalize(q) }
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 { mat_vec(&quat_to_mat(q), v) }
pub fn quat_angle_axis(q_in: Quat) -> (f64, Vec3) { let q=quat_normalize(q_in);
    let angle=2.0*q[0].clamp(-1.0,1.0).acos(); let s=(1.0-q[0]*q[0]).max(0.0).sqrt();
    if s<1e-9 { (angle,[1.0,0.0,0.0]) } else { (angle,[q[1]/s,q[2]/s,q[3]/s]) } }
pub fn quat_exp_map(q: Quat) -> Vec3 { let (angle,axis)=quat_angle_axis(q); v_scale(axis,angle) }
pub fn quat_from_exp_map(e: Vec3) -> Quat { let a=v_len(e);
    if a<1e-12 { [1.0,0.0,0.0,0.0] } else { quat_axis_angle(e,a) } }
pub fn f32_bytes(values: &[f64]) -> Vec<u8> { values.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect() }

/// Stand-in for a pose bone: segment lookup plus rest/pose segment matrices.
#[derive(Clone, Debug)] pub struct PoseBone {
    pub matrix: Mat4, pub bone_matrix_local: Mat4,
    pub segments: Vec<(Mat4, Mat4)>, // (rest, pose) per segment index
    pub segment_index: usize, pub blend_next: f64 }
impl PoseBone {
    pub fn bbone_segment_index(&self, _point: Vec3) -> (usize, f64) { (self.segment_index, self.blend_next) }
    pub fn bbone_segment_matrix(&self, index: usize, rest: bool) -> Mat4 {
        let (r, p) = self.segments[index]; if rest { r } else { p } }
}
fn mat_lerp(a: &Mat4, b: &Mat4, t: f64) -> Mat4 { let mut o = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { o[i][j] = a[i][j] * (1.0 - t) + b[i][j] * t; } } o }
/// deform = blend(pose1 @ rest1^-1, pose2 @ rest2^-1); result wrapped by
/// pose_bone.matrix and the inverse bone-local matrix. `None` if a rest or
/// bone-local matrix is singular (the original would raise).
pub fn bbone_deform_matrix(pose_bone: &PoseBone, point: Vec3) -> Option<Mat4> {
    let (index, blend_next) = pose_bone.bbone_segment_index(point);
    let deform1 = mat_mul(&pose_bone.bbone_segment_matrix(index, false),
        &mat_inverted(&pose_bone.bbone_segment_matrix(index, true))?);
    let deform2 = mat_mul(&pose_bone.bbone_segment_matrix(index + 1, false),
        &mat_inverted(&pose_bone.bbone_segment_matrix(index + 1, true))?);
    let deform = mat_lerp(&deform1, &deform2, blend_next);
    Some(mat_mul(&mat_mul(&pose_bone.matrix, &deform),
        &mat_inverted(&pose_bone.bone_matrix_local)?)) }
/// Apply to every mesh vertex, as the example does in place.
pub fn deform_vertices(pose_bone: &PoseBone, vertices: &mut [Vec3]) -> bool {
    for v in vertices.iter_mut() { match bbone_deform_matrix(pose_bone, *v) {
        Some(m) => *v = mat_vec(&m, *v), None => return false } } true }
/// Apply to an empty's world matrix (translation picks the segment).
pub fn deform_empty_matrix(pose_bone: &PoseBone, matrix_world: &Mat4) -> Option<Mat4> {
    let translation = [matrix_world[0][3], matrix_world[1][3], matrix_world[2][3]];
    Some(mat_mul(&bbone_deform_matrix(pose_bone, translation)?, matrix_world)) }
pub const OBJECTS_USED: &[&str] = &["Mesh", "Armature", "Empty"]; pub const BONE_NAME: &str = "Bone";
#[cfg(test)] mod tests { use super::*;
    #[test] fn identity_segments() { let bone = PoseBone { matrix: mat_identity(),
            bone_matrix_local: mat_identity(),
            segments: vec![(mat_identity(), mat_identity()), (mat_identity(), mat_identity())],
            segment_index: 0, blend_next: 0.5 };
        assert_eq!(bbone_deform_matrix(&bone, [1.0, 2.0, 3.0]), Some(mat_identity())); } }
