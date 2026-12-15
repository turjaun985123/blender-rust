//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvtBroadphase.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvtBroadphase.h";
pub const ORIGINAL_LINES: u32 = 146;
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

/// Proxy in the dynamic AABB tree broadphase; `stage` tracks which set
/// (dynamic/static) and the stale/moved bookkeeping upstream.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtDbvtProxy {
    pub aabb:Aabb, pub client_object:u64, pub group:i32, pub mask:i32,
    pub unique_id:i32, pub stage:i32, pub leaf_id:i32 }
impl BtDbvtProxy {
    pub fn new(aabb:Aabb,client:u64,group:i32,mask:i32,uid:i32)->Self{
        Self{aabb,client_object:client,group,mask,unique_id:uid,stage:0,leaf_id:-1} }
}
pub const STAGE_DYNAMIC: i32 = 0;
pub const STAGE_STATIC: i32 = 1;
/// Declaration surface of btDbvtBroadphase (two Dbvt sets: dynamic and
/// static; deferred pair creation via stage lists upstream).
pub trait DbvtBroadphaseInterface {
    fn create_proxy(&mut self,min:Vec3,max:Vec3,shape_type:i32,user_ptr:u64,group:i32,mask:i32)->i32;
    fn destroy_proxy(&mut self,proxy_id:i32);
    fn set_aabb(&mut self,proxy_id:i32,min:Vec3,max:Vec3);
    fn set_aabb_force_update(&mut self,proxy_id:i32,min:Vec3,max:Vec3);
    fn get_aabb(&self,proxy_id:i32)->Option<Aabb>;
    fn ray_test(&self,from:Vec3,to:Vec3)->Vec<i32>;
    fn aabb_test(&self,min:Vec3,max:Vec3)->Vec<i32>;
    fn calculate_overlapping_pairs(&mut self);
    fn reset_pool(&mut self);
    fn optimize(&mut self);
    fn set_deferred_collide(&mut self,deferred:bool);
    fn get_deferred_collide(&self)->bool;
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn proxy(){ let p=BtDbvtProxy::new(Aabb::new(Vec3::default(),Vec3::new(1.0,1.0,1.0)),7,1,-1,3);
   assert_eq!(p.unique_id,3); assert_eq!(p.stage,STAGE_DYNAMIC); } }
