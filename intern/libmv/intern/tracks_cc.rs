//! C-API tracks implementation: insert/replace observations.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/tracks.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/tracks.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Observation{pub image:i32,pub track:i32,pub x:f64,pub y:f64,pub weight:f64}
#[derive(Default,Debug)] pub struct LibmvTracks{pub observations:Vec<Observation>}
impl LibmvTracks{
 pub fn new()->Self{Self::default()}
 pub fn insert(&mut self,image:i32,track:i32,x:f64,y:f64,weight:f64){
  let obs=Observation{image,track,x,y,weight};
  if let Some(s)=self.observations.iter_mut()
    .find(|o|o.image==image&&o.track==track){*s=obs;}
  else{self.observations.push(obs);}}
 pub fn get(&self,image:i32,track:i32)->Option<Observation>{
  self.observations.iter().find(|o|o.image==image&&o.track==track).copied()}
 pub fn num_tracks(&self)->usize{
  let mut ids:Vec<i32>=self.observations.iter().map(|o|o.track).collect();
  ids.sort_unstable();ids.dedup();ids.len()}
 pub fn destroy(self){}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn insert_replaces(){let mut t=LibmvTracks::new();
  t.insert(0,1,10.0,20.0,1.0);t.insert(0,1,11.0,21.0,0.5);t.insert(1,1,12.0,22.0,1.0);
  assert_eq!(t.observations.len(),2);assert_eq!(t.get(0,1).unwrap().x,11.0);
  assert_eq!(t.num_tracks(),1);t.destroy();}}
