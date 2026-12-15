//! Freestyle stroke: Chain implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Chain.cpp";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewEdge{pub id:u64,pub points:Vec<(f32,f32)>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Curve{pub points:Vec<(f32,f32)>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Chain{pub view_edges:Vec<ViewEdge>,pub orientations:Vec<bool>,pub points:Vec<(f32,f32)>,pub splitting_id:Option<(u32,u32)>}
impl Chain{pub fn new()->Self{Self::default()} pub fn get_exact_type_name(&self)->&'static str{"Chain"}
 pub fn set_splitting_id(&mut self,id:Option<(u32,u32)>){self.splitting_id=id;} pub fn get_splitting_id(&self)->Option<(u32,u32)>{self.splitting_id}
 fn oriented_points(edge:&ViewEdge,orientation:bool)->Vec<(f32,f32)>{if orientation{edge.points.clone()}else{edge.points.iter().rev().copied().collect()}}
 pub fn push_viewedge_back(&mut self,edge:ViewEdge,orientation:bool){let pts=Self::oriented_points(&edge,orientation);for p in pts{if self.points.last()!=Some(&p){self.points.push(p);}}self.view_edges.push(edge);self.orientations.push(orientation);}
 pub fn push_viewedge_front(&mut self,edge:ViewEdge,orientation:bool){let pts=Self::oriented_points(&edge,orientation);let mut new=pts;for p in &self.points{if new.last()!=Some(p){new.push(*p);}}self.points=new;self.view_edges.insert(0,edge);self.orientations.insert(0,orientation);}
 pub fn length(&self)->f32{self.points.windows(2).map(|w|((w[1].0-w[0].0).powi(2)+(w[1].1-w[0].1).powi(2)).sqrt()).sum()}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut c=Chain::new(); c.push_viewedge_back(ViewEdge{id:2,points:vec![(1.0,0.0),(2.0,0.0)]},true); c.push_viewedge_front(ViewEdge{id:1,points:vec![(1.0,0.0),(0.0,0.0)]},false); assert_eq!(c.points,vec![(0.0,0.0),(1.0,0.0),(2.0,0.0)]); }
}
