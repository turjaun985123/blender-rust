//! Rust port of `extern/bullet2/src/BulletSoftBody/btSparseSDF.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSparseSDF.h";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial: GJK/EPA shape-distance cell fill (btGjkEpa2) omitted, distance supplied by caller closure; hash table, cell cache, trilinear evaluate with gradient normal, garbage collection and reference removal implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

use std::collections::HashMap;
/// Hsieh super-fast hash over bytes (algorithm as in upstream header).
pub fn hsieh_hash(data:&[u8])->u32{
 let get16=|i:usize|->u32{(data[i+1] as u32)<<8|(data[i] as u32)};
 let mut hash=data.len() as u32;let mut len=data.len()>>2;let mut at=0usize;
 while len>0{hash=hash.wrapping_add(get16(at));
  let tmp=(get16(at+2)<<11)^hash;hash=(hash<<16)^tmp;at+=4;
  hash=hash.wrapping_add(hash>>11);len-=1;}
 hash^=hash<<3;hash=hash.wrapping_add(hash>>5);hash^=hash<<4;
 hash=hash.wrapping_add(hash>>17);hash^=hash<<25;hash=hash.wrapping_add(hash>>6);hash}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IntFrac{pub base:i32,pub index:i32,pub frac:f64}
pub fn decompose(x:f64,cell_size:i32)->IntFrac{
 let i=x.floor() as i32;let f=x-i as f64;
 let b=i.div_euclid(cell_size);let idx=i.rem_euclid(cell_size);
 IntFrac{base:b,index:idx,frac:f}}
#[derive(Clone,Debug)]
pub struct Cell<const N:usize>{
 pub distances:Vec<f64>, // (N+1)^3 samples, x fastest
 pub coords:[i32;3],pub puid:i64,pub hash:u32,pub client:u64}
impl<const N:usize> Cell<N>{
 fn at(&self,i:usize,j:usize,k:usize)->f64{self.distances[(k*(N+1)+j)*(N+1)+i]}
 fn trilinear(&self,fx:f64,fy:f64,fz:f64)->f64{
  let lerp=|a:f64,b:f64,t:f64|a+(b-a)*t;
  let (i,j,k)=(fx.floor() as usize,fy.floor() as usize,fz.floor() as usize);
  let (i,j,k)=(i.min(N-1),j.min(N-1),k.min(N-1));
  let (tx,ty,tz)=(fx-i as f64,fy-j as f64,fz-k as f64);
  let c00=lerp(self.at(i,j,k),self.at(i+1,j,k),tx);
  let c10=lerp(self.at(i,j+1,k),self.at(i+1,j+1,k),tx);
  let c01=lerp(self.at(i,j,k+1),self.at(i+1,j,k+1),tx);
  let c11=lerp(self.at(i,j+1,k+1),self.at(i+1,j+1,k+1),tx);
  lerp(lerp(c00,c10,ty),lerp(c01,c11,ty),tz)}}
pub struct SparseSdf<const N:usize=3>{
 cells:HashMap<(u64,[i32;3]),Cell<N>>,
 pub voxel_size:f64,pub default_voxel_size:f64,pub puid:i64,
 pub clamp_cells:usize,pub probes:u64,pub queries:u64,hash_size:usize}
