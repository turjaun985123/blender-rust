//! Freestyle scene graph: NodeViewLayer header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeViewLayer.h";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: Blender DNA Scene/ViewLayer structs are stand-ins";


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

/// Stand-ins for Blender Scene / ViewLayer DNA data carried by the node.
#[derive(Clone, Debug, Default, PartialEq)] pub struct SceneData{pub resolution_x:i32,pub resolution_y:i32,pub resolution_percentage:i32}
#[derive(Clone, Debug, Default, PartialEq)] pub struct FreestyleConfig{pub flags:i32,pub crease_angle:f32,pub sphere_radius:f32,pub dkr_epsilon:f32}
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodeViewLayer{pub scene:SceneData,pub freestyle_config:FreestyleConfig,pub bbox:BBox}
impl NodeViewLayer{pub fn new(scene:SceneData,freestyle_config:FreestyleConfig)->Self{Self{scene,freestyle_config,bbox:BBox::default()}}
 pub fn scene(&self)->&SceneData{&self.scene} pub fn freestyle_config(&self)->&FreestyleConfig{&self.freestyle_config}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeViewLayer");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let n=NodeViewLayer::new(SceneData{resolution_x:1920,resolution_y:1080,resolution_percentage:100},FreestyleConfig::default()); assert_eq!(n.scene().resolution_x,1920); }
}
