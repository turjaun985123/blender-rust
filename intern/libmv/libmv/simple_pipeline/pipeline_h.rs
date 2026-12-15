//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/pipeline.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Complete-reconstruction pipeline declarations (implemented in
//! pipeline_cc.rs). Needs an initial reconstruction: minimum two
//! cameras, or minimum five 3D points.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/pipeline.h";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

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

pub trait ProgressUpdateCallback { fn invoke(&mut self, progress: f64, message: &str); }
impl<F: FnMut(f64, &str)> ProgressUpdateCallback for F {
    fn invoke(&mut self, progress: f64, message: &str) { self(progress, message) }
}
/// Stand-in intrinsics: normalized <-> image space mapping.
#[derive(Clone, Copy, Debug)]
pub struct CameraIntrinsicsStandin {
    pub focal_length_x: f64, pub focal_length_y: f64,
    pub principal_point_x: f64, pub principal_point_y: f64,
}
impl CameraIntrinsicsStandin {
    pub fn apply_intrinsics(&self, x: f64, y: f64) -> Vec2 {
        [x*self.focal_length_x + self.principal_point_x,
         y*self.focal_length_y + self.principal_point_y]
    }
    pub fn invert_intrinsics(&self, x: f64, y: f64) -> Vec2 {
        [(x-self.principal_point_x)/self.focal_length_x,
         (y-self.principal_point_y)/self.focal_length_y]
    }
}
pub const MIN_CAMERAS_TO_COMPLETE: usize = 2;
pub const MIN_POINTS_TO_COMPLETE: usize = 5;
pub type EuclideanCompleteReconstructionFn =
    fn(&Tracks, &mut EuclideanReconstruction, Option<&mut dyn ProgressUpdateCallback>);
pub type ProjectiveCompleteReconstructionFn =
    fn(&Tracks, &mut ProjectiveReconstruction);
pub type EuclideanReprojectionErrorFn =
    fn(&Tracks, &EuclideanReconstruction, &CameraIntrinsicsStandin) -> f64;
pub type ProjectiveReprojectionErrorFn =
    fn(&Tracks, &ProjectiveReconstruction, &CameraIntrinsicsStandin) -> f64;
pub type InvertIntrinsicsForTracksFn =
    fn(&Tracks, &CameraIntrinsicsStandin, &mut Tracks);
