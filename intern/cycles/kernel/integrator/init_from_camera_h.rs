//! Camera-ray generation and path initialization from a work tile.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/init_from_camera.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/init_from_camera.h";
pub const ORIGINAL_LINES:u32=147;
pub const STATUS:&str="written";
pub type Vec2=[f32;2];pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const PRNG_FILTER:i32=0;pub const PRNG_LENS_TIME:i32=1;
pub const CAMERA_PERSPECTIVE:i32=0;pub const CAMERA_ORTHOGRAPHIC:i32=1;
pub const CAMERA_PANORAMA:i32=2;pub const CAMERA_CUSTOM:i32=3;
pub const KERNEL_FEATURE_VOLUME:u64=1<<18;
pub const DEVICE_KERNEL_INTEGRATOR_INIT_FROM_CAMERA:u32=0;
pub const DEVICE_KERNEL_INTEGRATOR_INTERSECT_CLOSEST:u32=2;
pub const DEVICE_KERNEL_INTEGRATOR_INTERSECT_VOLUME_STACK:u32=5;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,
               pub time:f32,pub dp:f32,pub dd:f32}
#[derive(Clone,Copy,Debug)]
pub struct CameraSettings{pub width:i32,pub shuttertime:f32,
    pub aperturesize:f32,pub camera_type:i32,pub is_inside_volume:bool,
    pub kernel_features:u64}
