//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3 { pub x:f64, pub y:f64, pub z:f64 }
impl Vec3 {
    pub fn new(x:f64,y:f64,z:f64)->Self{ Self{x,y,z} }
    pub fn axis(self,i:usize)->f64{ [self.x,self.y,self.z][i] }
    pub fn min(self,o:Self)->Self{ Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z)) }
    pub fn max(self,o:Self)->Self{ Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z)) }
    pub fn add(self,o:Self)->Self{ Self::new(self.x+o.x,self.y+o.y,self.z+o.z) }
    pub fn sub(self,o:Self)->Self{ Self::new(self.x-o.x,self.y-o.y,self.z-o.z) }
    pub fn scale(self,s:f64)->Self{ Self::new(self.x*s,self.y*s,self.z*s) }
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Aabb { pub min:Vec3, pub max:Vec3 }
impl Aabb {
    pub fn new(min:Vec3,max:Vec3)->Self{ Self{min:min.min(max),max:min.max(max)} }
    pub fn overlaps(self,o:Self)->bool{
        self.min.x<=o.max.x&&o.min.x<=self.max.x&&self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z }
    pub fn contains(self,o:Self)->bool{ self.min.x<=o.min.x&&self.min.y<=o.min.y&&self.min.z<=o.min.z&&self.max.x>=o.max.x&&self.max.y>=o.max.y&&self.max.z>=o.max.z }
    pub fn merged(self,o:Self)->Self{ Self{min:self.min.min(o.min),max:self.max.max(o.max)} }
    pub fn volume(self)->f64{ let d=self.max.sub(self.min); (d.x.max(0.0))*(d.y.max(0.0))*(d.z.max(0.0)) }
    pub fn surface_area(self)->f64{ let d=self.max.sub(self.min); 2.0*(d.x*d.y+d.y*d.z+d.z*d.x).max(0.0) }
    pub fn expanded(self,margin:f64)->Self{ Self{min:self.min.sub(Vec3::new(margin,margin,margin)),max:self.max.add(Vec3::new(margin,margin,margin))} }
    pub fn center(self)->Vec3{ self.min.add(self.max).scale(0.5) }
    /// Slab ray test; returns entry fraction in [0,1] along from->to.
    pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<f64>{
        let dir=to.sub(from); let mut tmin=0.0f64; let mut tmax=1.0f64;
        for i in 0..3 { let (o,d,lo,hi)=(from.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
            if d.abs()<1e-12 { if o<lo||o>hi {return None;} }
            else { let mut t1=(lo-o)/d; let mut t2=(hi-o)/d; if t1>t2 {std::mem::swap(&mut t1,&mut t2);}
                   tmin=tmin.max(t1); tmax=tmax.min(t2); if tmin>tmax {return None;} } }
        Some(tmin)
    }
}

/// Public sweep-and-prune broadphases: 16-bit and 32-bit quantized.
/// (Implementation in btAxisSweep3Internal.h upstream.)
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AxisSweepKind { BtAxisSweep3, Bt32BitAxisSweep3 }
impl AxisSweepKind {
    pub fn quantization_bits(self)->u32{ match self { Self::BtAxisSweep3=>16, Self::Bt32BitAxisSweep3=>32 } }
    pub fn max_quantized(self)->u64{ (1u64<<self.quantization_bits())-1 }
}
#[derive(Clone,Copy,Debug)] pub struct BtAxisSweep3 { pub world_min:Vec3, pub world_max:Vec3,
    pub max_handles:usize, pub kind:AxisSweepKind }
impl BtAxisSweep3 {
    pub fn new(world_min:Vec3,world_max:Vec3,max_handles:usize)->Self{
        Self{world_min,world_max,max_handles,kind:AxisSweepKind::BtAxisSweep3} }
    pub fn new_32bit(world_min:Vec3,world_max:Vec3,max_handles:usize)->Self{
        Self{world_min,world_max,max_handles,kind:AxisSweepKind::Bt32BitAxisSweep3} }
    pub fn quantization(&self)->Vec3{ let span=self.world_max.sub(self.world_min);
        let m=self.kind.max_quantized() as f64;
        Vec3::new(m/span.x.max(1e-9),m/span.y.max(1e-9),m/span.z.max(1e-9)) }
}
pub type Bt32BitAxisSweep3 = BtAxisSweep3;
#[cfg(test)] mod tests { use super::*;
 #[test] fn kinds(){ let b=BtAxisSweep3::new_32bit(Vec3::default(),Vec3::new(100.0,100.0,100.0),10);
   assert_eq!(b.kind.quantization_bits(),32); assert!(b.quantization().x>1e7); } }
