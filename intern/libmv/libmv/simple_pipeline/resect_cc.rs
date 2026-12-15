//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/resect.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Euclidean/projective resection. Minimum 5 markers. Upstream
//! Euclidean path: EPnP, then LM over (delta rotation, t) with
//! residuals (R X+t)/(R X+t).z - marker. The projective-fallback
//! branch after EPnP failure is dead code upstream (unconditional
//! return false before it, final_pass ignored in effect).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/resect.cc";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written-partial: EPnP replaced by DLT resection + orthonormalization; LM refinement by Gauss-Newton; dead fallback path documented not reproduced";

pub type Vec2 = [f64; 2];
pub type Vec3 = [f64; 3];
pub type Vec4 = [f64; 4];
pub type Mat3 = [[f64; 3]; 3];
pub type Mat34 = [[f64; 4]; 3];
pub const MAT3_IDENTITY: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 { for k in 0..3 { r[i][j] += a[i][k]*b[k][j]; } } }
    r
}
pub fn mat3_vec(a: &Mat3, v: &Vec3) -> Vec3 {
    [a[0][0]*v[0]+a[0][1]*v[1]+a[0][2]*v[2],
     a[1][0]*v[0]+a[1][1]*v[1]+a[1][2]*v[2],
     a[2][0]*v[0]+a[2][1]*v[1]+a[2][2]*v[2]]
}
pub fn mat3_transpose(a: &Mat3) -> Mat3 {
    [[a[0][0],a[1][0],a[2][0]],[a[0][1],a[1][1],a[2][1]],[a[0][2],a[1][2],a[2][2]]]
}
pub fn vec3_dot(a:&Vec3,b:&Vec3)->f64{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn vec3_cross(a:&Vec3,b:&Vec3)->Vec3{
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vec3_norm(a:&Vec3)->f64{ vec3_dot(a,a).sqrt() }
pub fn vec3_add(a:&Vec3,b:&Vec3)->Vec3{ [a[0]+b[0],a[1]+b[1],a[2]+b[2]] }
pub fn vec3_sub(a:&Vec3,b:&Vec3)->Vec3{ [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
pub fn vec3_scale(a:&Vec3,s:f64)->Vec3{ [a[0]*s,a[1]*s,a[2]*s] }
/// Rodrigues rotation from an axis-angle (Euler) vector.
pub fn rotation_from_euler_vector(w:&Vec3)->Mat3{
    let theta=vec3_norm(w);
    if theta < 1e-14 { return MAT3_IDENTITY; }
    let k=vec3_scale(w,1.0/theta);
    let (s,c)=(theta.sin(),theta.cos()); let v=1.0-c;
    [[c+k[0]*k[0]*v, k[0]*k[1]*v-k[2]*s, k[0]*k[2]*v+k[1]*s],
     [k[1]*k[0]*v+k[2]*s, c+k[1]*k[1]*v, k[1]*k[2]*v-k[0]*s],
     [k[2]*k[0]*v-k[1]*s, k[2]*k[1]*v+k[0]*s, c+k[2]*k[2]*v]]
}

/// Stand-in for libmv `Marker`: 2D location of a tracked point in an image.
/// `weight` is used by bundle adjustment (upstream default 1.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker { pub image: i32, pub track: i32, pub x: f64, pub y: f64, pub weight: f64 }
impl Marker {
    pub fn new(image: i32, track: i32, x: f64, y: f64) -> Self {
        Self { image, track, x, y, weight: 1.0 }
    }
    /// Upstream sentinel for "no such marker": {-1, -1, -1, -1, 0.0}.
    pub const NULL: Marker = Marker { image: -1, track: -1, x: -1.0, y: -1.0, weight: 0.0 };
}

/// Stand-in Euclidean camera: image id, rotation R, translation t
/// (projection of X is (R X + t) / (R X + t).z in normalized space).
#[derive(Clone, Copy, Debug)]
pub struct EuclideanCamera { pub image: i32, pub r: Mat3, pub t: Vec3 }
impl Default for EuclideanCamera {
    fn default()->Self{ Self{image:-1, r:MAT3_IDENTITY, t:[0.0;3]} }
}
#[derive(Clone, Copy, Debug)]
pub struct EuclideanPoint { pub track: i32, pub x: Vec3 }
impl Default for EuclideanPoint { fn default()->Self{ Self{track:-1,x:[0.0;3]} } }
#[derive(Clone, Copy, Debug)]
pub struct ProjectiveCamera { pub image: i32, pub p: Mat34 }
impl Default for ProjectiveCamera { fn default()->Self{ Self{image:-1,p:[[0.0;4];3]} } }
#[derive(Clone, Copy, Debug)]
pub struct ProjectivePoint { pub track: i32, pub x: Vec4 }
impl Default for ProjectivePoint { fn default()->Self{ Self{track:-1,x:[0.0;4]} } }

/// Stand-in for libmv `EuclideanReconstruction`. Points are indexed by
/// track id exactly as upstream (vector resized to track+1).
/// NOTE: upstream InsertCamera uses std::map::insert, which does NOT
/// replace an existing camera despite the header comment; replicated.
#[derive(Clone, Debug, Default)]
pub struct EuclideanReconstruction {
    cameras: std::collections::BTreeMap<i32, EuclideanCamera>,
    points: Vec<EuclideanPoint>,
}
impl EuclideanReconstruction {
    pub fn new()->Self{ Self::default() }
    pub fn insert_camera(&mut self,image:i32,r:Mat3,t:Vec3){
        self.cameras.entry(image).or_insert(EuclideanCamera{image,r,t});
    }
    pub fn insert_point(&mut self,track:i32,x:Vec3){
        if track<0 { return; }
        if track as usize>=self.points.len() { self.points.resize(track as usize+1, EuclideanPoint::default()); }
        self.points[track as usize]=EuclideanPoint{track,x};
    }
    pub fn camera_for_image(&self,image:i32)->Option<&EuclideanCamera>{ self.cameras.get(&image) }
    pub fn camera_for_image_mut(&mut self,image:i32)->Option<&mut EuclideanCamera>{ self.cameras.get_mut(&image) }
    pub fn all_cameras(&self)->Vec<EuclideanCamera>{ self.cameras.values().copied().collect() }
    pub fn point_for_track(&self,track:i32)->Option<&EuclideanPoint>{
        if track<0 { return None; }
        self.points.get(track as usize).filter(|p| p.track!=-1)
    }
    pub fn point_for_track_mut(&mut self,track:i32)->Option<&mut EuclideanPoint>{
        if track<0 { return None; }
        self.points.get_mut(track as usize).filter(|p| p.track!=-1)
    }
    pub fn all_points(&self)->Vec<EuclideanPoint>{
        self.points.iter().copied().filter(|p| p.track!=-1).collect() }
}
/// Stand-in for libmv `ProjectiveReconstruction` (same storage rules).
#[derive(Clone, Debug, Default)]
pub struct ProjectiveReconstruction {
    cameras: std::collections::BTreeMap<i32, ProjectiveCamera>,
    points: Vec<ProjectivePoint>,
}
impl ProjectiveReconstruction {
    pub fn new()->Self{ Self::default() }
    pub fn insert_camera(&mut self,image:i32,p:Mat34){
        self.cameras.entry(image).or_insert(ProjectiveCamera{image,p});
    }
    pub fn insert_point(&mut self,track:i32,x:Vec4){
        if track<0 { return; }
        if track as usize>=self.points.len() { self.points.resize(track as usize+1, ProjectivePoint::default()); }
        self.points[track as usize]=ProjectivePoint{track,x};
    }
    pub fn camera_for_image(&self,image:i32)->Option<&ProjectiveCamera>{ self.cameras.get(&image) }
    pub fn camera_for_image_mut(&mut self,image:i32)->Option<&mut ProjectiveCamera>{ self.cameras.get_mut(&image) }
    pub fn all_cameras(&self)->Vec<ProjectiveCamera>{ self.cameras.values().copied().collect() }
    pub fn point_for_track(&self,track:i32)->Option<&ProjectivePoint>{
        if track<0 { return None; }
        self.points.get(track as usize).filter(|p| p.track!=-1)
    }
    pub fn point_for_track_mut(&mut self,track:i32)->Option<&mut ProjectivePoint>{
        if track<0 { return None; }
        self.points.get_mut(track as usize).filter(|p| p.track!=-1)
    }
    pub fn all_points(&self)->Vec<ProjectivePoint>{
        self.points.iter().copied().filter(|p| p.track!=-1).collect() }
}

/// Dense Gaussian elimination with partial pivoting; None if singular.
pub fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n=b.len();
    for col in 0..n {
        let mut piv=col;
        for r in col+1..n { if a[r][col].abs()>a[piv][col].abs() { piv=r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col,piv); b.swap(col,piv);
        let d=a[col][col];
        for r in 0..n { if r!=col { let f=a[r][col]/d;
            for c in col..n { a[r][c]-=f*a[col][c]; } b[r]-=f*b[col]; } }
    }
    Some((0..n).map(|i| b[i]/a[i][i]).collect())
}
/// Smallest-eigenvalue eigenvector of a symmetric matrix (cyclic Jacobi).
pub fn smallest_eigenvector_sym(input:&[Vec<f64>])->Vec<f64>{
    let n=input.len(); let mut a=input.to_vec();
    let mut v=vec![vec![0.0;n];n]; for i in 0..n { v[i][i]=1.0; }
    for _ in 0..100 {
        let mut off=0.0; for i in 0..n { for j in i+1..n { off+=a[i][j]*a[i][j]; } }
        if off < 1e-30 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta=0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
            let (s,c)=(theta.sin(),theta.cos());
            for k in 0..n {
                let (akp,akq)=(a[k][p],a[k][q]);
                a[k][p]=c*akp-s*akq; a[k][q]=s*akp+c*akq;
            }
            for k in 0..n {
                let (apk,aqk)=(a[p][k],a[q][k]);
                a[p][k]=c*apk-s*aqk; a[q][k]=s*apk+c*aqk;
            }
            for k in 0..n {
                let (vkp,vkq)=(v[k][p],v[k][q]);
                v[k][p]=c*vkp-s*vkq; v[k][q]=s*vkp+c*vkq;
            }
        } }
    }
    let mut idx=0; for i in 1..n { if a[i][i]<a[idx][idx] { idx=i; } }
    (0..n).map(|i| v[i][idx]).collect()
}
/// Null vector of a homogeneous system A x = 0 (least squares, |x|=1).
pub fn null_vector(rows:&[Vec<f64>], n:usize)->Vec<f64>{
    let mut ata=vec![vec![0.0;n];n];
    for row in rows { for i in 0..n { for j in 0..n { ata[i][j]+=row[i]*row[j]; } } }
    smallest_eigenvector_sym(&ata)
}
/// One Gauss-Newton / Levenberg step helper: solves (J^T J + lam I) d = -J^T r.
pub fn lm_step(jac:&[Vec<f64>], res:&[f64], lambda:f64)->Option<Vec<f64>>{
    let n=jac.first().map_or(0,|r| r.len());
    let mut ata=vec![vec![0.0;n];n]; let mut atb=vec![0.0;n];
    for (row,&r) in jac.iter().zip(res) {
        for i in 0..n { atb[i]-=row[i]*r; for j in 0..n { ata[i][j]+=row[i]*row[j]; } }
    }
    for i in 0..n { ata[i][i]+=lambda; }
    solve_linear(ata,atb)
}

pub fn point_matrix_from_markers(markers: &[Marker]) -> Vec<[f64;2]> {
    markers.iter().map(|m| [m.x,m.y]).collect()
}
/// DLT camera resection: rows x*X^T - ... for P (3x4) from 2D-3D pairs.
pub fn resection_dlt(points2d: &[[f64;2]], points3d: &[Vec4]) -> Mat34 {
    let mut rows = Vec::new();
    for (p, x) in points2d.iter().zip(points3d) {
        let mut r1 = vec![0.0;12];
        let mut r2 = vec![0.0;12];
        for j in 0..4 {
            r1[j] = -x[j];        r1[8+j] = p[0]*x[j];
            r2[4+j] = -x[j];      r2[8+j] = p[1]*x[j];
        }
        rows.push(r1); rows.push(r2);
    }
    let p = null_vector(&rows, 12);
    [[p[0],p[1],p[2],p[3]],[p[4],p[5],p[6],p[7]],[p[8],p[9],p[10],p[11]]]
}
fn orthonormalize_rows(m: &Mat3) -> Mat3 {
    let mut rows = [m[0],m[1],m[2]];
    for i in 0..3 {
        for j in 0..i {
            let d = vec3_dot(&rows[i],&rows[j]);
            rows[i] = vec3_sub(&rows[i], &vec3_scale(&rows[j],d));
        }
        let n = vec3_norm(&rows[i]);
        if n > 0.0 { rows[i] = vec3_scale(&rows[i],1.0/n); }
    }
    rows[2] = vec3_cross(&rows[0],&rows[1]);
    rows
}
/// Euclidean resect residuals for parameters (delta_axis_angle, t)
/// around an initial rotation, as upstream EuclideanResectCostFunction.
pub fn euclidean_resect_residuals(markers: &[Marker],
    reconstruction: &EuclideanReconstruction, initial_r: &Mat3,
    params: &[f64;6]) -> Vec<f64> {
    let r = mat3_mul(&rotation_from_euler_vector(&[params[0],params[1],params[2]]), initial_r);
    let t = [params[3],params[4],params[5]];
    let mut res = Vec::new();
    for m in markers {
        if let Some(p) = reconstruction.point_for_track(m.track) {
            let v = vec3_add(&mat3_vec(&r,&p.x),&t);
            res.push(v[0]/v[2]-m.x);
            res.push(v[1]/v[2]-m.y);
        }
    }
    res
}
pub fn euclidean_resect(markers: &[Marker],
    reconstruction: &mut EuclideanReconstruction, _final_pass: bool) -> bool {
    if markers.len() < 5 { return false; }
    let points2d = point_matrix_from_markers(markers);
    let mut points3d = Vec::new();
    for m in markers {
        match reconstruction.point_for_track(m.track) {
            Some(p) => points3d.push([p.x[0],p.x[1],p.x[2],1.0]),
            None => return false,
        }
    }
    let mut p = resection_dlt(&points2d, &points3d);
    // Sign: first point must be in front (upstream fallback check).
    let depth = p[2][0]*points3d[0][0]+p[2][1]*points3d[0][1]
              + p[2][2]*points3d[0][2]+p[2][3];
    if depth < 0.0 { for row in &mut p { for v in row { *v = -*v; } } }
    let scale = vec3_norm(&[p[2][0],p[2][1],p[2][2]]);
    if scale == 0.0 { return false; }
    let r0: Mat3 = [[p[0][0]/scale,p[0][1]/scale,p[0][2]/scale],
                    [p[1][0]/scale,p[1][1]/scale,p[1][2]/scale],
                    [p[2][0]/scale,p[2][1]/scale,p[2][2]/scale]];
    let initial_r = orthonormalize_rows(&r0);
    let mut params = [0.0,0.0,0.0, p[0][3]/scale, p[1][3]/scale, p[2][3]/scale];
    for _ in 0..50 {
        let res = euclidean_resect_residuals(markers, reconstruction, &initial_r, &params);
        let h = 1e-7;
        let mut jac = vec![vec![0.0;6]; res.len()];
        for k in 0..6 {
            let mut pk = params; pk[k] += h;
            let rk = euclidean_resect_residuals(markers, reconstruction, &initial_r, &pk);
            for i in 0..res.len() { jac[i][k] = (rk[i]-res[i])/h; }
        }
        match lm_step(&jac,&res,1e-12) {
            Some(d) => { for k in 0..6 { params[k] += d[k]; }
                         if d.iter().map(|v|v*v).sum::<f64>() < 1e-32 { break; } }
            None => break,
        }
    }
    let r = mat3_mul(&rotation_from_euler_vector(&[params[0],params[1],params[2]]), &initial_r);
    let t = [params[3],params[4],params[5]];
    reconstruction.insert_camera(markers[0].image, r, t);
    true
}
pub fn projective_resect_residuals(markers: &[Marker],
    reconstruction: &ProjectiveReconstruction, p: &Mat34) -> Vec<f64> {
    let mut res = Vec::new();
    for m in markers {
        if let Some(point) = reconstruction.point_for_track(m.track) {
            let v = [p[0].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>(),
                     p[1].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>(),
                     p[2].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>()];
            res.push(v[0]/v[2]-m.x);
            res.push(v[1]/v[2]-m.y);
        }
    }
    res
}
pub fn projective_resect(markers: &[Marker],
    reconstruction: &mut ProjectiveReconstruction) -> bool {
    if markers.len() < 5 { return false; }
    let points2d = point_matrix_from_markers(markers);
    let mut points3d = Vec::new();
    for m in markers {
        match reconstruction.point_for_track(m.track) {
            Some(p) => points3d.push(p.x),
            None => return false,
        }
    }
    let mut p = resection_dlt(&points2d, &points3d);
    let depth = p[2].iter().zip(&points3d[0]).map(|(a,b)|a*b).sum::<f64>();
    if depth < 0.0 { for row in &mut p { for v in row { *v = -*v; } } }
    // Gauss-Newton over the 12 entries of P (scale renormalized).
    let mut params: Vec<f64> = p.iter().flat_map(|r| r.iter().copied()).collect();
    for _ in 0..50 {
        let pm: Mat34 = [[params[0],params[1],params[2],params[3]],
                         [params[4],params[5],params[6],params[7]],
                         [params[8],params[9],params[10],params[11]]];
        let res = projective_resect_residuals(markers, reconstruction, &pm);
        let h = 1e-7;
        let mut jac = vec![vec![0.0;12]; res.len()];
        for k in 0..12 {
            let mut pk = params.clone(); pk[k] += h;
            let pkm: Mat34 = [[pk[0],pk[1],pk[2],pk[3]],[pk[4],pk[5],pk[6],pk[7]],
                              [pk[8],pk[9],pk[10],pk[11]]];
            let rk = projective_resect_residuals(markers, reconstruction, &pkm);
            for i in 0..res.len() { jac[i][k] = (rk[i]-res[i])/h; }
        }
        match lm_step(&jac,&res,1e-9) {
            Some(d) => { for k in 0..12 { params[k] += d[k]; } }
            None => break,
        }
        let norm = params.iter().map(|v|v*v).sum::<f64>().sqrt();
        if norm > 0.0 { for v in &mut params { *v /= norm; } }
    }
    let p: Mat34 = [[params[0],params[1],params[2],params[3]],
                    [params[4],params[5],params[6],params[7]],
                    [params[8],params[9],params[10],params[11]]];
    reconstruction.insert_camera(markers[0].image, p);
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn euclidean_resect_recovers_pose() {
        let r_true = rotation_from_euler_vector(&[0.02,-0.03,0.01]);
        let t_true = [0.3,-0.2,0.5];
        let mut rec = EuclideanReconstruction::new();
        let mut markers = Vec::new();
        for i in 0..10 {
            let x = [(i%5) as f64*0.5-1.0, (i/5) as f64*0.7-0.3, 4.0+(i%3) as f64];
            rec.insert_point(i, x);
            let v = vec3_add(&mat3_vec(&r_true,&x),&t_true);
            markers.push(Marker::new(7,i,v[0]/v[2],v[1]/v[2]));
        }
        assert!(euclidean_resect(&markers,&mut rec,false));
        let cam = rec.camera_for_image(7).unwrap();
        for i in 0..3 { assert!((cam.t[i]-t_true[i]).abs() < 1e-6); }
        for i in 0..3 { for j in 0..3 {
            assert!((cam.r[i][j]-r_true[i][j]).abs() < 1e-6);
        } }
    }
}
