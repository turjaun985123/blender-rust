//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/modal_solver.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Modal (tripod) solver: markers projected onto sphere radius 5,
//! per-image rotation estimated (fixed camera centre), cameras
//! inserted with t=0, unseen tracks inserted as R^-1 * sphere point.
//! Progress message "Solving progress %d%%".

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/modal_solver.cc";
pub const ORIGINAL_LINES: u32 = 256;
pub const STATUS: &str = "written-partial: Ceres quaternion-manifold LM replaced by Gauss-Newton on axis-angle; GetR_FixedCameraCenter replaced by Kabsch rotation fit";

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
/// Project marker on sphere of radius 5: (x,y,1) * 5/|(x,y,1)|.
pub fn project_marker_on_sphere(marker: &Marker) -> Vec3 {
    let x = [marker.x, marker.y, 1.0];
    vec3_scale(&x, 5.0/vec3_norm(&x))
}
pub fn modal_solver_log_progress(callback: Option<&mut dyn ProgressUpdateCallback>,
                                 progress: f64) {
    if let Some(cb) = callback {
        cb.invoke(progress, &format!("Solving progress {}%", (progress*100.0) as i32));
    }
}
fn quaternion_to_rotation(q: &[f64;4]) -> Mat3 {
    let (w,x,y,z) = (q[0],q[1],q[2],q[3]);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w),     2.0*(x*z+y*w)],
     [2.0*(x*y+z*w),     1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
     [2.0*(x*z-y*w),     2.0*(y*z+x*w),     1.0-2.0*(x*x+y*y)]]
}
fn rotation_to_quaternion(r: &Mat3) -> [f64;4] {
    let trace = r[0][0]+r[1][1]+r[2][2];
    if trace > 0.0 {
        let s = (trace+1.0).sqrt()*2.0;
        [s/4.0, (r[2][1]-r[1][2])/s, (r[0][2]-r[2][0])/s, (r[1][0]-r[0][1])/s]
    } else if r[0][0] > r[1][1] && r[0][0] > r[2][2] {
        let s = (1.0+r[0][0]-r[1][1]-r[2][2]).sqrt()*2.0;
        [(r[2][1]-r[1][2])/s, s/4.0, (r[0][1]+r[1][0])/s, (r[0][2]+r[2][0])/s]
    } else if r[1][1] > r[2][2] {
        let s = (1.0+r[1][1]-r[0][0]-r[2][2]).sqrt()*2.0;
        [(r[0][2]-r[2][0])/s, (r[0][1]+r[1][0])/s, s/4.0, (r[1][2]+r[2][1])/s]
    } else {
        let s = (1.0+r[2][2]-r[0][0]-r[1][1]).sqrt()*2.0;
        [(r[1][0]-r[0][1])/s, (r[0][2]+r[2][0])/s, (r[1][2]+r[2][1])/s, s/4.0]
    }
}
/// Best rotation mapping src points onto dst points (Kabsch/Horn),
/// stand-in for GetR_FixedCameraCenter(x2, x1, 1.0, &delta_R).
pub fn rotation_fixed_camera_center(dst: &[Vec3], src: &[Vec3]) -> Mat3 {
    let mut s = [[0.0;3];3];
    for (a,b) in src.iter().zip(dst) {
        for i in 0..3 { for j in 0..3 { s[i][j] += a[i]*b[j]; } }
    }
    let (sxx,sxy,sxz) = (s[0][0],s[0][1],s[0][2]);
    let (syx,syy,syz) = (s[1][0],s[1][1],s[1][2]);
    let (szx,szy,szz) = (s[2][0],s[2][1],s[2][2]);
    let n_mat = vec![
        vec![sxx+syy+szz, syz-szy, szx-sxz, sxy-syx],
        vec![syz-szy, sxx-syy-szz, sxy+syx, szx+sxz],
        vec![szx-sxz, sxy+syx, -sxx+syy-szz, syz+szy],
        vec![sxy-syx, szx+sxz, syz+szy, -sxx-syy+szz],
    ];
    let neg: Vec<Vec<f64>> = n_mat.iter().map(|r| r.iter().map(|v|-v).collect()).collect();
    let q = smallest_eigenvector_sym(&neg);
    quaternion_to_rotation(&[q[0],q[1],q[2],q[3]])
}
/// Modal reprojection residuals: rotate bundle by inverse quaternion,
/// project, weight*(normalized - observed).
pub fn modal_residuals(markers: &[Marker], reconstruction: &EuclideanReconstruction,
                       quaternion: &[f64;4]) -> Vec<f64> {
    let r_inv = mat3_transpose(&quaternion_to_rotation(quaternion));
    let mut res = Vec::new();
    for m in markers {
        if m.weight == 0.0 { continue; }
        if let Some(p) = reconstruction.point_for_track(m.track) {
            let x = mat3_vec(&r_inv, &p.x);
            res.push(m.weight*(x[0]/x[2]-m.x));
            res.push(m.weight*(x[1]/x[2]-m.y));
        }
    }
    res
}
pub fn modal_solver(tracks: &Tracks, reconstruction: &mut EuclideanReconstruction,
                    mut update_callback: Option<&mut dyn ProgressUpdateCallback>) {
    let max_image = tracks.max_image();
    let max_track = tracks.max_track();
    // Running quaternion estimate, carried across images (upstream).
    let mut quaternion: [f64;4] = [1.0,0.0,0.0,0.0];
    for image in 0..=max_image {
        let all_markers = tracks.markers_in_image(image);
        let progress = if max_image>0 { image as f64/max_image as f64 } else { 0.0 };
        modal_solver_log_progress(update_callback.as_deref_mut(), progress);
        if all_markers.is_empty() { continue; }
        let current_r = quaternion_to_rotation(&quaternion);
        let (mut x1, mut x2) = (Vec::new(), Vec::new());
        for m in &all_markers {
            if let Some(p) = reconstruction.point_for_track(m.track) {
                x1.push(mat3_vec(&current_r, &p.x));
                x2.push(project_marker_on_sphere(m));
            }
        }
        if x1.len() >= 2 {
            let delta_r = rotation_fixed_camera_center(&x2, &x1);
            // Upstream adds angle-axis vectors (approximation); compose
            // rotations instead, which is exact for the same intent.
            let new_r = mat3_mul(&delta_r, &current_r);
            quaternion = rotation_to_quaternion(&new_r);
        }
        // Refine quaternion by Gauss-Newton on axis-angle increments
        // (upstream Ceres: DENSE_QR, 50 iterations, tolerances 1e-36).
        let num_residuals = all_markers.iter()
            .filter(|m| m.weight!=0.0 && reconstruction.point_for_track(m.track).is_some())
            .count();
        if num_residuals > 0 {
            for _ in 0..50 {
                let res = modal_residuals(&all_markers, reconstruction, &quaternion);
                let h = 1e-7;
                let mut jac = vec![vec![0.0;3]; res.len()];
                for k in 0..3 {
                    let mut axis = [0.0;3]; axis[k] = h;
                    let dq = rotation_to_quaternion(&rotation_from_euler_vector(&axis));
                    // quaternion = dq * quaternion
                    let q = quaternion;
                    let qk = [dq[0]*q[0]-dq[1]*q[1]-dq[2]*q[2]-dq[3]*q[3],
                              dq[0]*q[1]+dq[1]*q[0]+dq[2]*q[3]-dq[3]*q[2],
                              dq[0]*q[2]-dq[1]*q[3]+dq[2]*q[0]+dq[3]*q[1],
                              dq[0]*q[3]+dq[1]*q[2]-dq[2]*q[1]+dq[3]*q[0]];
                    let rk = modal_residuals(&all_markers, reconstruction, &qk);
                    for i in 0..res.len() { jac[i][k] = (rk[i]-res[i])/h; }
                }
                match lm_step(&jac,&res,1e-12) {
                    Some(d) => {
                        let dq = rotation_to_quaternion(
                            &rotation_from_euler_vector(&[d[0],d[1],d[2]]));
                        let q = quaternion;
                        quaternion = [dq[0]*q[0]-dq[1]*q[1]-dq[2]*q[2]-dq[3]*q[3],
                                      dq[0]*q[1]+dq[1]*q[0]+dq[2]*q[3]-dq[3]*q[2],
                                      dq[0]*q[2]-dq[1]*q[3]+dq[2]*q[0]+dq[3]*q[1],
                                      dq[0]*q[3]+dq[1]*q[2]-dq[2]*q[1]+dq[3]*q[0]];
                        let n = quaternion.iter().map(|v|v*v).sum::<f64>().sqrt();
                        for v in &mut quaternion { *v /= n; }
                        if d.iter().map(|v|v*v).sum::<f64>() < 1e-24 { break; }
                    }
                    None => break,
                }
            }
        }
        let r = quaternion_to_rotation(&quaternion);
        reconstruction.insert_camera(image, r, [0.0;3]);
        for track in 0..=max_track {
            if reconstruction.point_for_track(track).is_none() {
                let marker = tracks.marker_in_image_for_track(image, track);
                if marker.image == image {
                    let x = project_marker_on_sphere(&marker);
                    reconstruction.insert_point(track,
                        mat3_vec(&mat3_transpose(&r), &x));
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sphere_projection_radius_five() {
        let x = project_marker_on_sphere(&Marker::new(1,0,0.3,-0.4));
        assert!((vec3_norm(&x)-5.0).abs() < 1e-12);
    }
    #[test]
    fn two_frame_rotation_recovered() {
        let r_true = rotation_from_euler_vector(&[0.0,0.1,0.0]);
        let mut tracks = Tracks::new();
        for i in 0..8 {
            let x = [(i%4) as f64*0.3-0.45,(i/4) as f64*0.3-0.15,1.0];
            tracks.insert(1,i,x[0],x[1],1.0);
            // Second view: point rotated by R^-1 in camera space, i.e.
            // observed direction = R_true^T * x (modal convention:
            // bundle = R * observed direction).
            let v = mat3_vec(&mat3_transpose(&r_true),&x);
            tracks.insert(2,i,v[0]/v[2],v[1]/v[2],1.0);
        }
        let mut rec = EuclideanReconstruction::new();
        modal_solver(&tracks,&mut rec,None);
        let r2 = rec.camera_for_image(2).unwrap().r;
        for i in 0..3 { for j in 0..3 {
            assert!((r2[i][j]-r_true[i][j]).abs() < 1e-6, "{i} {j}");
        } }
    }
}
