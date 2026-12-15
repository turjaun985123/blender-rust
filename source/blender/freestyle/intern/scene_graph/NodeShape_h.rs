//! Freestyle scene graph: NodeShape header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeShape.h";
pub const ORIGINAL_LINES: u32 = 80;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrsMaterial { pub line:[f32;4], pub diffuse:[f32;4], pub specular:[f32;4], pub ambient:[f32;4], pub emission:[f32;4], pub shininess:f32, pub priority:i32 }
impl Default for FrsMaterial { fn default()->Self{ Self{line:[0.0,0.0,0.0,1.0],diffuse:[0.8,0.8,0.8,1.0],specular:[0.0,0.0,0.0,1.0],ambient:[0.2,0.2,0.2,1.0],emission:[0.0,0.0,0.0,1.0],shininess:0.0,priority:0} } }

#[derive(Clone, Debug, Default, PartialEq)] pub struct Rep{pub id:u64,pub name:String,pub bbox:BBox}
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodeShape{pub shapes:Vec<Rep>,pub material:FrsMaterial,pub bbox:BBox}
impl NodeShape{pub fn new()->Self{Self::default()} pub fn add_shape(&mut self,r:Rep){self.bbox.add_box(&r.bbox); self.shapes.push(r);}
 pub fn shapes(&self)->&[Rep]{&self.shapes} pub fn material(&self)->FrsMaterial{self.material} pub fn set_material(&mut self,m:FrsMaterial){self.material=m;}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeShapeBefore"); v.visit("NodeShape"); v.visit("NodeShapeAfter");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut n=NodeShape::new(); n.add_shape(Rep{id:1,name:"s".into(),bbox:BBox::new([0.0;3],[1.0;3])}); assert_eq!(n.shapes().len(),1); assert_eq!(n.bbox.max,[1.0;3]); }
}