/// Randoms for one camera sample. Sample zero uses the pixel centre for
/// the filter; time/lens draws happen only when motion blur, depth of
/// field, or a custom camera can consume them. x is time and y/z lens,
/// which converges better under Sobol when both effects are present.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CameraSampleRandoms{pub filter:Vec2,pub time:f32,pub lens:Vec2}
pub fn camera_sample_randoms(sample:i32,cam:&CameraSettings,
    rng_2d:&dyn Fn(i32)->Vec2,rng_3d:&dyn Fn(i32)->Vec3)->CameraSampleRandoms{
    let filter=if sample==0{[0.5,0.5]}else{rng_2d(PRNG_FILTER)};
    let need=cam.shuttertime!=-1.0||cam.aperturesize>0.0
        ||cam.camera_type==CAMERA_CUSTOM;
    let tl=if need{rng_3d(PRNG_LENS_TIME)}else{[0.0;3]};
    CameraSampleRandoms{filter,time:tl[0],lens:[tl[1],tl[2]]}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CameraSample{pub throughput:Spectrum,pub ray:Ray,pub cache_miss:bool}
pub fn integrate_camera_sample(sample:i32,x:i32,y:i32,cam:&CameraSettings,
    rng_2d:&dyn Fn(i32)->Vec2,rng_3d:&dyn Fn(i32)->Vec3,
    camera_sample:&dyn Fn(i32,i32,Vec2,f32,Vec2)->CameraSample)->CameraSample{
    let r=camera_sample_randoms(sample,cam,rng_2d,rng_3d);
    camera_sample(x,y,r.filter,r.time,r.lens)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InitOutcome{
    /// Pixel converged; do not sample again (fresh tile only).
    PixelFinished,
    /// Texture cache miss: requeue init, recording sample on fresh tile.
    CacheMiss{record_sample:bool},
    /// Zero throughput: terminate only when resuming after a miss.
    ZeroThroughput{terminate:bool},
    /// Ray written and path initialized; queue next kernel.
    Queued{next_kernel:u32,via_init:bool}}
#[derive(Clone,Copy,Debug)]
pub struct Tile{pub sample_offset:i32}
/// Full init flow. `tile == None` resumes after a cache miss, rebuilding
/// x/y/sample from the stored render pixel index and sample.
#[allow(clippy::too_many_arguments)]
pub fn integrator_init_from_camera(cam:&CameraSettings,tile:Option<Tile>,
    x_in:i32,y_in:i32,scheduled_sample:i32,stored_pixel_index:u32,
    stored_sample:i32,need_sample_pixel:&dyn Fn()->bool,
    write_sample:&dyn Fn(i32,i32)->i32,
    rng_pixel_init:&dyn Fn(i32,i32,i32)->u32,
    make_sample:&dyn Fn(i32,i32,i32,u32)->CameraSample,
    on_ray_ready:&mut dyn FnMut(&Ray,i32,u32,Spectrum))->InitOutcome{
    let(x,y,sample)=match tile{
        None=>{let w=cam.width.max(1);
            ((stored_pixel_index as i32)%w,(stored_pixel_index as i32)/w,
             stored_sample)}
        Some(t)=>{
            if !need_sample_pixel(){return InitOutcome::PixelFinished;}
            (x_in,y_in,write_sample(scheduled_sample,t.sample_offset))}};
    let rng_pixel=rng_pixel_init(sample,x,y);
    let result=make_sample(sample,x,y,rng_pixel);
    if result.cache_miss{
        return InitOutcome::CacheMiss{record_sample:tile.is_some()};}
    if result.throughput.iter().all(|&c|c==0.0){
        return InitOutcome::ZeroThroughput{terminate:tile.is_none()};}
    on_ray_ready(&result.ray,sample,rng_pixel,result.throughput);
    // Feature check guards against a stale inside-volume flag.
    let inside=cam.is_inside_volume
        &&cam.kernel_features&KERNEL_FEATURE_VOLUME!=0;
    InitOutcome::Queued{
        next_kernel:if inside{DEVICE_KERNEL_INTEGRATOR_INTERSECT_VOLUME_STACK}
                    else{DEVICE_KERNEL_INTEGRATOR_INTERSECT_CLOSEST},
        via_init:tile.is_some()}}
#[cfg(test)]mod tests{use super::*;
 fn cam()->CameraSettings{CameraSettings{width:4,shuttertime:-1.0,
   aperturesize:0.0,camera_type:CAMERA_PERSPECTIVE,
   is_inside_volume:false,kernel_features:0}}
 fn ok()->CameraSample{CameraSample{throughput:[1.0;3],
   ray:Ray::default(),cache_miss:false}}
 #[test]fn first_sample_centred_no_lens_draw(){
   let r=camera_sample_randoms(0,&cam(),&|_|[0.1,0.2],&|_|[9.0;3]);
   assert_eq!(r.filter,[0.5,0.5]);assert_eq!(r.time,0.0);
   assert_eq!(r.lens,[0.0,0.0]);
   let mut c=cam();c.aperturesize=0.1;
   let r=camera_sample_randoms(1,&c,&|_|[0.1,0.2],&|_|[0.3,0.4,0.5]);
   assert_eq!((r.time,r.lens),(0.3,[0.4,0.5]));}
 #[test]fn resume_reconstructs_pixel(){
   let mut seen=None;
   let out=integrator_init_from_camera(&cam(),None,0,0,0,6,3,
     &||true,&|s,_|s,&|s,x,y|(s*100+y*10+x)as u32,
     &|sample,x,y,_|{assert_eq!((sample,x,y),(3,2,1));ok()},
     &mut|_,s,rng,_|seen=Some((s,rng)));
   assert_eq!(seen,Some((3,312)));
   assert_eq!(out,InitOutcome::Queued{
     next_kernel:DEVICE_KERNEL_INTEGRATOR_INTERSECT_CLOSEST,via_init:false});}
 #[test]fn converged_and_volume_queue(){
   let out=integrator_init_from_camera(&cam(),
     Some(Tile{sample_offset:0}),0,0,0,0,0,&||false,&|s,_|s,
     &|_,_,_|0,&|_,_,_,_|ok(),&mut|_,_,_,_|{});
   assert_eq!(out,InitOutcome::PixelFinished);
   let mut c=cam();c.is_inside_volume=true;
   c.kernel_features=KERNEL_FEATURE_VOLUME;
   let out=integrator_init_from_camera(&c,Some(Tile{sample_offset:2}),
     1,1,5,0,0,&||true,&|s,o|s+o,&|_,_,_|0,&|_,_,_,_|ok(),
     &mut|_,_,_,_|{});
   assert_eq!(out,InitOutcome::Queued{
     next_kernel:DEVICE_KERNEL_INTEGRATOR_INTERSECT_VOLUME_STACK,
     via_init:true});}}