impl<const N:usize> Default for SparseSdf<N>{fn default()->Self{Self::new()}}
impl<const N:usize> SparseSdf<N>{
 pub fn new()->Self{let mut s=Self{cells:HashMap::new(),voxel_size:0.25,
  default_voxel_size:0.25,puid:0,clamp_cells:256*1024,probes:1,queries:1,
  hash_size:2383};s.initialize(2383,256*1024);s}
 pub fn initialize(&mut self,hash_size:usize,clamp_cells:usize){
  self.hash_size=hash_size.max(1);self.clamp_cells=clamp_cells;
  self.default_voxel_size=0.25;self.reset();}
 pub fn set_default_voxel_size(&mut self,sz:f64){self.default_voxel_size=sz;}
 pub fn reset(&mut self){self.cells.clear();self.voxel_size=self.default_voxel_size;
  self.puid=0;self.probes=1;self.queries=1;}
 pub fn cell_count(&self)->usize{self.cells.len()}
 pub fn hash(&self,c:[i32;3],client:u64)->u32{
  let mut buf=[0u8;20];for i in 0..3{buf[i*4..i*4+4].copy_from_slice(&c[i].to_le_bytes());}
  buf[12..20].copy_from_slice(&client.to_le_bytes());hsieh_hash(&buf)}
 pub fn garbage_collect(&mut self,lifetime:i64){
  let life=self.puid-lifetime;
  self.cells.retain(|_,cell|cell.puid>=life);
  self.queries=1;self.probes=1;self.puid+=1;}
 pub fn remove_references(&mut self,client:u64)->usize{
  let before=self.cells.len();
  self.cells.retain(|_,cell|cell.client!=client);before-self.cells.len()}
 /// Evaluate signed distance at `x` for shape `client`, building and
 /// caching the containing cell from `distance` on a miss. Returns
 /// (distance - margin, unit normal from the trilinear gradient).
 pub fn evaluate<F:Fn(Vec3)->f64>(&mut self,x:Vec3,client:u64,margin:f64,
   distance:F)->(f64,Vec3){
  self.queries+=1;
  if self.cells.len()>=self.clamp_cells{self.reset();}
  let scaled=x/self.voxel_size;
  let ix=decompose(scaled.x,N as i32);let iy=decompose(scaled.y,N as i32);
  let iz=decompose(scaled.z,N as i32);
  let coords=[ix.base,iy.base,iz.base];let key=(client,coords);
  self.probes+=1;
  if !self.cells.contains_key(&key){
   let hash=self.hash(coords,client);
   let mut distances=Vec::with_capacity((N+1).pow(3));
   for k in 0..=N{for j in 0..=N{for i in 0..=N{
    let sample=Vec3::new((coords[0]*(N as i32)+i as i32) as f64,
     (coords[1]*(N as i32)+j as i32) as f64,
     (coords[2]*(N as i32)+k as i32) as f64)*self.voxel_size;
    distances.push(distance(sample));}}}
   self.cells.insert(key,Cell{distances,coords,puid:self.puid,hash,client});}
  let cell=self.cells.get(&key).expect("cell just inserted");
  let (fx,fy,fz)=(ix.index as f64+ix.frac,iy.index as f64+iy.frac,iz.index as f64+iz.frac);
  let d=cell.trilinear(fx,fy,fz);
  let e=0.01;
  let grad=Vec3::new(
   cell.trilinear((fx+e).min(N as f64),fy,fz)-cell.trilinear((fx-e).max(0.0),fy,fz),
   cell.trilinear(fx,(fy+e).min(N as f64),fz)-cell.trilinear(fx,(fy-e).max(0.0),fz),
   cell.trilinear(fx,fy,(fz+e).min(N as f64))-cell.trilinear(fx,fy,(fz-e).max(0.0)));
  (d-margin,grad.normalized())}
 pub fn probes_per_query(&self)->f64{self.probes as f64/self.queries.max(1) as f64}
}
pub type BtSparseSdf3=SparseSdf<3>;
#[cfg(test)] mod tests{use super::*;
 #[test] fn hash_stable(){assert_eq!(hsieh_hash(b"bullet"),hsieh_hash(b"bullet"));
  assert_ne!(hsieh_hash(b"bullet"),hsieh_hash(b"bulleu"));}
 #[test] fn evaluate_sphere_and_cache(){let mut sdf=BtSparseSdf3::new();
  let dist=|p:Vec3|p.length()-1.0;
  let (d,n)=sdf.evaluate(Vec3::new(2.0,0.0,0.0),42,0.0,dist);
  assert!((d-1.0).abs()<0.05,"d={d}");assert!(n.x>0.9);
  assert_eq!(sdf.cell_count(),1);
  let _=sdf.evaluate(Vec3::new(2.0,0.0,0.0),42,0.0,dist);
  assert_eq!(sdf.cell_count(),1);
  assert_eq!(sdf.remove_references(42),1);assert_eq!(sdf.cell_count(),0);}
 #[test] fn decompose_negative(){let f=decompose(-0.5,3);
  assert_eq!(f.base,-1);assert_eq!(f.index,2);assert!((f.frac-0.5).abs()<1e-12);}
 #[test] fn gc_expires_old_cells(){let mut sdf=BtSparseSdf3::new();
  let _=sdf.evaluate(Vec3::ZERO,1,0.0,|p|p.length());
  sdf.puid=1000;sdf.garbage_collect(256);assert_eq!(sdf.cell_count(),0);}
}
