//! Freestyle scene graph: SceneHash implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/SceneHash.cpp";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";


pub const MOD_ADLER: u32 = 65521;
#[derive(Clone, Debug, Default, PartialEq)] pub struct SceneHash{sum:u32}
impl SceneHash{pub fn new()->Self{Self{sum:0}} pub fn sum(&self)->u32{self.sum}
 pub fn to_string_hex(&self)->String{format!("{:x}",self.sum)}
 pub fn adler32(&mut self,data:&[u8]){let mut s1=self.sum&0xffff; let mut s2=(self.sum>>16)&0xffff; for &b in data{s1=(s1+b as u32)%MOD_ADLER; s2=(s1+s2)%MOD_ADLER;} self.sum=s1|(s2<<16);}
 pub fn visit_node_view_layer(&mut self,resolution_x:i32,resolution_y:i32,resolution_percentage:i32,flags:i32,crease_angle:f32,sphere_radius:f32,dkr_epsilon:f32){
   for v in [resolution_x,resolution_y,resolution_percentage,flags]{self.adler32(&v.to_ne_bytes());}
   for v in [crease_angle,sphere_radius,dkr_epsilon]{self.adler32(&v.to_ne_bytes());}}
 pub fn visit_node_camera(&mut self,projection:&[f64;16]){for v in projection{self.adler32(&v.to_ne_bytes());}}
 pub fn visit_indexed_face_set(&mut self,vertices:&[f32]){for v in vertices{self.adler32(&v.to_ne_bytes());}}
}
impl std::fmt::Display for SceneHash{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}",self.to_string_hex())}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut a=SceneHash::new(); a.visit_indexed_face_set(&[1.0,2.0]); let mut b=SceneHash::new(); b.visit_indexed_face_set(&[1.0,3.0]); assert_ne!(a.sum(),b.sum()); let mut c=SceneHash::new(); c.visit_node_camera(&[0.0;16]); assert_ne!(c.sum(),0); }
}
