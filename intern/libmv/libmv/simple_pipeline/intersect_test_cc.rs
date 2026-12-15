//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/intersect_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! EuclideanIntersect test: cameras R1=RotZ(-0.1) t1=(1,1,10),
//! R2=RotX(-0.1) t2=(-2,-1,10), 30 points, L-infinity error < 1e-8.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/intersect_test.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: random points replaced by a deterministic LCG sequence in the same range";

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

/// Algebraic n-view triangulation (DLT): rows x*P[2]-P[0], y*P[2]-P[1].
pub fn nview_triangulate_algebraic(points: &[[f64;2]], cameras: &[Mat34]) -> Vec4 {
    let mut rows = Vec::new();
    for (p, cam) in points.iter().zip(cameras) {
        rows.push((0..4).map(|j| p[0]*cam[2][j]-cam[0][j]).collect::<Vec<_>>());
        rows.push((0..4).map(|j| p[1]*cam[2][j]-cam[1][j]).collect::<Vec<_>>());
    }
    let x = null_vector(&rows, 4);
    [x[0],x[1],x[2],x[3]]
}
pub fn p_from_krt(k: &Mat3, r: &Mat3, t: &Vec3) -> Mat34 {
    let kr = mat3_mul(k, r);
    let kt = mat3_vec(k, t);
    [[kr[0][0],kr[0][1],kr[0][2],kt[0]],
     [kr[1][0],kr[1][1],kr[1][2],kt[1]],
     [kr[2][0],kr[2][1],kr[2][2],kt[2]]]
}

fn rotation_around_z(a: f64) -> Mat3 {
    [[a.cos(),-a.sin(),0.0],[a.sin(),a.cos(),0.0],[0.0,0.0,1.0]]
}
fn rotation_around_x(a: f64) -> Mat3 {
    [[1.0,0.0,0.0],[0.0,a.cos(),-a.sin()],[0.0,a.sin(),a.cos()]]
}
fn project(p: &Mat34, x: &Vec3) -> [f64;2] {
    let v = [p[0][0]*x[0]+p[0][1]*x[1]+p[0][2]*x[2]+p[0][3],
             p[1][0]*x[0]+p[1][1]*x[1]+p[1][2]*x[2]+p[1][3],
             p[2][0]*x[0]+p[2][1]*x[1]+p[2][2]*x[2]+p[2][3]];
    [v[0]/v[2], v[1]/v[2]]
}
fn euclidean_intersect(markers: &[Marker], rec: &mut EuclideanReconstruction) -> bool {
    if markers.len() < 2 { return false; }
    let cameras: Vec<Mat34> = markers.iter().map(|m| {
        let c = rec.camera_for_image(m.image).unwrap();
        p_from_krt(&MAT3_IDENTITY, &c.r, &c.t)
    }).collect();
    let points: Vec<[f64;2]> = markers.iter().map(|m| [m.x,m.y]).collect();
    let xp = nview_triangulate_algebraic(&points, &cameras);
    rec.insert_point(markers[0].track, [xp[0]/xp[3], xp[1]/xp[3], xp[2]/xp[3]]);
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn euclidean_intersect_recovers_points() {
        let (r1, t1) = (rotation_around_z(-0.1), [1.0,1.0,10.0]);
        let (r2, t2) = (rotation_around_x(-0.1), [-2.0,-1.0,10.0]);
        let p1 = p_from_krt(&MAT3_IDENTITY, &r1, &t1);
        let p2 = p_from_krt(&MAT3_IDENTITY, &r2, &t2);
        // Deterministic stand-in for Eigen::Matrix::Random (values in [-1,1]).
        let mut seed = 0x12345678u64;
        let mut rand = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 33) as f64)/(1u64<<31) as f64 - 1.0
        };
        for _ in 0..30 {
            let expected: Vec3 = [rand(), rand(), rand()];
            let x1 = project(&p1, &expected);
            let x2 = project(&p2, &expected);
            let mut rec = EuclideanReconstruction::new();
            rec.insert_camera(1, r1, t1);
            rec.insert_camera(2, r2, t2);
            let markers = [Marker{image:1,track:0,x:x1[0],y:x1[1],weight:1.0},
                           Marker{image:2,track:0,x:x2[0],y:x2[1],weight:1.0}];
            assert!(euclidean_intersect(&markers, &mut rec));
            let estimated = rec.point_for_track(0).unwrap().x;
            let dist = (0..3).map(|i| (estimated[i]-expected[i]).abs())
                             .fold(0.0f64, f64::max);
            assert!(dist < 1e-8, "L-inf distance {dist}");
        }
    }
}
