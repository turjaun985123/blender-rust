//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/initialize_reconstruction.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Two-frame initialization: normalized eight-point F, E from F
//! (calibrated), motion from essential matrix with cheirality check;
//! projective P1=[I|0], P2=[[e2]x F | e2]. Minimum 16 markers.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/initialize_reconstruction.cc";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: essential-matrix decomposition via Jacobi eigen instead of Eigen SVD; disabled Sampson LM refinement kept disabled";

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

/// Hartley-normalized eight-point fundamental matrix from correspondences.
pub fn normalized_eight_point(x1: &[[f64;2]], x2: &[[f64;2]]) -> Mat3 {
    fn normalizer(pts: &[[f64;2]]) -> Mat3 {
        let n = pts.len() as f64;
        let c = [pts.iter().map(|p|p[0]).sum::<f64>()/n,
                 pts.iter().map(|p|p[1]).sum::<f64>()/n];
        let mean_dist = pts.iter()
            .map(|p| ((p[0]-c[0]).powi(2)+(p[1]-c[1]).powi(2)).sqrt())
            .sum::<f64>()/n;
        let s = if mean_dist > 0.0 { std::f64::consts::SQRT_2/mean_dist } else { 1.0 };
        [[s,0.0,-s*c[0]],[0.0,s,-s*c[1]],[0.0,0.0,1.0]]
    }
    let (t1, t2) = (normalizer(x1), normalizer(x2));
    let apply = |t: &Mat3, p: [f64;2]| {
        let v = mat3_vec(t, &[p[0],p[1],1.0]); [v[0]/v[2], v[1]/v[2]]
    };
    let mut rows = Vec::new();
    for (a,b) in x1.iter().zip(x2) {
        let (a,b) = (apply(&t1,*a), apply(&t2,*b));
        rows.push(vec![b[0]*a[0],b[0]*a[1],b[0],b[1]*a[0],b[1]*a[1],b[1],a[0],a[1],1.0]);
    }
    let f = null_vector(&rows, 9);
    let f = [[f[0],f[1],f[2]],[f[3],f[4],f[5]],[f[6],f[7],f[8]]];
    let f = rank2_project(&f);
    mat3_mul(&mat3_transpose(&t2), &mat3_mul(&f, &t1))
}
/// Zero the smallest singular value (via eigendecomposition of F^T F).
pub fn rank2_project(f: &Mat3) -> Mat3 {
    let ftf = mat3_mul(&mat3_transpose(f), f);
    let rows: Vec<Vec<f64>> = ftf.iter().map(|r| r.to_vec()).collect();
    let v = smallest_eigenvector_sym(&rows);
    let fv = mat3_vec(f, &[v[0],v[1],v[2]]);
    let mut out = *f;
    for i in 0..3 { for j in 0..3 { out[i][j] -= fv[i]*v[j]; } }
    out
}
/// Sampson distance of a correspondence under F.
pub fn sampson_distance(f: &Mat3, x1: [f64;2], x2: [f64;2]) -> f64 {
    let fx1 = mat3_vec(f, &[x1[0],x1[1],1.0]);
    let ftx2 = mat3_vec(&mat3_transpose(f), &[x2[0],x2[1],1.0]);
    let num = x2[0]*fx1[0] + x2[1]*fx1[1] + fx1[2];
    let den = (fx1[0]*fx1[0] + fx1[1]*fx1[1] + ftx2[0]*ftx2[0] + ftx2[1]*ftx2[1]).sqrt();
    if den == 0.0 { 0.0 } else { num/den }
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

pub fn get_images_in_markers(markers: &[Marker]) -> (i32, i32) {
    if markers.len() < 2 { return (-1, -1); }
    let image1 = markers[0].image;
    for m in &markers[1..] {
        if m.image != image1 { return (image1, m.image); }
    }
    (image1, -1)
}
fn paired_points(markers: &[Marker], image1: i32, image2: i32)
    -> (Vec<[f64;2]>, Vec<[f64;2]>) {
    let mut tracks: Vec<i32> = markers.iter().map(|m| m.track).collect();
    tracks.sort_unstable(); tracks.dedup();
    let (mut x1, mut x2) = (Vec::new(), Vec::new());
    for track in tracks {
        let a = markers.iter().find(|m| m.image==image1 && m.track==track);
        let b = markers.iter().find(|m| m.image==image2 && m.track==track);
        if let (Some(a), Some(b)) = (a,b) { x1.push([a.x,a.y]); x2.push([b.x,b.y]); }
    }
    (x1, x2)
}
/// DecodeF: rank-2 projection of an encoded fundamental matrix.
pub fn decode_f(encoded: &[f64;9]) -> Mat3 {
    rank2_project(&[[encoded[0],encoded[1],encoded[2]],
                    [encoded[3],encoded[4],encoded[5]],
                    [encoded[6],encoded[7],encoded[8]]])
}
fn skew(v: &Vec3) -> Mat3 {
    [[0.0,-v[2],v[1]],[v[2],0.0,-v[0]],[-v[1],v[0],0.0]]
}
/// Motion (R,t) from essential matrix: E = [t]x R, four solutions,
/// chosen by triangulating the first correspondence in front of both.
pub fn motion_from_essential(e: &Mat3, x1: [f64;2], x2: [f64;2])
    -> Option<(Mat3, Vec3)> {
    // t is the left null vector of E; enforce singular values (1,1,0)
    // by projecting: E' = U diag(1,1,0) V^T approximated via rank2 + scale.
    let ete = mat3_mul(&mat3_transpose(e), e);
    let rows: Vec<Vec<f64>> = ete.iter().map(|r| r.to_vec()).collect();
    let v3 = smallest_eigenvector_sym(&rows);
    let e = rank2_project(e);
    let eet = mat3_mul(&e, &mat3_transpose(&e));
    let rows: Vec<Vec<f64>> = eet.iter().map(|r| r.to_vec()).collect();
    let u3 = smallest_eigenvector_sym(&rows);
    let t: Vec3 = [u3[0],u3[1],u3[2]];
    let _ = v3;
    // R candidates from the two twisted-pair solutions:
    // R = [t]x^T E scaled, orthonormalized, and its transpose partner.
    let w: Mat3 = [[0.0,-1.0,0.0],[1.0,0.0,0.0],[0.0,0.0,1.0]];
    let _ = w;
    let base = mat3_mul(&mat3_transpose(&skew(&t)), &e);
    let orthonormalize = |m: &Mat3| -> Mat3 {
        let mut rows = [m[0], m[1], m[2]];
        for i in 0..3 {
            for j in 0..i {
                let d = vec3_dot(&rows[i], &rows[j]);
                rows[i] = vec3_sub(&rows[i], &vec3_scale(&rows[j], d));
            }
            let n = vec3_norm(&rows[i]);
            if n > 0.0 { rows[i] = vec3_scale(&rows[i], 1.0/n); }
        }
        rows[2] = vec3_cross(&rows[0], &rows[1]);
        rows
    };
    let r_a = orthonormalize(&base);
    let r_b = orthonormalize(&mat3_transpose(&base));
    for r in [r_a, r_b] {
        for sign in [1.0,-1.0] {
            let tt = vec3_scale(&t, sign);
            let p1: Mat34 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
            let p2 = p_from_krt(&MAT3_IDENTITY, &r, &tt);
            let xp = nview_triangulate_algebraic(&[x1,x2], &[p1,p2]);
            if xp[3] == 0.0 { continue; }
            let x = [xp[0]/xp[3], xp[1]/xp[3], xp[2]/xp[3]];
            let in_front1 = x[2] > 0.0;
            let in_front2 = vec3_add(&mat3_vec(&r,&x), &tt)[2] > 0.0;
            if in_front1 && in_front2 { return Some((r, tt)); }
        }
    }
    None
}
pub fn euclidean_reconstruct_two_frames(markers: &[Marker],
    reconstruction: &mut EuclideanReconstruction) -> bool {
    if markers.len() < 16 { return false; }
    let (image1, image2) = get_images_in_markers(markers);
    if image2 < 0 { return false; }
    let (x1, x2) = paired_points(markers, image1, image2);
    if x1.len() < 8 { return false; }
    let f = normalized_eight_point(&x1, &x2);
    // Calibrated: essential matrix equals F (FundamentalToEssential).
    match motion_from_essential(&f, x1[0], x2[0]) {
        Some((r,t)) => {
            reconstruction.insert_camera(image1, MAT3_IDENTITY, [0.0;3]);
            reconstruction.insert_camera(image2, r, t);
            true
        }
        None => false,
    }
}
/// Projections from F: P1 = [I|0], P2 = [[e2]x F | e2], e2 = left
/// null vector of F (epipole in image 2).
pub fn projections_from_fundamental(f: &Mat3) -> (Mat34, Mat34) {
    let p1: Mat34 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
    let fft = mat3_mul(f, &mat3_transpose(f));
    let rows: Vec<Vec<f64>> = fft.iter().map(|r| r.to_vec()).collect();
    let e = smallest_eigenvector_sym(&rows);
    let e: Vec3 = [e[0],e[1],e[2]];
    let m = mat3_mul(&skew(&e), f);
    let p2: Mat34 = [[m[0][0],m[0][1],m[0][2],e[0]],
                     [m[1][0],m[1][1],m[1][2],e[1]],
                     [m[2][0],m[2][1],m[2][2],e[2]]];
    (p1, p2)
}
pub fn projective_reconstruct_two_frames(markers: &[Marker],
    reconstruction: &mut ProjectiveReconstruction) -> bool {
    if markers.len() < 16 { return false; }
    let (image1, image2) = get_images_in_markers(markers);
    if image2 < 0 { return false; }
    let (x1, x2) = paired_points(markers, image1, image2);
    if x1.len() < 8 { return false; }
    let f = normalized_eight_point(&x1, &x2);
    // Upstream Sampson-distance LM refinement of F is #if 0 (disabled).
    let (p1, p2) = projections_from_fundamental(&f);
    reconstruction.insert_camera(image1, p1);
    reconstruction.insert_camera(image2, p2);
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projective_two_frames_from_synthetic() {
        // Points in front of P1=[I|0] and a shifted/rotated P2.
        let r = rotation_from_euler_vector(&[0.0,0.05,0.0]);
        let t = [-0.5,0.0,0.0];
        let p2 = p_from_krt(&MAT3_IDENTITY,&r,&t);
        let mut markers = Vec::new();
        for i in 0..12 {
            let x = [(i%4) as f64*0.4-0.6, (i/4) as f64*0.4-0.4, 5.0+(i%3) as f64];
            markers.push(Marker::new(1,i,x[0]/x[2],x[1]/x[2]));
            let v = vec3_add(&mat3_vec(&r,&x),&t);
            markers.push(Marker::new(2,i,v[0]/v[2],v[1]/v[2]));
        }
        let mut rec = ProjectiveReconstruction::new();
        assert!(projective_reconstruct_two_frames(&markers,&mut rec));
        assert!(rec.camera_for_image(1).is_some() && rec.camera_for_image(2).is_some());
        let _ = p2;
    }
    #[test]
    fn too_few_markers() {
        let mut rec = EuclideanReconstruction::new();
        assert!(!euclidean_reconstruct_two_frames(&[],&mut rec));
    }
}
