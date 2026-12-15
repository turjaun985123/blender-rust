//! mathutils.kdtree: insert mesh vertices, balance, find / find_n / find_range.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/mathutils.kdtree.0.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: bpy mesh/cursor data access (KD-tree queries over supplied points written)";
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

/// Balanced KD-tree stand-in: points stored with their original index;
/// queries return exact nearest results sorted by distance (the original
/// balances a real tree; results are identical).
#[derive(Clone, Debug, Default)] pub struct KdTree { pub points: Vec<(Vec3, usize)>, pub balanced: bool }
impl KdTree {
    pub fn new(size: usize) -> Self { Self { points: Vec::with_capacity(size), balanced: false } }
    pub fn insert(&mut self, co: Vec3, index: usize) { self.points.push((co, index)); }
    pub fn balance(&mut self) { self.balanced = true; }
    fn sorted(&self, co_find: Vec3) -> Vec<(Vec3, usize, f64)> { let mut hits: Vec<_> = self.points
            .iter().map(|(co, i)| (*co, *i, v_len(v_sub(*co, co_find)))).collect();
        hits.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap()); hits }
    pub fn find(&self, co_find: Vec3) -> Option<(Vec3, usize, f64)> {
        self.sorted(co_find).into_iter().next() }
    pub fn find_n(&self, co_find: Vec3, n: usize) -> Vec<(Vec3, usize, f64)> {
        self.sorted(co_find).into_iter().take(n).collect() }
    pub fn find_range(&self, co_find: Vec3, radius: f64) -> Vec<(Vec3, usize, f64)> {
        self.sorted(co_find).into_iter().filter(|h| h.2 <= radius).collect() }
}
/// Cursor location in object space: matrix_world^-1 @ cursor.
pub fn cursor_in_object_space(matrix_world: &Mat4, cursor: Vec3) -> Option<Vec3> {
    Some(mat_vec(&mat_inverted(matrix_world)?, cursor)) }
pub fn example(vertices: &[Vec3], matrix_world: &Mat4, cursor: Vec3)
        -> (Option<(Vec3, usize, f64)>, Vec<(Vec3, usize, f64)>, Vec<(Vec3, usize, f64)>) {
    let mut kd = KdTree::new(vertices.len());
    for (i, v) in vertices.iter().enumerate() { kd.insert(*v, i); }
    kd.balance();
    let closest_to_center = kd.find([0.0, 0.0, 0.0]);
    let co_find = cursor_in_object_space(matrix_world, cursor).unwrap_or([0.0; 3]);
    (closest_to_center, kd.find_n(co_find, 10), kd.find_range(co_find, 0.5)) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn queries() { let verts = [[0.1, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.3, 0.0]];
        let (near, ten, range) = example(&verts, &mat_identity(), [0.0; 3]);
        assert_eq!(near.unwrap().1, 0); assert_eq!(ten.len(), 3); assert_eq!(range.len(), 2); } }
