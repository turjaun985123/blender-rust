//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseProxy.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseProxy.h";
pub const ORIGINAL_LINES: u32 = 248;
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

/// BroadphaseNativeTypes ordering: polyhedral < implicit convex < concave.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] #[repr(i32)] pub enum BroadphaseNativeTypes {
    Box=0, Triangle, Tetrahedral, ConvexTriangleMesh, ConvexHull, ConvexPointCloud, CustomPolyhedral,
    ImplicitConvexStart, Sphere, MultiSphere, Capsule, Cone, Convex, Cylinder, UniformScaling,
    MinkowskiSum, MinkowskiDifference, Box2d, Convex2d, CustomConvex,
    ConcaveStart, TriangleMesh, ScaledTriangleMesh, FastConcaveMesh, Terrain, Gimpact,
    MultimaterialTriangleMesh, Empty, StaticPlane, CustomConcave,
    ConcaveEnd, Compound, SoftBody, HfFluid, HfFluidBuoyantConvex, Invalid, MaxTypes }
pub mod collision_filter_groups {
    pub const DEFAULT_FILTER:i32=1; pub const STATIC_FILTER:i32=2; pub const KINEMATIC_FILTER:i32=4;
    pub const DEBRIS_FILTER:i32=8; pub const SENSOR_TRIGGER:i32=16; pub const CHARACTER_FILTER:i32=32;
    pub const ALL_FILTER:i32=-1;
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BtBroadphaseProxy {
    pub client_object:u64, pub collision_filter_group:i32, pub collision_filter_mask:i32,
    pub unique_id:i32, pub aabb_min:Vec3, pub aabb_max:Vec3, pub proxy_type:BroadphaseNativeTypes }
impl BtBroadphaseProxy {
    pub fn new(aabb_min:Vec3,aabb_max:Vec3,client_object:u64,group:i32,mask:i32)->Self{
        Self{client_object,collision_filter_group:group,collision_filter_mask:mask,unique_id:0,
             aabb_min,aabb_max,proxy_type:BroadphaseNativeTypes::Box} }
    pub fn get_uid(&self)->i32{ self.unique_id }
    pub fn aabb(&self)->Aabb{ Aabb::new(self.aabb_min,self.aabb_max) }
    pub fn is_polyhedral(t:BroadphaseNativeTypes)->bool{ (t as i32)<(BroadphaseNativeTypes::ImplicitConvexStart as i32) }
    pub fn is_convex(t:BroadphaseNativeTypes)->bool{ (t as i32)<(BroadphaseNativeTypes::ConcaveStart as i32) }
    pub fn is_concave(t:BroadphaseNativeTypes)->bool{ (t as i32)>(BroadphaseNativeTypes::ConcaveStart as i32)&&(t as i32)<(BroadphaseNativeTypes::ConcaveEnd as i32) }
    pub fn is_non_moving(t:BroadphaseNativeTypes)->bool{ Self::is_concave(t)&&t!=BroadphaseNativeTypes::Gimpact }
    pub fn is_compound(t:BroadphaseNativeTypes)->bool{ t==BroadphaseNativeTypes::Compound }
    pub fn is_soft_body(t:BroadphaseNativeTypes)->bool{ t==BroadphaseNativeTypes::SoftBody }
    pub fn is_infinite(t:BroadphaseNativeTypes)->bool{ t==BroadphaseNativeTypes::StaticPlane }
    pub fn is_convex_2d(t:BroadphaseNativeTypes)->bool{ matches!(t,BroadphaseNativeTypes::Box2d|BroadphaseNativeTypes::Convex2d) }
    /// Pair filtering: each proxy's group must be in the other's mask.
    pub fn needs_collision(&self,o:&Self)->bool{
        (self.collision_filter_group&o.collision_filter_mask)!=0&&(o.collision_filter_group&self.collision_filter_mask)!=0 }
}
/// Pair of overlapping proxies, kept sorted by unique id.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct BtBroadphasePair { pub proxy0:i32, pub proxy1:i32, pub algorithm:u64 }
impl BtBroadphasePair {
    pub fn new(a:i32,b:i32)->Self{ if a<b {Self{proxy0:a,proxy1:b,algorithm:0}} else {Self{proxy0:b,proxy1:a,algorithm:0}} }
}
/// btBroadphasePairSortPredicate: descending uid order for pair-cache sort.
pub fn pair_sort_before(a:&BtBroadphasePair,b:&BtBroadphasePair)->bool{
    a.proxy0>b.proxy0||(a.proxy0==b.proxy0&&a.proxy1>b.proxy1) }
#[cfg(test)] mod tests { use super::*;
 #[test] fn types(){ use BroadphaseNativeTypes::*;
   assert!(BtBroadphaseProxy::is_polyhedral(Box)); assert!(BtBroadphaseProxy::is_convex(Sphere));
   assert!(BtBroadphaseProxy::is_concave(TriangleMesh)); assert!(BtBroadphaseProxy::is_non_moving(Terrain));
   assert!(!BtBroadphaseProxy::is_non_moving(Gimpact)); assert!(BtBroadphaseProxy::is_infinite(StaticPlane)); }
 #[test] fn pair_and_filter(){ assert_eq!(BtBroadphasePair::new(5,2),BtBroadphasePair{proxy0:2,proxy1:5,algorithm:0});
   let a=BtBroadphaseProxy::new(Vec3::default(),Vec3::new(1.0,1.0,1.0),1,1,-1);
   let b=BtBroadphaseProxy::new(Vec3::default(),Vec3::new(1.0,1.0,1.0),2,2,1);
   assert!(a.needs_collision(&b)); } }
