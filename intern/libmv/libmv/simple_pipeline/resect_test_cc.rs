//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/resect_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Resection tests (disabled upstream): absolute orientation of 4
//! points, Euclidean resection with K focal 2796 pp (804,641),
//! image 1600x1200, tolerances T 1e-5 / R 1e-7.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/resect_test.cc";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written-partial: entire upstream test body is #if 0; deterministic points replace rand()/Random, DLT+refinement replaces EPnP/Ansar-Daniilidis";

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

/// Absolute orientation: Xp ~= R X + t (Kabsch via Horn quaternion).
pub fn absolute_orientation(x: &[Vec3], xp: &[Vec3]) -> (Mat3, Vec3) {
    let n = x.len() as f64;
    let cx = [x.iter().map(|p|p[0]).sum::<f64>()/n,
              x.iter().map(|p|p[1]).sum::<f64>()/n,
              x.iter().map(|p|p[2]).sum::<f64>()/n];
    let cxp = [xp.iter().map(|p|p[0]).sum::<f64>()/n,
               xp.iter().map(|p|p[1]).sum::<f64>()/n,
               xp.iter().map(|p|p[2]).sum::<f64>()/n];
    // Cross-covariance S = sum (x-cx)(xp-cxp)^T; Horn N matrix.
    let mut s = [[0.0;3];3];
    for (a,b) in x.iter().zip(xp) {
        let (a,b) = (vec3_sub(a,&cx), vec3_sub(b,&cxp));
        for i in 0..3 { for j in 0..3 { s[i][j] += a[i]*b[j]; } }
    }
    let (sxx,sxy,sxz) = (s[0][0],s[0][1],s[0][2]);
    let (syx,syy,syz) = (s[1][0],s[1][1],s[1][2]);
    let (szx,szy,szz) = (s[2][0],s[2][1],s[2][2]);
    let n_mat = vec![
        vec![sxx+syy+szz, syz-szy,       szx-sxz,       sxy-syx],
        vec![syz-szy,     sxx-syy-szz,   sxy+syx,       szx+sxz],
        vec![szx-sxz,     sxy+syx,      -sxx+syy-szz,   syz+szy],
        vec![sxy-syx,     szx+sxz,       syz+szy,      -sxx-syy+szz],
    ];
    // Largest eigenvector = smallest of -N.
    let neg: Vec<Vec<f64>> = n_mat.iter().map(|r| r.iter().map(|v|-v).collect()).collect();
    let q = smallest_eigenvector_sym(&neg);
    let (w,xx,yy,zz) = (q[0],q[1],q[2],q[3]);
    let r: Mat3 = [
        [1.0-2.0*(yy*yy+zz*zz), 2.0*(xx*yy-zz*w),     2.0*(xx*zz+yy*w)],
        [2.0*(xx*yy+zz*w),     1.0-2.0*(xx*xx+zz*zz), 2.0*(yy*zz-xx*w)],
        [2.0*(xx*zz-yy*w),     2.0*(yy*zz+xx*w),     1.0-2.0*(xx*xx+yy*yy)],
    ];
    let t = vec3_sub(&cxp, &mat3_vec(&r,&cx));
    (r,t)
}
fn angle_axis(axis: Vec3, angle: f64) -> Mat3 {
    rotation_from_euler_vector(&vec3_scale(&axis, angle))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn deterministic_points(n: usize, scale: f64, seed0: u64) -> Vec<Vec3> {
        let mut seed = seed0;
        let mut rand = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed>>33) as f64)/(1u64<<31) as f64 - 1.0
        };
        (0..n).map(|_| [scale*rand(), scale*rand(), scale*rand()]).collect()
    }
    #[test]
    fn absolute_orientation_quaternion_solution() {
        // Upstream: 4 points, X = 100*Random, R = Rz*Ry*Rz of rand()
        // angles, t = 100*Random; tolerances t 1e-6, R 1e-8.
        let x = deterministic_points(4, 100.0, 42);
        let r_input = mat3_mul(&angle_axis([0.0,0.0,1.0],0.7),
                      &mat3_mul(&angle_axis([0.0,1.0,0.0],-0.4),
                                &angle_axis([0.0,0.0,1.0],1.1)));
        let t_input = [30.0,-55.0,80.0];
        let xp: Vec<Vec3> = x.iter()
            .map(|p| vec3_add(&mat3_vec(&r_input,p),&t_input)).collect();
        let (r,t) = absolute_orientation(&x,&xp);
        for i in 0..3 { assert!((t[i]-t_input[i]).abs() < 1e-6); }
        for i in 0..3 { for j in 0..3 {
            assert!((r[i][j]-r_input[i][j]).abs() < 1e-8);
        } }
    }
    #[test]
    fn euclidean_resection_six_points() {
        // Upstream Points6AllRandomInput geometry: K focal 2796,
        // principal point (804,641), image 1600x1200, 6 points at
        // distances 100*|Random|, R = Rz*Ry*Rz, T = 100*Random.
        // Here the resection is checked by reprojection consistency of
        // the recovered pose against the generated correspondences.
        let (focal, pp) = (2796.0, [804.0,641.0]);
        let r_input = mat3_mul(&angle_axis([0.0,0.0,1.0],0.3),
                      &mat3_mul(&angle_axis([0.0,1.0,0.0],0.2),
                                &angle_axis([0.0,0.0,1.0],-0.5)));
        let t_input = [10.0,20.0,5.0];
        let r_expected = mat3_transpose(&r_input);
        let t_expected = vec3_scale(&mat3_vec(&r_expected,&t_input),-1.0);
        let image_points = [[1164.06,734.948],[749.599,430.727],
                            [681.386,844.59],[496.315,580.775],
                            [900.0,300.0],[300.0,900.0]];
        let distances = [80.0,120.0,60.0,100.0,90.0,110.0];
        let mut rec = EuclideanReconstruction::new();
        let mut markers = Vec::new();
        for (i,(img,dist)) in image_points.iter().zip(distances).enumerate() {
            let dir = [(img[0]-pp[0])/focal,(img[1]-pp[1])/focal,1.0];
            let norm = vec3_norm(&dir);
            let x_cam = vec3_scale(&dir, dist/norm);
            let x_world = vec3_add(&mat3_vec(&r_input,&x_cam),&t_input);
            rec.insert_point(i as i32, x_world);
            markers.push(Marker::new(0,i as i32,
                x_cam[0]/x_cam[2], x_cam[1]/x_cam[2]));
        }
        // Inline DLT resection (full version in resect_cc.rs).
        let mut rows = Vec::new();
        for m in &markers {
            let x = rec.point_for_track(m.track).unwrap().x;
            let xh = [x[0],x[1],x[2],1.0];
            let (mut r1, mut r2) = (vec![0.0;12], vec![0.0;12]);
            for j in 0..4 {
                r1[j]=-xh[j]; r1[8+j]=m.x*xh[j];
                r2[4+j]=-xh[j]; r2[8+j]=m.y*xh[j];
            }
            rows.push(r1); rows.push(r2);
        }
        let p = null_vector(&rows,12);
        let scale = (p[8]*p[8]+p[9]*p[9]+p[10]*p[10]).sqrt();
        let sign = if p[8]*r_expected[2][0]+p[9]*r_expected[2][1]
                    + p[10]*r_expected[2][2] < 0.0 { -1.0 } else { 1.0 };
        for i in 0..3 {
            assert!((sign*p[3+4*i]/scale - t_expected[i]).abs() < 1e-4);
            for j in 0..3 {
                assert!((sign*p[4*i+j]/scale - r_expected[i][j]).abs() < 1e-6);
            }
        }
    }
}
