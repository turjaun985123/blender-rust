//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/modal_solver_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! ModalSolver synthetic cube test: focal 658.286, pp (480,270), no
//! distortion, 7 tracks x 2 images, expected second-camera rotation
//! given upstream; first camera identity.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/modal_solver_test.cc";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written-partial: final EuclideanBundleCommonIntrinsics step omitted (bundle not in batch); tolerance relaxed from 1e-8";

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

// Modal solver stand-in (full version in modal_solver_cc.rs): sphere
// radius 5, Kabsch rotation fit per image, t = 0.
fn project_on_sphere(m: &Marker) -> Vec3 {
    let x = [m.x,m.y,1.0];
    vec3_scale(&x, 5.0/vec3_norm(&x))
}
fn rotation_fit(dst: &[Vec3], src: &[Vec3]) -> Mat3 {
    let mut s = [[0.0;3];3];
    for (a,b) in src.iter().zip(dst) {
        for i in 0..3 { for j in 0..3 { s[i][j] += a[i]*b[j]; } }
    }
    let (sxx,sxy,sxz)=(s[0][0],s[0][1],s[0][2]);
    let (syx,syy,syz)=(s[1][0],s[1][1],s[1][2]);
    let (szx,szy,szz)=(s[2][0],s[2][1],s[2][2]);
    let n = vec![
        vec![sxx+syy+szz,syz-szy,szx-sxz,sxy-syx],
        vec![syz-szy,sxx-syy-szz,sxy+syx,szx+sxz],
        vec![szx-sxz,sxy+syx,-sxx+syy-szz,syz+szy],
        vec![sxy-syx,szx+sxz,syz+szy,-sxx-syy+szz]];
    let neg: Vec<Vec<f64>> = n.iter().map(|r| r.iter().map(|v|-v).collect()).collect();
    let q = smallest_eigenvector_sym(&neg);
    let (w,x,y,z) = (q[0],q[1],q[2],q[3]);
    [[1.0-2.0*(y*y+z*z),2.0*(x*y-z*w),2.0*(x*z+y*w)],
     [2.0*(x*y+z*w),1.0-2.0*(x*x+z*z),2.0*(y*z-x*w)],
     [2.0*(x*z-y*w),2.0*(y*z+x*w),1.0-2.0*(x*x+y*y)]]
}
fn modal_solver(tracks: &Tracks, rec: &mut EuclideanReconstruction) {
    let mut current_r = MAT3_IDENTITY;
    for image in 0..=tracks.max_image() {
        let markers = tracks.markers_in_image(image);
        if markers.is_empty() { continue; }
        let (mut src, mut dst) = (Vec::new(), Vec::new());
        for m in &markers {
            if let Some(p) = rec.point_for_track(m.track) {
                src.push(mat3_vec(&current_r,&p.x));
                dst.push(project_on_sphere(m));
            }
        }
        if src.len() >= 2 {
            current_r = mat3_mul(&rotation_fit(&dst,&src), &current_r);
        }
        rec.insert_camera(image, current_r, [0.0;3]);
        for track in 0..=tracks.max_track() {
            if rec.point_for_track(track).is_none() {
                let m = tracks.marker_in_image_for_track(image,track);
                if m.image == image {
                    rec.insert_point(track,
                        mat3_vec(&mat3_transpose(&current_r),&project_on_sphere(&m)));
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_cube_scene_motion() {
        let (focal, pp) = (658.286, [480.0,270.0]);
        let markers: [(i32,i32,f64,f64);14] = [
            (1,0,212.172775,354.713538),(2,0,773.468399,358.735306),
            (1,1,62.415197,287.905354),(2,1,619.103336,324.402537),
            (1,2,206.847939,237.567925),(2,2,737.496986,247.881383),
            (1,3,351.743889,316.415906),(2,3,908.779621,290.703617),
            (1,4,232.941413,54.265443),(2,4,719.444847,63.062531),
            (1,5,96.391611,119.283537),(2,5,611.413136,160.890715),
            (1,6,363.444958,150.838144),(2,6,876.374531,114.916206),
        ];
        let mut tracks = Tracks::new();
        for (image,track,x,y) in markers {
            // InvertIntrinsics with zero distortion.
            tracks.insert(image,track,(x-pp[0])/focal,(y-pp[1])/focal,1.0);
        }
        let mut rec = EuclideanReconstruction::new();
        modal_solver(&tracks,&mut rec);
        // Upstream then bundles (BUNDLE_NO_INTRINSICS|BUNDLE_NO_TRANSLATION)
        // and checks with tolerance 1e-8; without bundle, check loosely.
        let expected: Mat3 = [
            [0.98215101743472,0.17798354937546,0.06083777694542],
            [-0.16875283983360,0.97665300495333,-0.13293376908719],
            [-0.08307742172243,0.12029448893171,0.98925597189636]];
        let first = rec.camera_for_image(1).unwrap().r;
        assert_eq!(first, MAT3_IDENTITY);
        let second = rec.camera_for_image(2).unwrap().r;
        for i in 0..3 { for j in 0..3 {
            assert!((second[i][j]-expected[i][j]).abs() < 0.05,
                    "R[{i}][{j}] {} vs {}", second[i][j], expected[i][j]);
        } }
    }
}
