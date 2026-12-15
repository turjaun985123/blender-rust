//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/pipeline.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Complete reconstruction: alternate intersect (>=2 reconstructed
//! markers) and resect (>=5), final resect pass with final_pass=true,
//! progress "Completing solution %d%%" / "| Bundling...".
//! Reprojection error is mean weighted pixel error.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/pipeline.cc";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: bundle adjustment step omitted (bundle.cc not in batch); intersect/resect are DLT stand-ins";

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

pub trait ProgressUpdateCallback { fn invoke(&mut self, progress: f64, message: &str); }
impl<F: FnMut(f64,&str)> ProgressUpdateCallback for F {
    fn invoke(&mut self, progress: f64, message: &str) { self(progress, message) }
}
#[derive(Clone, Copy, Debug)]
pub struct CameraIntrinsicsStandin {
    pub focal_length_x: f64, pub focal_length_y: f64,
    pub principal_point_x: f64, pub principal_point_y: f64,
    pub k1: f64, pub k2: f64, pub k3: f64,
}
impl CameraIntrinsicsStandin {
    pub fn apply_intrinsics(&self, x: f64, y: f64) -> [f64;2] {
        let r2 = x*x+y*y;
        let c = 1.0 + self.k1*r2 + self.k2*r2*r2 + self.k3*r2*r2*r2;
        [self.focal_length_x*x*c + self.principal_point_x,
         self.focal_length_y*y*c + self.principal_point_y]
    }
    pub fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> [f64;2] {
        let mut u = [(image_x-self.principal_point_x)/self.focal_length_x,
                     (image_y-self.principal_point_y)/self.focal_length_y];
        for _ in 0..50 {
            let f = self.apply_intrinsics(u[0],u[1]);
            let r = [f[0]-image_x, f[1]-image_y];
            if r[0]*r[0]+r[1]*r[1] < 1e-24 { break; }
            let h = 1e-7;
            let fx = self.apply_intrinsics(u[0]+h,u[1]);
            let fy = self.apply_intrinsics(u[0],u[1]+h);
            let (a,b,c,d) = ((fx[0]-f[0])/h,(fy[0]-f[0])/h,(fx[1]-f[1])/h,(fy[1]-f[1])/h);
            let det = a*d-b*c;
            if det == 0.0 { break; }
            u[0] -= (d*r[0]-b*r[1])/det;
            u[1] -= (-c*r[0]+a*r[1])/det;
        }
        u
    }
}
fn log_progress(callback: &mut Option<&mut dyn ProgressUpdateCallback>,
                progress: f64, step: Option<&str>) {
    if let Some(cb) = callback.as_deref_mut() {
        let pct = (progress*100.0) as i32;
        match step {
            Some(s) => cb.invoke(progress, &format!("Completing solution {pct}% | {s}")),
            None => cb.invoke(progress, &format!("Completing solution {pct}%")),
        }
    }
}
// --- DLT stand-ins for intersect/resect (full versions in their files) ---
fn triangulate(cameras: &[Mat34], points: &[[f64;2]]) -> Vec4 {
    let mut rows = Vec::new();
    for (p,cam) in points.iter().zip(cameras) {
        rows.push((0..4).map(|j| p[0]*cam[2][j]-cam[0][j]).collect::<Vec<_>>());
        rows.push((0..4).map(|j| p[1]*cam[2][j]-cam[1][j]).collect::<Vec<_>>());
    }
    let x = null_vector(&rows,4);
    [x[0],x[1],x[2],x[3]]
}
fn resection_dlt(points2d: &[[f64;2]], points3d: &[Vec4]) -> Mat34 {
    let mut rows = Vec::new();
    for (p,x) in points2d.iter().zip(points3d) {
        let (mut r1, mut r2) = (vec![0.0;12], vec![0.0;12]);
        for j in 0..4 {
            r1[j]=-x[j]; r1[8+j]=p[0]*x[j];
            r2[4+j]=-x[j]; r2[8+j]=p[1]*x[j];
        }
        rows.push(r1); rows.push(r2);
    }
    let p = null_vector(&rows,12);
    [[p[0],p[1],p[2],p[3]],[p[4],p[5],p[6],p[7]],[p[8],p[9],p[10],p[11]]]
}
fn euclidean_intersect(markers: &[Marker], rec: &mut EuclideanReconstruction) -> bool {
    if markers.len() < 2 { return false; }
    let mut cameras = Vec::new();
    for m in markers {
        match rec.camera_for_image(m.image) {
            Some(c) => cameras.push([[c.r[0][0],c.r[0][1],c.r[0][2],c.t[0]],
                                     [c.r[1][0],c.r[1][1],c.r[1][2],c.t[1]],
                                     [c.r[2][0],c.r[2][1],c.r[2][2],c.t[2]]]),
            None => return false,
        }
    }
    let points: Vec<[f64;2]> = markers.iter().map(|m|[m.x,m.y]).collect();
    let xp = triangulate(&cameras,&points);
    if xp[3] == 0.0 { return false; }
    let x = [xp[0]/xp[3],xp[1]/xp[3],xp[2]/xp[3]];
    for m in markers {
        let c = rec.camera_for_image(m.image).unwrap();
        if vec3_add(&mat3_vec(&c.r,&x),&c.t)[2] < 0.0 { return false; }
    }
    rec.insert_point(markers[0].track, x);
    true
}
fn euclidean_resect(markers: &[Marker], rec: &mut EuclideanReconstruction,
                    _final_pass: bool) -> bool {
    if markers.len() < 5 { return false; }
    let points2d: Vec<[f64;2]> = markers.iter().map(|m|[m.x,m.y]).collect();
    let mut points3d = Vec::new();
    for m in markers {
        match rec.point_for_track(m.track) {
            Some(p) => points3d.push([p.x[0],p.x[1],p.x[2],1.0]),
            None => return false,
        }
    }
    let mut p = resection_dlt(&points2d,&points3d);
    let depth = p[2][0]*points3d[0][0]+p[2][1]*points3d[0][1]
              + p[2][2]*points3d[0][2]+p[2][3];
    if depth < 0.0 { for row in &mut p { for v in row { *v=-*v; } } }
    let scale = vec3_norm(&[p[2][0],p[2][1],p[2][2]]);
    if scale == 0.0 { return false; }
    let mut r: Mat3 = [[p[0][0]/scale,p[0][1]/scale,p[0][2]/scale],
                       [p[1][0]/scale,p[1][1]/scale,p[1][2]/scale],
                       [p[2][0]/scale,p[2][1]/scale,p[2][2]/scale]];
    for i in 0..3 {
        for j in 0..i {
            let d = vec3_dot(&r[i],&r[j]);
            r[i] = vec3_sub(&r[i],&vec3_scale(&r[j],d));
        }
        let n = vec3_norm(&r[i]);
        if n>0.0 { r[i] = vec3_scale(&r[i],1.0/n); }
    }
    r[2] = vec3_cross(&r[0],&r[1]);
    rec.insert_camera(markers[0].image, r,
                      [p[0][3]/scale,p[1][3]/scale,p[2][3]/scale]);
    true
}
fn projective_intersect(markers: &[Marker], rec: &mut ProjectiveReconstruction) -> bool {
    if markers.len() < 2 { return false; }
    let mut cameras = Vec::new();
    for m in markers {
        match rec.camera_for_image(m.image) {
            Some(c) => cameras.push(c.p),
            None => return false,
        }
    }
    let points: Vec<[f64;2]> = markers.iter().map(|m|[m.x,m.y]).collect();
    let xp = triangulate(&cameras,&points);
    if xp[3] == 0.0 { return false; }
    rec.insert_point(markers[0].track,
                     [xp[0]/xp[3],xp[1]/xp[3],xp[2]/xp[3],1.0]);
    true
}
fn projective_resect(markers: &[Marker], rec: &mut ProjectiveReconstruction,
                     _final_pass: bool) -> bool {
    if markers.len() < 5 { return false; }
    let points2d: Vec<[f64;2]> = markers.iter().map(|m|[m.x,m.y]).collect();
    let mut points3d = Vec::new();
    for m in markers {
        match rec.point_for_track(m.track) {
            Some(p) => points3d.push(p.x),
            None => return false,
        }
    }
    let mut p = resection_dlt(&points2d,&points3d);
    let depth = p[2].iter().zip(&points3d[0]).map(|(a,b)|a*b).sum::<f64>();
    if depth < 0.0 { for row in &mut p { for v in row { *v=-*v; } } }
    rec.insert_camera(markers[0].image, p);
    true
}
/// Generic completion loop (upstream InternalCompleteReconstruction).
/// Bundle adjustment after each productive round is omitted.
fn complete_euclidean(tracks: &Tracks, rec: &mut EuclideanReconstruction,
                      callback: &mut Option<&mut dyn ProgressUpdateCallback>) {
    let (max_track, max_image) = (tracks.max_track(), tracks.max_image());
    let (mut num_resects, mut num_intersects, mut tot_resects) = (-1i32,-1i32,0i32);
    while num_resects != 0 || num_intersects != 0 {
        num_intersects = 0;
        for track in 0..=max_track {
            if rec.point_for_track(track).is_some() { continue; }
            let markers: Vec<Marker> = tracks.markers_for_track(track).into_iter()
                .filter(|m| rec.camera_for_image(m.image).is_some()).collect();
            if markers.len() >= 2 {
                log_progress(callback, tot_resects as f64/max_image.max(1) as f64, None);
                if euclidean_intersect(&markers, rec) { num_intersects += 1; }
            }
        }
        if num_intersects > 0 {
            log_progress(callback, tot_resects as f64/max_image.max(1) as f64,
                         Some("Bundling..."));
            // EuclideanBundle omitted (not in batch).
        }
        num_resects = 0;
        for image in 0..=max_image {
            if rec.camera_for_image(image).is_some() { continue; }
            let markers: Vec<Marker> = tracks.markers_in_image(image).into_iter()
                .filter(|m| rec.point_for_track(m.track).is_some()).collect();
            if markers.len() >= 5 {
                log_progress(callback, tot_resects as f64/max_image.max(1) as f64, None);
                if euclidean_resect(&markers, rec, false) {
                    num_resects += 1; tot_resects += 1;
                }
            }
        }
        if num_resects > 0 {
            log_progress(callback, tot_resects as f64/max_image.max(1) as f64,
                         Some("Bundling..."));
        }
    }
    // Final pass.
    num_resects = 0;
    for image in 0..=max_image {
        if rec.camera_for_image(image).is_some() { continue; }
        let markers: Vec<Marker> = tracks.markers_in_image(image).into_iter()
            .filter(|m| rec.point_for_track(m.track).is_some()).collect();
        if markers.len() >= 5
            && euclidean_resect(&markers, rec, true) { num_resects += 1; }
    }
    if num_resects > 0 {
        log_progress(callback, tot_resects as f64/max_image.max(1) as f64,
                     Some("Bundling..."));
    }
}
fn complete_projective(tracks: &Tracks, rec: &mut ProjectiveReconstruction) {
    let (max_track, max_image) = (tracks.max_track(), tracks.max_image());
    let (mut num_resects, mut num_intersects) = (-1i32,-1i32);
    while num_resects != 0 || num_intersects != 0 {
        num_intersects = 0;
        for track in 0..=max_track {
            if rec.point_for_track(track).is_some() { continue; }
            let markers: Vec<Marker> = tracks.markers_for_track(track).into_iter()
                .filter(|m| rec.camera_for_image(m.image).is_some()).collect();
            if markers.len() >= 2 && projective_intersect(&markers, rec) {
                num_intersects += 1;
            }
        }
        num_resects = 0;
        for image in 0..=max_image {
            if rec.camera_for_image(image).is_some() { continue; }
            let markers: Vec<Marker> = tracks.markers_in_image(image).into_iter()
                .filter(|m| rec.point_for_track(m.track).is_some()).collect();
            if markers.len() >= 5 && projective_resect(&markers, rec, false) {
                num_resects += 1;
            }
        }
    }
    for image in 0..=max_image {
        if rec.camera_for_image(image).is_some() { continue; }
        let markers: Vec<Marker> = tracks.markers_in_image(image).into_iter()
            .filter(|m| rec.point_for_track(m.track).is_some()).collect();
        if markers.len() >= 5 { projective_resect(&markers, rec, true); }
    }
}
pub fn euclidean_complete_reconstruction(tracks: &Tracks,
    rec: &mut EuclideanReconstruction,
    mut callback: Option<&mut dyn ProgressUpdateCallback>) {
    complete_euclidean(tracks, rec, &mut callback);
}
pub fn projective_complete_reconstruction(tracks: &Tracks,
    rec: &mut ProjectiveReconstruction) {
    complete_projective(tracks, rec);
}
/// Mean weighted reprojection error in pixels; markers without camera,
/// point, or with weight 0 are skipped. Upstream divides by the
/// reprojected count unguarded (NaN if none); replicated via f64.
pub fn euclidean_reprojection_error(tracks: &Tracks,
    rec: &EuclideanReconstruction, intrinsics: &CameraIntrinsicsStandin) -> f64 {
    let (mut total, mut num) = (0.0f64, 0i32);
    for m in tracks.all_markers() {
        let (cam, point) = (rec.camera_for_image(m.image), rec.point_for_track(m.track));
        if cam.is_none() || point.is_none() || m.weight == 0.0 { continue; }
        let (cam, point) = (cam.unwrap(), point.unwrap());
        let v = vec3_add(&mat3_vec(&cam.r,&point.x),&cam.t);
        let reproj = intrinsics.apply_intrinsics(v[0]/v[2], v[1]/v[2]);
        let ex = (reproj[0]-m.x)*m.weight;
        let ey = (reproj[1]-m.y)*m.weight;
        total += (ex*ex+ey*ey).sqrt();
        num += 1;
    }
    total/num as f64
}
pub fn projective_reprojection_error(tracks: &Tracks,
    rec: &ProjectiveReconstruction, intrinsics: &CameraIntrinsicsStandin) -> f64 {
    let (mut total, mut num) = (0.0f64, 0i32);
    for m in tracks.all_markers() {
        let (cam, point) = (rec.camera_for_image(m.image), rec.point_for_track(m.track));
        if cam.is_none() || point.is_none() || m.weight == 0.0 { continue; }
        let (cam, point) = (cam.unwrap(), point.unwrap());
        let v = [cam.p[0].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>(),
                 cam.p[1].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>(),
                 cam.p[2].iter().zip(&point.x).map(|(a,b)|a*b).sum::<f64>()];
        let reproj = intrinsics.apply_intrinsics(v[0]/v[2], v[1]/v[2]);
        let ex = (reproj[0]-m.x)*m.weight;
        let ey = (reproj[1]-m.y)*m.weight;
        total += (ex*ex+ey*ey).sqrt();
        num += 1;
    }
    total/num as f64
}
pub fn invert_intrinsics_for_tracks(raw: &Tracks,
    intrinsics: &CameraIntrinsicsStandin, calibrated: &mut Tracks) {
    let markers: Vec<Marker> = raw.all_markers().into_iter().map(|mut m| {
        let n = intrinsics.invert_intrinsics(m.x, m.y);
        m.x = n[0]; m.y = n[1]; m
    }).collect();
    *calibrated = Tracks::from_markers(markers);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completes_from_two_cameras() {
        let mut tracks = Tracks::new();
        let r3 = rotation_from_euler_vector(&[0.0,0.05,0.0]);
        let t3 = [-1.0,0.1,0.0];
        for i in 0..10 {
            let x = [(i%5) as f64*0.4-0.8,(i/5) as f64*0.5-0.25,5.0+(i%3) as f64];
            tracks.insert(1,i,x[0]/x[2],x[1]/x[2],1.0);
            let v2 = vec3_add(&x,&[-0.5,0.0,0.0]);
            tracks.insert(2,i,v2[0]/v2[2],v2[1]/v2[2],1.0);
            let v3 = vec3_add(&mat3_vec(&r3,&x),&t3);
            tracks.insert(3,i,v3[0]/v3[2],v3[1]/v3[2],1.0);
        }
        let mut rec = EuclideanReconstruction::new();
        rec.insert_camera(1,MAT3_IDENTITY,[0.0;3]);
        rec.insert_camera(2,MAT3_IDENTITY,[-0.5,0.0,0.0]);
        euclidean_complete_reconstruction(&tracks,&mut rec,None);
        assert_eq!(rec.all_points().len(),10);
        assert!(rec.camera_for_image(3).is_some());
    }
}
