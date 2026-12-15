//! Rust equivalent of `source/blender/editors/space_info/info_stats.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/info_stats.cc";

pub const ORIGINAL_LINES: u32 = 1130;

pub const STATUS: &str = "written-partial: depsgraph/mesh evaluation omitted; statistics aggregation and formatting modelled";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneStats {
pub objects: u64, pub selected_objects: u64, pub vertices: u64, pub edges: u64, pub faces: u64, pub triangles: u64, pub bones: u64, pub lamps: u64, pub memory_bytes: u64
}

impl SceneStats {

    pub fn add_object(&mut self, selected:bool, verts:u64, edges:u64, faces:u64, tris:u64){
self.objects+=1;
if selected{
self.selected_objects+=1;

}
self.vertices+=verts;
self.edges+=edges;
self.faces+=faces;
self.triangles+=tris;

}

    pub fn add(&mut self, other:&Self){
self.objects+=other.objects;
self.selected_objects+=other.selected_objects;
self.vertices+=other.vertices;
self.edges+=other.edges;
self.faces+=other.faces;
self.triangles+=other.triangles;
self.bones+=other.bones;
self.lamps+=other.lamps;
self.memory_bytes+=other.memory_bytes;

}

}

pub fn format_count(n:u64)->String{
let s=n.to_string();
let mut out=String::new();
for (i,c) in s.chars().enumerate(){
if i>0&&(s.len()-i)%3==0{
out.push(',');

}
out.push(c);

}
out
}

pub fn format_memory(bytes:u64)->String{
const U:&[&str]=&["B","KB","MB","GB","TB"];
let mut v=bytes as f64;
let mut i=0;
while v>=1024.0&&i<U.len()-1{
v/=1024.0;
i+=1;

}
if i==0{
format!("{} {}",bytes,U[i])
}
else{
format!("{:.2} {}",v,U[i])
}

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum StatsFormat {
Full, Compact, StatusBar
}

pub fn format_stats(s:&SceneStats,fmt:StatsFormat)->String{

    match fmt{
StatsFormat::Compact=>format!("{} objects | {} verts | {} tris",format_count(s.objects),format_count(s.vertices),format_count(s.triangles)),
    StatsFormat::StatusBar=>format!("Objects {}/{} Vertices {} Faces {} Triangles {}",format_count(s.selected_objects),format_count(s.objects),format_count(s.vertices),format_count(s.faces),format_count(s.triangles)),
    StatsFormat::Full=>format!("Objects: {}/{} selected\nVertices: {}\nEdges: {}\nFaces: {}\nTriangles: {}\nBones: {}\nLights: {}\nMemory: {}",format_count(s.selected_objects),format_count(s.objects),format_count(s.vertices),format_count(s.edges),format_count(s.faces),format_count(s.triangles),format_count(s.bones),format_count(s.lamps),format_memory(s.memory_bytes))
}

}

pub fn stats_rows(s:&SceneStats)->Vec<(&'static str,String)>{
vec![("Objects",format!("{}/{}",s.selected_objects,s.objects)),("Vertices",format_count(s.vertices)),("Edges",format_count(s.edges)),("Faces",format_count(s.faces)),("Triangles",format_count(s.triangles)),("Memory",format_memory(s.memory_bytes))]
}

pub fn is_dynamic_topology_sculpt(mode:&str,dyntopo:bool)->bool{
mode=="SCULPT"&&dyntopo
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn fmt(){
assert_eq!(format_count(1234567),"1,234,567");
assert_eq!(format_memory(1536),"1.50 KB");
let mut s=SceneStats::default();
s.add_object(true,8,12,6,12);
assert!(format_stats(&s,StatsFormat::Compact).contains("8 verts"));

}

}
