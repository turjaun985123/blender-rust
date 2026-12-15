//! Freestyle scene graph: NodeCamera implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeCamera.cpp";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";


pub type Vec3r = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox { pub min: Vec3r, pub max: Vec3r }
impl Default for BBox { fn default() -> Self { Self { min: [f64::INFINITY;3], max: [f64::NEG_INFINITY;3] } } }
impl BBox {
    pub fn new(min: Vec3r, max: Vec3r) -> Self { Self { min, max } }
    pub fn is_empty(&self) -> bool { (0..3).any(|i| self.min[i] > self.max[i]) }
    pub fn add_point(&mut self, p: Vec3r) { for i in 0..3 { self.min[i]=self.min[i].min(p[i]); self.max[i]=self.max[i].max(p[i]); } }
    pub fn add_box(&mut self, o: &BBox) { if !o.is_empty() { self.add_point(o.min); self.add_point(o.max); } }
    pub fn center(&self) -> Vec3r { std::array::from_fn(|i| (self.min[i]+self.max[i])*0.5) }
    pub fn size(&self) -> Vec3r { std::array::from_fn(|i| (self.max[i]-self.min[i]).max(0.0)) }
}
pub fn bbox_of(points: &[Vec3r]) -> BBox { let mut b=BBox::default(); for p in points { b.add_point(*p); } b }

pub trait SceneVisitor { fn visit(&mut self, kind: &str) { let _ = kind; } }
#[derive(Default)] pub struct RecordingVisitor { pub visited: Vec<String> }
impl SceneVisitor for RecordingVisitor { fn visit(&mut self, kind: &str) { self.visited.push(kind.to_string()); } }

pub type Mat4 = [[f64;4];4];
pub fn identity()->Mat4{let mut m=[[0.0;4];4]; for i in 0..4{m[i][i]=1.0;} m}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, #[default] Generic }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeCamera { pub camera_type: CameraType, pub model_view: Mat4, pub projection: Mat4, pub bbox: BBox }
impl Default for NodeCamera { fn default()->Self{Self{camera_type:CameraType::Generic,model_view:identity(),projection:identity(),bbox:BBox::default()}} }
impl NodeCamera {
    pub fn new(camera_type:CameraType)->Self{Self{camera_type,..Default::default()}}
    pub fn set_model_view_matrix(&mut self,m:Mat4){self.model_view=m;}
    pub fn set_projection_matrix(&mut self,m:Mat4){self.projection=m;}
    pub fn model_view_matrix(&self)->Mat4{self.model_view} pub fn projection_matrix(&self)->Mat4{self.projection}
    pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeCamera");}
    pub fn project(&self,p:Vec3r)->[f64;4]{ let v=[p[0],p[1],p[2],1.0]; let mv=mul_vec(&self.model_view,v); mul_vec(&self.projection,mv) }
}
pub fn mul_vec(m:&Mat4,v:[f64;4])->[f64;4]{std::array::from_fn(|i|(0..4).map(|j|m[i][j]*v[j]).sum())}
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodeOrthographicCamera { pub base: NodeCamera, pub left:f64,pub right:f64,pub bottom:f64,pub top:f64,pub near:f64,pub far:f64 }
impl NodeOrthographicCamera { pub fn new(left:f64,right:f64,bottom:f64,top:f64,near:f64,far:f64)->Self{let mut s=Self{base:NodeCamera::new(CameraType::Orthographic),left,right,bottom,top,near,far}; s.update_projection(); s}
    pub fn update_projection(&mut self){let mut m=identity(); m[0][0]=2.0/(self.right-self.left); m[1][1]=2.0/(self.top-self.bottom); m[2][2]=-2.0/(self.far-self.near); m[0][3]=-(self.right+self.left)/(self.right-self.left); m[1][3]=-(self.top+self.bottom)/(self.top-self.bottom); m[2][3]=-(self.far+self.near)/(self.far-self.near); self.base.projection=m;} }
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodePerspectiveCamera { pub base: NodeCamera, pub fov_y:f64,pub aspect:f64,pub near:f64,pub far:f64 }
impl NodePerspectiveCamera { pub fn new(fov_y:f64,aspect:f64,near:f64,far:f64)->Self{let mut s=Self{base:NodeCamera::new(CameraType::Perspective),fov_y,aspect,near,far}; s.update_projection(); s}
    pub fn update_projection(&mut self){let f=1.0/(self.fov_y*0.5).tan(); let mut m=[[0.0;4];4]; m[0][0]=f/self.aspect; m[1][1]=f; m[2][2]=(self.far+self.near)/(self.near-self.far); m[2][3]=2.0*self.far*self.near/(self.near-self.far); m[3][2]=-1.0; self.base.projection=m;} }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let o=NodeOrthographicCamera::new(-1.0,1.0,-1.0,1.0,0.1,100.0); assert_eq!(o.base.projection[0][0],1.0); let p=NodePerspectiveCamera::new(1.0,1.0,0.1,100.0); assert_eq!(p.base.camera_type,CameraType::Perspective); let mut v=RecordingVisitor::default(); p.base.accept(&mut v); assert_eq!(v.visited.len(),1); }
}
