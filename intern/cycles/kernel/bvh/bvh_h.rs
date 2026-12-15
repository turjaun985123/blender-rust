//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/bvh.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/bvh.h";
pub const ORIGINAL_LINES: u32 = 438;
pub const STATUS: &str = "written-partial: hardware RT backends (Embree/OptiX/HIPRT/MetalRT) and traversal templates are dispatch stand-ins";

pub type Vec3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BvhBackend { Bvh2, Embree, MetalRt, Optix, HipRt }
#[derive(Clone,Copy,Debug,Default)]
pub struct BvhFeatures { pub have_motion:bool, pub have_curves:bool,
    pub transparent_shadows:bool, pub volume:bool, pub volume_record_all:bool,
    pub local:bool, pub device_bvh_present:bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TraversalVariant { Base, Hair, Motion, HairMotion }
impl TraversalVariant {
    pub fn name(&self,prefix:&str)->String{ match self{
        Self::Base=>prefix.to_string(),
        Self::Hair=>format!("{prefix}_hair"),
        Self::Motion=>format!("{prefix}_motion"),
        Self::HairMotion=>format!("{prefix}_hair_motion") } }
}
/// Variant selection shared by shadow-all / closest / local / volume walks.
pub fn select_variant(f:&BvhFeatures)->TraversalVariant{
    match (f.have_motion,f.have_curves){
        (true,true)=>TraversalVariant::HairMotion,
        (true,false)=>TraversalVariant::Motion,
        (false,true)=>TraversalVariant::Hair,
        (false,false)=>TraversalVariant::Base } }
#[derive(Clone,Copy,Debug,Default)]
pub struct Ray { pub p:Vec3, pub d:Vec3, pub tmin:f32, pub tmax:f32, pub time:f32 }
pub fn intersection_ray_valid(ray:&Ray)->bool{
    ray.tmax>ray.tmin&&ray.d.iter().all(|x|x.is_finite())
        &&ray.p.iter().all(|x|x.is_finite()) }
#[derive(Clone,Copy,Debug,Default)]
pub struct Intersection { pub t:f32, pub u:f32, pub v:f32, pub prim:i32,
    pub object:i32, pub ty:u32 }
#[derive(Clone,Debug,Default)]
pub struct ShadowAllPayload { pub max_transparent_hits:u32,
    pub num_recorded_hits:u32, pub throughput:Vec3, pub max_record_isect_t:f32 }
/// Backend dispatch table: which entry point serves each query kind.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum QueryKind { Closest, Shadow, ShadowAll, Local, Volume, VolumeAll }
pub fn backend_entry(backend:BvhBackend,kind:QueryKind,f:&BvhFeatures)->String{
    if backend==BvhBackend::Embree&&f.device_bvh_present {
        return match kind{ QueryKind::Closest=>"kernel_embree_intersect",
            QueryKind::Shadow=>"kernel_embree_intersect",
            QueryKind::ShadowAll=>"kernel_embree_intersect_shadow_all",
            QueryKind::Local=>"kernel_embree_intersect_local",
            QueryKind::Volume=>"kernel_embree_intersect_volume",
            QueryKind::VolumeAll=>"kernel_embree_intersect_volume_all" }.to_string(); }
    match backend {
        BvhBackend::Bvh2|BvhBackend::Embree=>{
            let prefix=match kind{ QueryKind::Closest|QueryKind::Shadow=>"bvh_intersect",
                QueryKind::ShadowAll=>"bvh_intersect_shadow_all",
                QueryKind::Local=>"bvh_intersect_local",
                QueryKind::Volume=>"bvh_intersect_volume",
                QueryKind::VolumeAll=>"bvh_intersect_volume_all" };
            select_variant(f).name(prefix) }
        BvhBackend::HipRt=>match kind{
            QueryKind::ShadowAll=>"scene_intersect_shadow_all_hiprt".to_string(),
            _=>"scene_intersect_hiprt".to_string() },
        BvhBackend::MetalRt=>match kind{
            QueryKind::ShadowAll=>"scene_intersect_shadow_all_metalrt".to_string(),
            _=>"scene_intersect_metalrt".to_string() },
        BvhBackend::Optix=>match kind{
            QueryKind::ShadowAll=>"scene_intersect_shadow_all_optix".to_string(),
            _=>"scene_intersect_optix".to_string() },
    } }
/// Scene intersection entry points; traversal itself is a callback.
pub fn scene_intersect<F>(ray:&Ray,visibility:u32,isect:&mut Intersection,
        mut traverse:F)->bool
    where F:FnMut(&Ray,u32,&mut Intersection)->bool{
    if !intersection_ray_valid(ray) { return false; }
    traverse(ray,visibility,isect) }
pub fn scene_intersect_shadow<F>(ray:&Ray,visibility:u32,traverse:F)->bool
    where F:FnMut(&Ray,u32,&mut Intersection)->bool{
    let mut isect=Intersection::default();
    scene_intersect(ray,visibility,&mut isect,traverse) }
pub fn scene_intersect_shadow_all<F>(ray:&Ray,visibility:u32,
        max_transparent_hits:u32,payload:&mut ShadowAllPayload,mut traverse:F)
    where F:FnMut(&Ray,u32,&mut ShadowAllPayload){
    if !intersection_ray_valid(ray) { return; }
    payload.max_transparent_hits=max_transparent_hits;
    payload.max_record_isect_t=ray.tmax;
    payload.throughput=[1.0;3];
    traverse(ray,visibility,payload); }
pub fn scene_intersect_local<F>(ray:&Ray,local_object:i32,max_hits:i32,
        num_hits:&mut i32,mut traverse:F)->bool
    where F:FnMut(&Ray,i32,i32)->bool{
    if !intersection_ray_valid(ray) { *num_hits=0; return false; }
    traverse(ray,local_object,max_hits) }
pub fn scene_intersect_volume<F>(ray:&Ray,visibility:u32,
        isect:&mut Intersection,traverse:F)->bool
    where F:FnMut(&Ray,u32,&mut Intersection)->bool{
    scene_intersect(ray,visibility,isect,traverse) }
pub fn scene_intersect_volume_all<F>(ray:&Ray,visibility:u32,
        max_hits:u32,mut traverse:F)->u32
    where F:FnMut(&Ray,u32,u32)->u32{
    if !intersection_ray_valid(ray) { return 0; }
    traverse(ray,visibility,max_hits) }
/// Feature-gated availability of each query in a kernel build.
pub fn query_available(kind:QueryKind,f:&BvhFeatures)->bool{ match kind{
    QueryKind::Closest|QueryKind::Shadow=>true,
    QueryKind::ShadowAll=>f.transparent_shadows,
    QueryKind::Local=>f.local,
    QueryKind::Volume=>f.volume&&!f.volume_record_all,
    QueryKind::VolumeAll=>f.volume&&f.volume_record_all } }
#[cfg(test)] mod tests { use super::*;
  fn ray()->Ray{ Ray{p:[0.0;3],d:[0.0,0.0,1.0],tmin:0.0,tmax:10.0,time:0.5} }
  #[test] fn variant_selection(){ let mut f=BvhFeatures::default();
    assert_eq!(select_variant(&f),TraversalVariant::Base);
    f.have_curves=true; assert_eq!(select_variant(&f),TraversalVariant::Hair);
    f.have_motion=true; assert_eq!(select_variant(&f),TraversalVariant::HairMotion);
    assert_eq!(backend_entry(BvhBackend::Bvh2,QueryKind::Closest,&f),
        "bvh_intersect_hair_motion"); }
  #[test] fn invalid_ray_rejected(){ let mut r=ray(); r.tmax=0.0;
    let mut i=Intersection::default();
    assert!(!scene_intersect(&r,1,&mut i,|_,_,_|true)); }
  #[test] fn shadow_all_payload_init(){ let mut p=ShadowAllPayload::default();
    scene_intersect_shadow_all(&ray(),1,4,&mut p,|_,_,_|{});
    assert_eq!(p.max_transparent_hits,4); assert_eq!(p.max_record_isect_t,10.0); }
  #[test] fn embree_dispatch(){ let f=BvhFeatures{device_bvh_present:true,
      ..Default::default()};
    assert_eq!(backend_entry(BvhBackend::Embree,QueryKind::Local,&f),
        "kernel_embree_intersect_local"); } }
