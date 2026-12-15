//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btCollisionAlgorithm.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 75;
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

#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtDispatcherInfo { pub time_step:f64, pub step_count:i32,
    pub dispatch_func:u32, pub time_of_impact:f64, pub use_continuous:bool, pub enable_sat_convex:bool,
    pub enable_spu:bool, pub use_epa:bool, pub allowed_ccd_penetration:f64, pub use_convex_concave_double_sided:bool }
impl Default for BtDispatcherInfo { fn default()->Self{ Self{time_step:1.0/60.0,step_count:0,dispatch_func:1,
    time_of_impact:1.0,use_continuous:true,enable_sat_convex:false,enable_spu:true,use_epa:true,
    allowed_ccd_penetration:0.04,use_convex_concave_double_sided:false} } }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BtCollisionAlgorithmConstructionInfo {
    pub dispatcher_id:u64, pub manifold_id:u64 }
/// Narrowphase algorithm interface (processCollision / calculateTimeOfImpact
/// / getAllContactManifolds upstream).
pub trait BtCollisionAlgorithm {
    fn process_collision(&mut self,body0:u64,body1:u64,info:&BtDispatcherInfo,result:&mut dyn ManifoldResult);
    fn calculate_time_of_impact(&mut self,_body0:u64,_body1:u64,_info:&BtDispatcherInfo,_result:&mut dyn ManifoldResult)->f64{ 1.0 }
    fn get_all_contact_manifolds(&self)->Vec<u64>{ Vec::new() }
}
pub trait ManifoldResult {
    fn add_contact_point(&mut self,normal:Vec3,point:Vec3,depth:f64);
    fn refresh_contact_points(&mut self);
}
#[derive(Clone,Debug,Default)] pub struct ContactCollector { pub contacts:Vec<(Vec3,Vec3,f64)> }
impl ManifoldResult for ContactCollector {
    fn add_contact_point(&mut self,n:Vec3,p:Vec3,d:f64){ self.contacts.push((n,p,d)); }
    fn refresh_contact_points(&mut self){ self.contacts.retain(|c|c.2<=0.0); }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn info(){ let i=BtDispatcherInfo::default(); assert!(i.use_continuous);
   let mut c=ContactCollector::default(); c.add_contact_point(Vec3::new(0.0,1.0,0.0),Vec3::default(),-0.1);
   assert_eq!(c.contacts.len(),1); } }
