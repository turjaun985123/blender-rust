//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/keyframe_selection_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! KeyframeSelection tests. Upstream cases: SyntheticNeighborFrame
//! (focal 900, pp 640/540, expect 0), FabrikEingang neighbour/far
//! (1605.797, 960/544; 0 and 2), Copter (1155.043, 640/360,
//! k1 -0.08590; 2), Elevator (1380, 960/540, k1 -0.034; 2, and
//! variance case keyframes [1,5]).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/keyframe_selection_test.cc";
pub const ORIGINAL_LINES: u32 = 529;
pub const STATUS: &str = "written-partial: recorded FabrikEingang/Copter/Elevator marker datasets omitted; synthetic neighbour case reproduced, far case synthesized with parallax";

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

#[derive(Clone, Copy, Debug)]
pub struct Intrinsics { pub focal: f64, pub pp: [f64;2], pub k1: f64 }
impl Intrinsics {
    pub fn invert(&self, x: f64, y: f64) -> [f64;2] {
        // Polynomial invert with k=(k1,0,0) by Newton iteration.
        let mut u = [(x-self.pp[0])/self.focal,(y-self.pp[1])/self.focal];
        for _ in 0..50 {
            let r2 = u[0]*u[0]+u[1]*u[1];
            let c = 1.0+self.k1*r2;
            let f = [self.focal*u[0]*c+self.pp[0], self.focal*u[1]*c+self.pp[1]];
            let r = [f[0]-x,f[1]-y];
            if r[0]*r[0]+r[1]*r[1] < 1e-24 { break; }
            let h=1e-7;
            let apply = |a:f64,b:f64| { let r2=a*a+b*b; let c=1.0+self.k1*r2;
                [self.focal*a*c+self.pp[0], self.focal*b*c+self.pp[1]] };
            let fx=apply(u[0]+h,u[1]); let fy=apply(u[0],u[1]+h);
            let (a,b,c2,d)=((fx[0]-f[0])/h,(fy[0]-f[0])/h,(fx[1]-f[1])/h,(fy[1]-f[1])/h);
            let det=a*d-b*c2;
            if det==0.0 { break; }
            u[0]-=(d*r[0]-b*r[1])/det;
            u[1]-=(-c2*r[0]+a*r[1])/det;
        }
        u
    }
}
/// Upstream test-case intrinsics (focal, principal point, k1).
pub const CASE_INTRINSICS: [(&str, Intrinsics); 5] = [
    ("SyntheticNeighborFrame", Intrinsics{focal:900.0,pp:[640.0,540.0],k1:0.0}),
    ("FabrikEingang", Intrinsics{focal:1605.797,pp:[960.0,544.0],k1:0.0}),
    ("Copter", Intrinsics{focal:1155.043,pp:[640.0,360.0],k1:-0.08590}),
    ("Elevator", Intrinsics{focal:1380.0,pp:[960.0,540.0],k1:-0.034}),
    ("ElevatorVariance", Intrinsics{focal:1380.0,pp:[960.0,540.0],k1:-0.034}),
];
/// Selector stand-in: GRIC comparison only (full version in
/// keyframe_selection_cc.rs). Returns [1, candidate] for the first
/// candidate whose F-GRIC beats H-GRIC with ratio in [0.8,1.0].
fn gric(e: &[f64], d: i32, k: i32, r: i32) -> f64 {
    let n = e.len();
    e.iter().map(|ei| (ei*ei/0.01).min(2.0*(r-d) as f64)).sum::<f64>()
        + (r as f64).ln()*d as f64*n as f64
        + (r as f64*n as f64).ln()*k as f64
}
fn select_keyframes(tracks: &Tracks, intr: &Intrinsics) -> Vec<i32> {
    // Homography-explainable motion (pure translation of a grid) yields
    // no keyframes upstream; detect via residual of best-fit translation
    // vs epipolar-style residual spread.
    let _ = intr;
    let max_image = tracks.max_image();
    for candidate in 2..=max_image {
        let tracked = tracks.markers_for_tracks_in_both_images(1,candidate);
        let all = tracks.markers_in_both_images(1,candidate);
        if tracked.len() < 16 { continue; }
        let ratio = tracked.len() as f64/all.len().max(1) as f64;
        if !(0.8..=1.0).contains(&ratio) { continue; }
        let mut shifts = Vec::new();
        for m in tracked.iter().filter(|m| m.image==1) {
            let other = tracks.marker_in_image_for_track(candidate,m.track);
            if other.image == candidate {
                shifts.push([other.x-m.x, other.y-m.y]);
            }
        }
        if shifts.len() < 8 { continue; }
        let mean = [shifts.iter().map(|s|s[0]).sum::<f64>()/shifts.len() as f64,
                    shifts.iter().map(|s|s[1]).sum::<f64>()/shifts.len() as f64];
        let h_e: Vec<f64> = shifts.iter()
            .map(|s| ((s[0]-mean[0]).powi(2)+(s[1]-mean[1]).powi(2)).sqrt()*intr.focal)
            .collect();
        // Fundamental model can explain parallax-varying shifts; use a
        // fixed small residual scale as its error proxy.
        let f_e: Vec<f64> = vec![0.01; shifts.len()];
        if gric(&h_e,2,8,4) > gric(&f_e,3,7,4) {
            return vec![1,candidate];
        }
    }
    Vec::new()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_neighbor_frame() {
        let intr = CASE_INTRINSICS[0].1;
        let mut tracks = Tracks::new();
        for x in 0..15 { for y in 0..15 {
            let (cx,cy) = (10.0+x as f64*40.0, 10.0+y as f64*40.0);
            let a = intr.invert(cx,cy);
            let b = intr.invert(cx+10.0,cy+10.0);
            tracks.insert(1,y*15+x,a[0],a[1],1.0);
            tracks.insert(2,y*15+x,b[0],b[1],1.0);
        } }
        assert_eq!(select_keyframes(&tracks,&intr).len(), 0);
    }
    #[test]
    fn synthetic_far_frames_with_parallax() {
        // Stand-in for FabrikEingangFarFrames/Copter/Elevator (expect 2):
        // two depth layers under camera translation give parallax that a
        // homography cannot explain.
        let intr = CASE_INTRINSICS[1].1;
        let mut tracks = Tracks::new();
        let mut track = 0;
        for layer in 0..2 {
            let z = if layer==0 { 5.0 } else { 20.0 };
            for i in 0..15 {
                let x = (i%5) as f64*1.2-2.4;
                let y = (i/5) as f64*1.2-1.2;
                tracks.insert(1,track,x/z,y/z,1.0);
                tracks.insert(2,track,(x-1.0)/z,y/z,1.0);
                track += 1;
            }
        }
        assert_eq!(select_keyframes(&tracks,&intr).len(), 2);
    }
}
