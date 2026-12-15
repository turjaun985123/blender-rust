//! Rust conversion of upstream Blender file `intern/cycles/util/types_normal.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_normal.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
/// Octahedral-encoded unit normal in two 16-bit components.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct PackedNormal{pub x:u16,pub y:u16}
impl PackedNormal{
 pub fn encode(input:Float3)->Self{
  const MU:u32=(1<<16)-1; const HMU:f32=MU as f32/2.0;
  let inv_l1=1.0/(input.x.abs()+input.y.abs()+input.z.abs()+1e-6);
  let mut vx=input.x*inv_l1; let mut vy=input.y*inv_l1;
  if input.z<0.0{
   let wrapx=(1.0-vy.abs())*vx.signum();
   let wrapy=(1.0-vx.abs())*vy.signum();
   vx=wrapx; vy=wrapy;}
  let dx=(vx*HMU+(HMU+0.5)).clamp(0.0,MU as f32) as u32;
  let dy=(vy*HMU+(HMU+0.5)).clamp(0.0,MU as f32) as u32;
  Self{x:dx as u16,y:dy as u16}}
 pub fn decode(self)->Float3{
  const MU:u32=(1<<16)-1; const INV_HMU:f32=2.0/MU as f32;
  let nx=self.x as f32*INV_HMU-1.0;
  let ny=self.y as f32*INV_HMU-1.0;
  let nz=1.0-nx.abs()-ny.abs();
  let t=(-nz).max(0.0);
  let (mut ox,mut oy)=(nx,ny);
  ox+=if nx>=0.0{-t}else{t};
  oy+=if ny>=0.0{-t}else{t};
  let inv_len=1.0/(ox*ox+oy*oy+nz*nz).sqrt();
  Float3{x:ox*inv_len,y:oy*inv_len,z:nz*inv_len}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 for n in [Float3{x:0.0,y:0.0,z:1.0},Float3{x:0.0,y:0.0,z:-1.0},Float3{x:1.0,y:0.0,z:0.0}]{
  let d=PackedNormal::encode(n).decode();
  assert!((d.x-n.x).abs()<0.01&&(d.y-n.y).abs()<0.01&&(d.z-n.z).abs()<0.01);}}}
