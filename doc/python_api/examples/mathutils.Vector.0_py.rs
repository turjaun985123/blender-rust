//! mathutils.Vector: comparisons, arithmetic, swizzles, slice assignment, bytes.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/mathutils.Vector.0.py";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";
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

pub fn vec_cmp(a: Vec3, b: Vec3) -> std::cmp::Ordering { // lexicographic, as mathutils
    for i in 0..3 { match a[i].partial_cmp(&b[i]) { Some(std::cmp::Ordering::Equal) | None => {}
        Some(o) => return o } } std::cmp::Ordering::Equal }
pub fn to_4d(v: Vec3) -> [f64; 4] { [v[0], v[1], v[2], 1.0] }
pub fn swizzle3(v: [f64; 4], idx: [usize; 3]) -> Vec3 { [v[idx[0]], v[idx[1]], v[idx[2]]] }
pub struct ExampleTrace { pub comparisons: [bool; 6], pub sum: Vec3, pub diff: Vec3,
    pub dot: f64, pub scaled: Vec3, pub mat_vec: Vec3, pub quat_vec: Vec3, pub neg: Vec3,
    pub x: f64, pub len: usize, pub vec: Vec3, pub vec2d: [f64; 2], pub vec4d: [f64; 4] }
pub fn example() -> ExampleTrace { let mut vec: Vec3 = [0.0, 0.0, 1.0];
    let mut vec_a = v_norm(vec); let vec_b: Vec3 = [0.0, 1.0, 2.0];
    let mut vec2d = [1.0, 2.0]; let vec3d: Vec3 = [1.0, 0.0, 0.0];
    let mut vec4d = to_4d(vec_a);
    let quat: Quat = [1.0, 0.0, 0.0, 0.0]; let matrix = mat_identity();
    let ord = vec_cmp(vec_a, vec_b);
    let comparisons = [vec_a == vec_b, vec_a != vec_b, ord == std::cmp::Ordering::Greater,
        ord != std::cmp::Ordering::Less, ord == std::cmp::Ordering::Less,
        ord != std::cmp::Ordering::Greater];
    let (sum, diff, dot, scaled) = (v_add(vec_a, vec_b), v_sub(vec_a, vec_b),
        v_dot(vec_a, vec_b), v_scale(vec_a, 10.0));
    let (mv, qv, neg, x, len) = (mat_vec(&matrix, vec_a), quat_rotate(quat, vec_a),
        v_scale(vec_a, -1.0), vec_a[0], vec.len());
    vec_a = vec_b; vec_a = [1.0, 2.0, 3.0]; let _ = vec_a;
    vec2d = [vec3d[0], vec3d[1]];
    vec = [vec[2], vec[1], vec[0]];                 // vec.xyz = vec.zyx
    vec[0] = vec4d[2]; vec[1] = vec4d[3];           // vec.xy = vec4d.zw
    vec = swizzle3(vec4d, [3, 2, 2]);               // vec.xyz = vec4d.wzz
    vec4d = [vec[1], vec[0], vec[1], vec[0]];       // vec4d.wxyz = vec.yxyx (w,y,x,y order written back)
    ExampleTrace { comparisons, sum, diff, dot, scaled, mat_vec: mv, quat_vec: qv,
        neg, x, len, vec, vec2d, vec4d } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn trace() { let t = example();
        assert_eq!(t.comparisons, [false, true, false, false, true, true]);
        assert_eq!(t.dot, 2.0); assert_eq!(t.vec, [1.0, 1.0, 1.0]); // wzz of [0,0,1,1]
        assert_eq!(t.vec2d, [1.0, 0.0]); assert_eq!(f32_bytes(&t.vec).len(), 12); } }
