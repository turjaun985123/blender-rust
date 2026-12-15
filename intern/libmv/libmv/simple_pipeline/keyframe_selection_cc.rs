//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/keyframe_selection.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Keyframe selection by GRIC (H: d=2,k=8; F: d=3,k=7; r=4;
//! lambda3=2, sigma2=0.01) and reconstruction variance.
//! Correspondence ratio must lie in [Tmin,Tmax]=[0.8,1.0], at least
//! 8 correspondences; fallback jumps current+10 frames.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/keyframe_selection.cc";
pub const ORIGINAL_LINES: u32 = 435;
pub const STATUS: &str = "written-partial: bundle Jacobian covariance (JTJ pseudo-inverse, 7 clamped eigenvalues) replaced by triangulation/reprojection variance proxy; homography/fundamental estimators are DLT stand-ins";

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

/// Stand-in for libmv `Tracks` (see tracks_h.rs in this batch).
#[derive(Clone, Debug, Default)]
pub struct Tracks { markers: Vec<Marker> }
impl Tracks {
    pub fn new() -> Self { Self::default() }
    pub fn from_markers(markers: Vec<Marker>) -> Self { Self { markers } }
    pub fn insert(&mut self, image:i32, track:i32, x:f64, y:f64, weight:f64) {
        for m in &mut self.markers {
            if m.image==image && m.track==track { m.x=x; m.y=y; return; }
        }
        self.markers.push(Marker{image,track,x,y,weight});
    }
    pub fn all_markers(&self)->Vec<Marker>{ self.markers.clone() }
    pub fn markers_in_image(&self,image:i32)->Vec<Marker>{
        self.markers.iter().copied().filter(|m| m.image==image).collect() }
    pub fn markers_for_track(&self,track:i32)->Vec<Marker>{
        self.markers.iter().copied().filter(|m| m.track==track).collect() }
    pub fn markers_in_both_images(&self,a:i32,b:i32)->Vec<Marker>{
        self.markers.iter().copied().filter(|m| m.image==a||m.image==b).collect() }
    pub fn markers_for_tracks_in_both_images(&self,a:i32,b:i32)->Vec<Marker>{
        let mut ta:Vec<i32>=self.markers.iter().filter(|m|m.image==a).map(|m|m.track).collect();
        let mut tb:Vec<i32>=self.markers.iter().filter(|m|m.image==b).map(|m|m.track).collect();
        ta.sort_unstable(); tb.sort_unstable();
        let common:Vec<i32>=ta.iter().copied().filter(|t| tb.binary_search(t).is_ok()).collect();
        self.markers.iter().copied()
            .filter(|m| (m.image==a||m.image==b) && common.binary_search(&m.track).is_ok()).collect()
    }
    pub fn marker_in_image_for_track(&self,image:i32,track:i32)->Marker{
        self.markers.iter().copied().find(|m| m.image==image&&m.track==track).unwrap_or(Marker::NULL) }
    pub fn remove_markers_for_track(&mut self,track:i32){ self.markers.retain(|m| m.track!=track); }
    pub fn remove_marker(&mut self,image:i32,track:i32){
        self.markers.retain(|m| m.image!=image||m.track!=track); }
    pub fn max_image(&self)->i32{ self.markers.iter().map(|m|m.image).max().unwrap_or(0).max(0) }
    pub fn max_track(&self)->i32{ self.markers.iter().map(|m|m.track).max().unwrap_or(0).max(0) }
    pub fn num_markers(&self)->usize{ self.markers.len() }
}
pub fn coordinates_for_markers_in_image(markers:&[Marker],image:i32)->Vec<Vec2>{
    markers.iter().filter(|m|m.image==image).map(|m|[m.x,m.y]).collect() }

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

