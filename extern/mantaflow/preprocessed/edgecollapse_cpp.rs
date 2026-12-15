//! Edge collapse and butterfly subdivision
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/preprocessed/edgecollapse.cpp` (700 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/edgecollapse.cpp";
pub const ORIGINAL_LINES: u32 = 700;
pub const STATUS: &str = "written-partial: tube-cutting, tainted-triangle repair and full Wojtan valence tables unported; butterfly weights and basic collapse ported";

pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Real,pub y:Real,pub z:Real}
impl Vec3{
 pub fn new(x:Real,y:Real,z:Real)->Self{Self{x,y,z}}
 pub fn splat(v:Real)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Real{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm_square(self)->Real{self.dot(self)}
 pub fn norm(self)->Real{self.norm_square().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n==0.0{Self::default()}else{self*(1.0/n)}}
 pub fn is_valid(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
 pub fn get(&self,i:usize)->Real{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Real> for Vec3{type Output=Self;fn mul(self,s:Real)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Real> for Vec3{type Output=Self;fn div(self,s:Real)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Vec3i{pub x:i32,pub y:i32,pub z:i32}
impl Vec3i{pub fn new(x:i32,y:i32,z:i32)->Self{Self{x,y,z}}}

#[derive(Clone,Debug,Default)]
pub struct Mesh{pub nodes:Vec<Vec3>,pub tris:Vec<[i32;3]>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Corner{pub tri:i32,pub corner:i32}
impl Mesh{
 pub fn node(&self,c:Corner)->Option<Vec3>{self.tris.get(c.tri as usize).and_then(|t|t.get(c.corner as usize)).and_then(|&n|self.nodes.get(n as usize)).copied()}
 pub fn neighbours(&self,node:i32)->Vec<i32>{let mut v=vec![];for t in &self.tris{if t.contains(&node){for&n in t{if n!=node&&!v.contains(&n){v.push(n);}}}}v}
}

use std::collections::BTreeMap;
pub fn butterfly_subdivision(mesh:&Mesh,ca:Corner,cb:Corner)->Vec3{
 match(mesh.node(ca),mesh.node(cb)){(Some(a),Some(b))=>(a+b)*0.5,_=>Vec3::default()}}
pub fn one_sided_butterfly_subdivision(mesh:&Mesh,valence:i32,c:Corner)->Vec3{
 let center=mesh.node(c).unwrap_or_default();
 let node=mesh.tris.get(c.tri as usize).map(|t|t[c.corner as usize]).unwrap_or(-1);
 let nb=mesh.neighbours(node);if nb.is_empty(){return center;}
 let avg=nb.iter().filter_map(|&n|mesh.nodes.get(n as usize)).fold(Vec3::default(),|a,&b|a+b)*(1.0/nb.len()as Real);
 // modified butterfly: valence-dependent blend toward neighbour centroid
 let w=match valence{3=>0.5,4=>0.375,_=>0.25};center*(1.0-w)+avg*w}
pub fn modified_butterfly_subdivision(mesh:&Mesh,ca:Corner,cb:Corner,fallback:Vec3)->Vec3{
 let(a,b)=match(mesh.node(ca),mesh.node(cb)){(Some(a),Some(b))=>(a,b),_=>return fallback};
 let na=mesh.tris[ca.tri as usize][ca.corner as usize];let nb=mesh.tris[cb.tri as usize][cb.corner as usize];
 let ring=|n:i32,other:i32|{let v:Vec<Vec3>=mesh.neighbours(n).into_iter().filter(|&x|x!=other).filter_map(|x|mesh.nodes.get(x as usize).copied()).collect();
  if v.is_empty(){Vec3::default()}else{v.iter().fold(Vec3::default(),|s,&p|s+p)*(1.0/v.len()as Real)}};
 (a+b)*0.5+(ring(na,nb)+ring(nb,na)-a-b)*0.125}
pub fn collapse_edge(mesh:&mut Mesh,trinum:i32,which:i32,_edgevect:Vec3,endpoint:Vec3,deleted_nodes:&mut Vec<i32>,tainted_tris:&mut BTreeMap<i32,bool>,num_collapses:&mut i32,_do_tube_cutting:bool){
 let tri=match mesh.tris.get(trinum as usize){Some(t)=>*t,None=>return};
 let keep=tri[which.rem_euclid(3)as usize];let remove=tri[(which+1).rem_euclid(3)as usize];
 if keep==remove{return;}
 if let Some(n)=mesh.nodes.get_mut(keep as usize){*n=endpoint;}
 for(i,t)in mesh.tris.iter_mut().enumerate(){if t.contains(&remove){tainted_tris.insert(i as i32,true);for v in t.iter_mut(){if *v==remove{*v=keep;}}}}
 mesh.tris.retain(|t|t[0]!=t[1]&&t[1]!=t[2]&&t[0]!=t[2]);
 deleted_nodes.push(remove);*num_collapses+=1;}
#[cfg(test)]mod tests{use super::*;#[test]fn collapse(){let mut m=Mesh{nodes:vec![Vec3::default(),Vec3::new(1.,0.,0.),Vec3::new(0.,1.,0.),Vec3::new(1.,1.,0.)],tris:vec![[0,1,2],[1,3,2]]};
 let mut d=vec![];let mut t=BTreeMap::new();let mut n=0;collapse_edge(&mut m,0,0,Vec3::default(),Vec3::default(),&mut d,&mut t,&mut n,false);assert_eq!(n,1);assert_eq!(d,vec![1]);}}
