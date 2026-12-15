//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMaterial.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMaterial.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btMaterial: per-triangle friction/restitution for multimaterial meshes.
#[derive(Clone,Copy,Debug)] pub struct BtMaterial{pub friction:f32,pub restitution:f32}
impl Default for BtMaterial{fn default()->Self{Self{friction:0.5,restitution:0.0}}}
impl BtMaterial{
 pub fn new(friction:f32,restitution:f32)->Self{Self{friction:friction.max(0.0),restitution:restitution.clamp(0.0,1.0)}}
 pub fn friction(&self)->f32{self.friction}
 pub fn restitution(&self)->f32{self.restitution}
 pub fn set_friction(&mut self,f:f32){self.friction=f.max(0.0);}
 pub fn set_restitution(&mut self,r:f32){self.restitution=r.clamp(0.0,1.0);}
 /// Combined contact parameters against another material (product friction, max restitution: Bullet defaults).
 pub fn combined(&self,other:&BtMaterial)->BtMaterial{
  BtMaterial{friction:self.friction*other.friction,restitution:self.restitution.max(other.restitution)}}
 pub fn is_default(&self)->bool{(self.friction-0.5).abs()<1e-9&&self.restitution.abs()<1e-9}
}
#[cfg(test)] mod tests{use super::*;#[test] fn combine(){let a=BtMaterial::new(0.5,0.2);let b=BtMaterial::new(0.4,0.9);let c=a.combined(&b);assert!((c.friction-0.2).abs()<1e-6&&c.restitution==0.9);}}