pub fn rank2_project(f: &Mat3) -> Mat3 {
    let ftf = mat3_mul(&mat3_transpose(f), f);
    let rows: Vec<Vec<f64>> = ftf.iter().map(|r| r.to_vec()).collect();
    let v = smallest_eigenvector_sym(&rows);
    let fv = mat3_vec(f, &[v[0],v[1],v[2]]);
    let mut out = *f;
    for i in 0..3 { for j in 0..3 { out[i][j] -= fv[i]*v[j]; } }
    out
}
fn normalizer(pts: &[[f64;2]]) -> Mat3 {
    let n = pts.len() as f64;
    let c = [pts.iter().map(|p|p[0]).sum::<f64>()/n,
             pts.iter().map(|p|p[1]).sum::<f64>()/n];
    let mean_dist = pts.iter()
        .map(|p| ((p[0]-c[0]).powi(2)+(p[1]-c[1]).powi(2)).sqrt()).sum::<f64>()/n;
    let s = if mean_dist>0.0 { std::f64::consts::SQRT_2/mean_dist } else { 1.0 };
    [[s,0.0,-s*c[0]],[0.0,s,-s*c[1]],[0.0,0.0,1.0]]
}
fn apply_norm(t: &Mat3, p: [f64;2]) -> [f64;2] {
    let v = mat3_vec(t,&[p[0],p[1],1.0]); [v[0]/v[2],v[1]/v[2]]
}
fn mat3_inverse(m: &Mat3) -> Option<Mat3> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det == 0.0 { return None; }
    let mut inv = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        let (r1,r2) = ((j+1)%3,(j+2)%3);
        let (c1,c2) = ((i+1)%3,(i+2)%3);
        inv[i][j] = (m[r1][c1]*m[r2][c2]-m[r1][c2]*m[r2][c1])/det;
    } }
    Some(inv)
}
/// Homography DLT (EstimateHomography2DFromCorrespondences stand-in).
pub fn estimate_homography(x1: &[[f64;2]], x2: &[[f64;2]]) -> Mat3 {
    let (t1,t2) = (normalizer(x1),normalizer(x2));
    let mut rows = Vec::new();
    for (a,b) in x1.iter().zip(x2) {
        let (a,b) = (apply_norm(&t1,*a),apply_norm(&t2,*b));
        rows.push(vec![0.0,0.0,0.0,-a[0],-a[1],-1.0,b[1]*a[0],b[1]*a[1],b[1]]);
        rows.push(vec![a[0],a[1],1.0,0.0,0.0,0.0,-b[0]*a[0],-b[0]*a[1],-b[0]]);
    }
    let h = null_vector(&rows,9);
    let h = [[h[0],h[1],h[2]],[h[3],h[4],h[5]],[h[6],h[7],h[8]]];
    match mat3_inverse(&t2) {
        Some(t2inv) => mat3_mul(&t2inv,&mat3_mul(&h,&t1)),
        None => h,
    }
}
/// Fundamental matrix, normalized eight-point
/// (EstimateFundamentalFromCorrespondences stand-in).
pub fn estimate_fundamental(x1: &[[f64;2]], x2: &[[f64;2]]) -> Mat3 {
    let (t1,t2) = (normalizer(x1),normalizer(x2));
    let mut rows = Vec::new();
    for (a,b) in x1.iter().zip(x2) {
        let (a,b) = (apply_norm(&t1,*a),apply_norm(&t2,*b));
        rows.push(vec![b[0]*a[0],b[0]*a[1],b[0],b[1]*a[0],b[1]*a[1],b[1],a[0],a[1],1.0]);
    }
    let f = null_vector(&rows,9);
    let f = rank2_project(&[[f[0],f[1],f[2]],[f[3],f[4],f[5]],[f[6],f[7],f[8]]]);
    mat3_mul(&mat3_transpose(&t2),&mat3_mul(&f,&t1))
}
pub fn symmetric_geometric_distance(h: &Mat3, x1: [f64;2], x2: [f64;2]) -> f64 {
    let fwd = mat3_vec(h,&[x1[0],x1[1],1.0]);
    let d1 = ((fwd[0]/fwd[2]-x2[0]).powi(2)+(fwd[1]/fwd[2]-x2[1]).powi(2)).sqrt();
    match mat3_inverse(h) {
        Some(hinv) => {
            let bwd = mat3_vec(&hinv,&[x2[0],x2[1],1.0]);
            let d2 = ((bwd[0]/bwd[2]-x1[0]).powi(2)+(bwd[1]/bwd[2]-x1[1]).powi(2)).sqrt();
            (d1*d1+d2*d2).sqrt()
        }
        None => d1,
    }
}
pub fn symmetric_epipolar_distance(f: &Mat3, x1: [f64;2], x2: [f64;2]) -> f64 {
    let fx1 = mat3_vec(f,&[x1[0],x1[1],1.0]);
    let ftx2 = mat3_vec(&mat3_transpose(f),&[x2[0],x2[1],1.0]);
    let num = (x2[0]*fx1[0]+x2[1]*fx1[1]+fx1[2]).abs();
    let d1 = num/(fx1[0]*fx1[0]+fx1[1]*fx1[1]).sqrt().max(1e-300);
    let d2 = num/(ftx2[0]*ftx2[0]+ftx2[1]*ftx2[1]).sqrt().max(1e-300);
    (d1*d1+d2*d2).sqrt()
}

