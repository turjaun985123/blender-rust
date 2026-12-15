//! Freestyle scene graph: Rep header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/Rep.h";
pub const ORIGINAL_LINES: u32 = 170;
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

#[derive(Clone, Debug, Default, PartialEq)] pub struct Rep{pub id:u64,pub name:String,pub library_path:String,pub material:Option<FrsMaterial>,pub bbox:BBox}
impl Rep{pub fn new()->Self{Self::default()} pub fn id(&self)->u64{self.id} pub fn set_id(&mut self,id:u64){self.id=id;}
 pub fn name(&self)->&str{&self.name} pub fn set_name(&mut self,n:&str){self.name=n.to_string();}
 pub fn library_path(&self)->&str{&self.library_path} pub fn set_library_path(&mut self,p:&str){self.library_path=p.to_string();}
 pub fn material(&self)->Option<FrsMaterial>{self.material} pub fn set_material(&mut self,m:Option<FrsMaterial>){self.material=m;}
 pub fn bbox(&self)->BBox{self.bbox} pub fn set_bbox(&mut self,b:BBox){self.bbox=b;}
 pub fn compute_bbox(&mut self){} pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("Rep");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut r=Rep::new(); assert_eq!(r.id(),0); r.set_name("cube"); r.set_material(Some(FrsMaterial::default())); assert_eq!(r.name(),"cube"); assert!(r.material().is_some()); }
}
