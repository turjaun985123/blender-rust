//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3Internal.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3Internal.h";
pub const ORIGINAL_LINES: u32 = 954;
pub const STATUS: &str = "written-partial: incremental edge-swap pair updates replaced by recomputed sweep; handle pool/freelist and dispatcher pair-cache integration simplified";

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

use std::collections::BTreeSet;
/// Quantized sweep-and-prune broadphase (btAxisSweep3Internal).
/// World AABB is quantized to integer coordinates (16-bit upstream,
/// 32-bit in bt32BitAxisSweep3); per-axis sorted min/max edges define
/// overlaps: a pair overlaps iff intervals overlap on all three axes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Edge { pub pos:u32, pub handle:i32, pub is_max:bool }
#[derive(Clone,Copy,Debug)] pub struct Handle { pub aabb:Aabb, pub client_object:u64,
    pub group:i32, pub mask:i32, pub unique_id:i32 }
pub struct BtAxisSweep3Internal {
    pub world_min:Vec3, pub world_max:Vec3, pub quantization:Vec3,
    handles:Vec<Option<Handle>>, free_list:Vec<i32>, next_uid:i32,
    pairs:BTreeSet<(i32,i32)>, pub max_handles:usize,
}
impl BtAxisSweep3Internal {
    pub fn new(world_min:Vec3,world_max:Vec3,max_handles:usize)->Self{
        let span=world_max.sub(world_min);
        let q=Vec3::new(65535.0/span.x.max(1e-9),65535.0/span.y.max(1e-9),65535.0/span.z.max(1e-9));
        Self{world_min,world_max,quantization:q,handles:Vec::new(),free_list:Vec::new(),
             next_uid:1,pairs:BTreeSet::new(),max_handles} }
    pub fn quantize(&self,v:Vec3)->[u32;3]{
        let d=v.sub(self.world_min);
        [ (d.x*self.quantization.x).clamp(0.0,65535.0) as u32,
          (d.y*self.quantization.y).clamp(0.0,65535.0) as u32,
          (d.z*self.quantization.z).clamp(0.0,65535.0) as u32 ] }
    pub fn un_quantize(&self,q:[u32;3])->Vec3{
        Vec3::new(self.world_min.x+q[0] as f64/self.quantization.x,
                  self.world_min.y+q[1] as f64/self.quantization.y,
                  self.world_min.z+q[2] as f64/self.quantization.z) }
    fn alloc_handle(&mut self,h:Handle)->i32{
        if let Some(id)=self.free_list.pop(){ self.handles[id as usize]=Some(h); id }
        else { self.handles.push(Some(h)); (self.handles.len()-1) as i32 } }
    pub fn create_proxy(&mut self,min:Vec3,max:Vec3,client:u64,group:i32,mask:i32)->i32{
        let uid=self.next_uid; self.next_uid+=1;
        self.alloc_handle(Handle{aabb:Aabb::new(min,max),client_object:client,group,mask,unique_id:uid}) }
    pub fn destroy_proxy(&mut self,id:i32){
        if let Some(h)=self.handles.get_mut(id as usize){ if h.is_some(){ *h=None; self.free_list.push(id); } }
        self.pairs.retain(|&(a,b)|a!=id&&b!=id);
    }
    pub fn set_aabb(&mut self,id:i32,min:Vec3,max:Vec3){
        if let Some(Some(h))=self.handles.get_mut(id as usize){ h.aabb=Aabb::new(min,max); } }
    pub fn get_aabb(&self,id:i32)->Option<Aabb>{ self.handles.get(id as usize).copied().flatten().map(|h|h.aabb) }
    pub fn get_handle(&self,id:i32)->Option<Handle>{ self.handles.get(id as usize).copied().flatten() }
    /// Sorted edges for one axis (min edges before max at equal pos is
    /// avoided upstream by biasing; here max-after-min keeps touching pairs).
    pub fn edges(&self,axis:usize)->Vec<Edge>{
        let mut e=Vec::new();
        for (i,h) in self.handles.iter().enumerate(){ if let Some(h)=h {
            e.push(Edge{pos:self.quantize(h.aabb.min)[axis],handle:i as i32,is_max:false});
            e.push(Edge{pos:self.quantize(h.aabb.max)[axis],handle:i as i32,is_max:true}); } }
        e.sort_by_key(|e|(e.pos,e.is_max)); e
    }
    pub fn test_aabb_overlap(&self,a:i32,b:i32)->bool{
        match (self.get_handle(a),self.get_handle(b)){
            (Some(x),Some(y))=>(x.group&y.mask)!=0&&(y.group&x.mask)!=0&&x.aabb.overlaps(y.aabb),
            _=>false } }
    /// Sweep axis 0 maintaining active set, confirm on other axes+filter.
    pub fn calculate_overlapping_pairs(&mut self){
        self.pairs.clear();
        let edges=self.edges(0); let mut active:Vec<i32>=Vec::new();
        for e in edges {
            if e.is_max { active.retain(|&h|h!=e.handle); }
            else { for &other in &active {
                       if self.test_aabb_overlap(other,e.handle){
                           self.pairs.insert((other.min(e.handle),other.max(e.handle))); } }
                   active.push(e.handle); }
        }
    }
    pub fn overlapping_pairs(&self)->Vec<(i32,i32)>{ self.pairs.iter().copied().collect() }
    pub fn ray_test(&self,from:Vec3,to:Vec3)->Vec<i32>{
        self.handles.iter().enumerate().filter_map(|(i,h)|{
            h.and_then(|h|h.aabb.ray_hit(from,to).map(|_|i as i32)) }).collect() }
    pub fn aabb_test(&self,min:Vec3,max:Vec3)->Vec<i32>{
        let q=Aabb::new(min,max);
        self.handles.iter().enumerate().filter_map(|(i,h)|{
            h.and_then(|h|if h.aabb.overlaps(q){Some(i as i32)}else{None}) }).collect() }
    pub fn reset_pool(&mut self){ self.handles.clear(); self.free_list.clear(); self.pairs.clear(); }
    pub fn num_handles(&self)->usize{ self.handles.iter().filter(|h|h.is_some()).count() }
    pub fn debug_print_axis(&self,axis:usize)->String{
        self.edges(axis).iter().map(|e|format!("{}:{}:{}",e.pos,e.handle,if e.is_max{"max"}else{"min"})).collect::<Vec<_>>().join(" ") }
}
#[cfg(test)] mod tests { use super::*;
 fn bp()->BtAxisSweep3Internal{ BtAxisSweep3Internal::new(Vec3::new(-100.0,-100.0,-100.0),Vec3::new(100.0,100.0,100.0),1024) }
 #[test] fn quantize_roundtrip(){ let b=bp(); let v=Vec3::new(10.0,-5.0,0.0);
   let u=b.un_quantize(b.quantize(v)); assert!((u.x-v.x).abs()<0.01); }
 #[test] fn pairs(){ let mut b=bp();
   let a=b.create_proxy(Vec3::default(),Vec3::new(1.0,1.0,1.0),0,1,-1);
   let c=b.create_proxy(Vec3::new(0.5,0.0,0.0),Vec3::new(2.0,1.0,1.0),0,1,-1);
   let _d=b.create_proxy(Vec3::new(10.0,0.0,0.0),Vec3::new(11.0,1.0,1.0),0,1,-1);
   b.calculate_overlapping_pairs(); assert_eq!(b.overlapping_pairs(),vec![(a,c)]);
   b.set_aabb(c,Vec3::new(20.0,0.0,0.0),Vec3::new(21.0,1.0,1.0));
   b.calculate_overlapping_pairs(); assert!(b.overlapping_pairs().is_empty());
   assert_eq!(b.aabb_test(Vec3::default(),Vec3::new(0.5,0.5,0.5)),vec![a]);
   b.destroy_proxy(a); assert_eq!(b.num_handles(),2); }
 #[test] fn ray(){ let mut b=bp(); let a=b.create_proxy(Vec3::default(),Vec3::new(1.0,1.0,1.0),0,1,-1);
   assert_eq!(b.ray_test(Vec3::new(-5.0,0.5,0.5),Vec3::new(5.0,0.5,0.5)),vec![a]); } }