#[derive(Clone, Copy, Debug)]
pub struct CameraIntrinsicsStandin {
    pub focal_length_x: f64, pub focal_length_y: f64,
    pub principal_point_x: f64, pub principal_point_y: f64,
}
impl CameraIntrinsicsStandin {
    pub fn normalized_to_image_space(&self, x: f64, y: f64) -> [f64;2] {
        [x*self.focal_length_x+self.principal_point_x,
         y*self.focal_length_y+self.principal_point_y]
    }
}
/// S * T with T translating by -principal point, S scaling by 1/focal.
pub fn intrinsics_normalization_matrix(intr: &CameraIntrinsicsStandin) -> Mat3 {
    let t: Mat3 = [[1.0,0.0,-intr.principal_point_x],
                   [0.0,1.0,-intr.principal_point_y],[0.0,0.0,1.0]];
    let s: Mat3 = [[1.0/intr.focal_length_x,0.0,0.0],
                   [0.0,1.0/intr.focal_length_y,0.0],[0.0,0.0,1.0]];
    mat3_mul(&s,&t)
}
/// GRIC score: sum min(e^2/sigma2, lambda3*(r-d)) + ln(r)*d*n
/// + ln(r*n)*k, with lambda3 = 2, sigma2 = 0.01 (upstream constants).
pub fn gric(e: &[f64], d: i32, k: i32, r: i32) -> f64 {
    let n = e.len();
    let lambda1 = (r as f64).ln();
    let lambda2 = (r as f64 * n as f64).ln();
    let lambda3 = 2.0;
    let sigma2 = 0.01;
    let mut score = 0.0;
    for &ei in e {
        score += (ei*ei/sigma2).min(lambda3*(r-d) as f64);
    }
    score += lambda1*d as f64*n as f64;
    score += lambda2*k as f64;
    score
}
/// Pseudo-inverse with clamped eigenvalues (upstream helper): invert
/// eigenvalues > epsilon, zero the last `num_to_clamp`. Implemented for
/// symmetric matrices via Jacobi eigendecomposition.
pub fn pseudo_inverse_with_clamped_eigenvalues(matrix: &[Vec<f64>],
                                               num_to_clamp: usize) -> Vec<Vec<f64>> {
    let n = matrix.len();
    // Jacobi eigen decomposition (vectors as columns of v).
    let mut a = matrix.to_vec();
    let mut v = vec![vec![0.0;n];n];
    for i in 0..n { v[i][i]=1.0; }
    for _ in 0..100 {
        let mut off = 0.0;
        for i in 0..n { for j in i+1..n { off += a[i][j]*a[i][j]; } }
        if off < 1e-30 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta = 0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
            let (s,c) = (theta.sin(),theta.cos());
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
    let eps = f64::EPSILON;
    let mut d = vec![0.0;n];
    for i in 0..n {
        d[i] = if a[i][i] > eps { 1.0/a[i][i] } else { 0.0 };
    }
    for i in n.saturating_sub(num_to_clamp)..n { d[i] = 0.0; }
    // V * D * V^T (symmetric case; upstream V * D * V^-1).
    let mut out = vec![vec![0.0;n];n];
    for i in 0..n { for j in 0..n {
        out[i][j] = (0..n).map(|k| v[i][k]*d[k]*v[j][k]).sum();
    } }
    out
}
pub fn filter_zero_weight_markers(tracks: &Tracks) -> Tracks {
    let mut filtered = Tracks::new();
    for m in tracks.all_markers() {
        if m.weight != 0.0 {
            filtered.insert(m.image,m.track,m.x,m.y,m.weight);
        }
    }
    filtered
}
fn paired(markers: &[Marker], image1: i32, image2: i32)
    -> (Vec<[f64;2]>, Vec<[f64;2]>) {
    let mut track_ids: Vec<i32> = markers.iter().map(|m|m.track).collect();
    track_ids.sort_unstable(); track_ids.dedup();
    let (mut x1, mut x2) = (Vec::new(),Vec::new());
    for t in track_ids {
        let a = markers.iter().find(|m| m.image==image1 && m.track==t);
        let b = markers.iter().find(|m| m.image==image2 && m.track==t);
        if let (Some(a),Some(b)) = (a,b) { x1.push([a.x,a.y]); x2.push([b.x,b.y]); }
    }
    (x1,x2)
}
/// Variance proxy: triangulate with P1=[I|0], P2 from F; Sc follows
/// upstream form (I+A)/(3I)^2 * trace(Sigma_P), A=12, with trace
/// approximated by summed inverse parallax. Also returns the
/// successful-intersect ratio.
fn reconstruction_variance(f: &Mat3, x1: &[[f64;2]], x2: &[[f64;2]])
    -> (f64, f64) {
    // Epipole e2 = left null vector of F; P2 = [[e2]x F | e2].
    let fft = mat3_mul(f,&mat3_transpose(f));
    let rows: Vec<Vec<f64>> = fft.iter().map(|r| r.to_vec()).collect();
    let e = smallest_eigenvector_sym(&rows);
    let skew: Mat3 = [[0.0,-e[2],e[1]],[e[2],0.0,-e[0]],[-e[1],e[0],0.0]];
    let m = mat3_mul(&skew,f);
    let p1: Mat34 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
    let p2: Mat34 = [[m[0][0],m[0][1],m[0][2],e[0]],
                     [m[1][0],m[1][1],m[1][2],e[1]],
                     [m[2][0],m[2][1],m[2][2],e[2]]];
    let (mut success, mut trace) = (0usize, 0.0f64);
    for (a,b) in x1.iter().zip(x2) {
        let mut rows = Vec::new();
        for (p,cam) in [(a,&p1),(b,&p2)] {
            rows.push((0..4).map(|j| p[0]*cam[2][j]-cam[0][j]).collect::<Vec<_>>());
            rows.push((0..4).map(|j| p[1]*cam[2][j]-cam[1][j]).collect::<Vec<_>>());
        }
        let x = null_vector(&rows,4);
        if x[3] != 0.0 {
            let depth2 = p2[2][0]*x[0]+p2[2][1]*x[1]+p2[2][2]*x[2]+p2[2][3]*x[3];
            if x[2]/x[3] > 0.0 && depth2/x[3] > 0.0 { success += 1; }
            let parallax = ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt();
            trace += 1.0/(parallax*parallax).max(1e-12);
        }
    }
    let i = x1.len() as f64;
    let a = 12.0;
    let sc = (i+a)/(3.0*i).powi(2)*trace;
    (sc, success as f64/x1.len().max(1) as f64)
}
pub fn select_keyframes_based_on_gric_and_variance(
    tracks: &Tracks, intrinsics: &CameraIntrinsicsStandin,
    keyframes: &mut Vec<i32>) {
    let filtered = filter_zero_weight_markers(tracks);
    let max_image = filtered.max_image();
    let mut next_keyframe = 1;
    const T_MIN: f64 = 0.8;
    const T_MAX: f64 = 1.0;
    let n_mat = intrinsics_normalization_matrix(intrinsics);
    let n_inv = match mat3_inverse(&n_mat) { Some(m) => m, None => return };
    let mut sc_best = f64::MAX;
    let mut success_factor_best = 0.0f64;
    while next_keyframe != -1 {
        let current_keyframe = next_keyframe;
        let mut sc_best_candidate = f64::MAX;
        next_keyframe = -1;
        for candidate in current_keyframe+1..=max_image {
            let all_markers = filtered.markers_in_both_images(current_keyframe,candidate);
            let tracked = filtered.markers_for_tracks_in_both_images(current_keyframe,candidate);
            let (x1,x2) = paired(&tracked,current_keyframe,candidate);
            if x1.len() < 8 || x2.len() < 8 { continue; }
            let rc = tracked.len() as f64/all_markers.len().max(1) as f64;
            if rc < T_MIN || rc > T_MAX { continue; }
            let h = estimate_homography(&x1,&x2);
            let h = mat3_mul(&n_inv,&mat3_mul(&h,&n_mat));
            let f = estimate_fundamental(&x1,&x2);
            let f = mat3_mul(&n_inv,&mat3_mul(&f,&n_mat));
            let mut h_e = Vec::new();
            let mut f_e = Vec::new();
            for i in 0..x1.len() {
                let cx1 = intrinsics.normalized_to_image_space(x1[i][0],x1[i][1]);
                let cx2 = intrinsics.normalized_to_image_space(x2[i][0],x2[i][1]);
                h_e.push(symmetric_geometric_distance(&h,cx1,cx2));
                f_e.push(symmetric_epipolar_distance(&f,cx1,cx2));
            }
            if gric(&h_e,2,8,4) <= gric(&f_e,3,7,4) { continue; }
            let f_normal = mat3_mul(&n_mat,&mat3_mul(&f,&n_inv));
            let (sc, success_factor) = reconstruction_variance(&f_normal,&x1,&x2);
            if success_factor < success_factor_best { continue; }
            success_factor_best = success_factor;
            if sc > sc_best_candidate { continue; }
            sc_best_candidate = sc;
            next_keyframe = candidate;
        }
        if next_keyframe == -1 {
            next_keyframe = current_keyframe + 10;
            if next_keyframe >= max_image { break; }
        } else if sc_best > sc_best_candidate {
            keyframes.clear();
            keyframes.push(current_keyframe);
            keyframes.push(next_keyframe);
            sc_best = sc_best_candidate;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gric_constants() {
        // e=0: score = ln(4)*2*1 + ln(4)*8 for H parameters.
        let s = gric(&[0.0],2,8,4);
        assert!((s - (4.0f64.ln()*2.0 + 4.0f64.ln()*8.0)).abs() < 1e-12);
        // Large error is capped at lambda3*(r-d) = 4 for H.
        let capped = gric(&[100.0],2,8,4);
        assert!((capped - s - 4.0).abs() < 1e-12);
    }
    #[test]
    fn synthetic_neighbor_frames_no_keyframes() {
        // Upstream SyntheticNeighborFrame: 15x15 grid shifted by (10,10)px,
        // focal 900, pp (640,540) -> homography explains it, no keyframes.
        let intr = CameraIntrinsicsStandin { focal_length_x:900.0,
            focal_length_y:900.0, principal_point_x:640.0, principal_point_y:540.0 };
        let mut tracks = Tracks::new();
        for x in 0..15 { for y in 0..15 {
            let (cx,cy) = (10.0+x as f64*40.0, 10.0+y as f64*40.0);
            tracks.insert(1,y*15+x,(cx-640.0)/900.0,(cy-540.0)/900.0,1.0);
            tracks.insert(2,y*15+x,(cx+10.0-640.0)/900.0,(cy+10.0-540.0)/900.0,1.0);
        } }
        let mut keyframes = Vec::new();
        select_keyframes_based_on_gric_and_variance(&tracks,&intr,&mut keyframes);
        assert!(keyframes.is_empty());
    }
}
