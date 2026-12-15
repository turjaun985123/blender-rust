//! Megakernel dispatch loop: shadow paths first, then AO, then main.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/megakernel.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/megakernel.h";
pub const ORIGINAL_LINES:u32=121;
pub const STATUS:&str="written";
/// DeviceKernel values (verified order in kernel/types.h).
pub const K_INIT_FROM_CAMERA:u32=0;pub const K_INIT_FROM_BAKE:u32=1;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_INTERSECT_SHADOW:u32=3;
pub const K_INTERSECT_SUBSURFACE:u32=4;
pub const K_INTERSECT_VOLUME_STACK:u32=5;
pub const K_INTERSECT_DEDICATED_LIGHT:u32=6;pub const K_INTERSECT_MNEE:u32=7;
pub const K_SHADE_BACKGROUND:u32=8;pub const K_SHADE_LIGHT_NEE:u32=9;
pub const K_SHADE_LIGHT_FORWARD:u32=10;pub const K_SHADE_SURFACE:u32=11;
pub const K_SHADE_SURFACE_RAYTRACE:u32=12;pub const K_SHADE_VOLUME:u32=13;
pub const K_SHADE_VOLUME_RAY_MARCHING:u32=14;pub const K_SHADE_SHADOW:u32=15;
pub const K_SHADE_DEDICATED_LIGHT:u32=16;
pub const K_SHADOW_PATH_MNEE_PENDING:u32=17;pub const K_MEGAKERNEL:u32=18;
pub const DEVICE_GPU_KERNEL_INTEGRATOR_NUM:u32=K_MEGAKERNEL;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PathKind{Shadow,Ao,Main}
/// Queued-kernel slots for the three path kinds sharing one state.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct QueuedKernels{pub shadow:u32,pub ao:u32,pub main:u32}
impl QueuedKernels{
    pub fn get(&self,kind:PathKind)->u32{match kind{
        PathKind::Shadow=>self.shadow,PathKind::Ao=>self.ao,
        PathKind::Main=>self.main}}
    pub fn set(&mut self,kind:PathKind,kernel:u32){match kind{
        PathKind::Shadow=>self.shadow=kernel,
        PathKind::Ao=>self.ao=kernel,PathKind::Main=>self.main=kernel}}}
pub fn is_shadow_kernel(kernel:u32)->bool{matches!(kernel,
    K_INTERSECT_SHADOW|K_SHADE_SHADOW|K_SHADE_LIGHT_NEE)}
pub fn is_ao_kernel(kernel:u32)->bool{matches!(kernel,
    K_INTERSECT_SHADOW|K_SHADE_SHADOW)}
pub fn is_main_kernel(kernel:u32)->bool{matches!(kernel,
    K_INTERSECT_CLOSEST|K_SHADE_BACKGROUND|K_SHADE_SURFACE
    |K_SHADE_VOLUME|K_SHADE_VOLUME_RAY_MARCHING
    |K_SHADE_SURFACE_RAYTRACE|K_SHADE_LIGHT_FORWARD
    |K_SHADE_DEDICATED_LIGHT|K_INTERSECT_SUBSURFACE
    |K_INTERSECT_VOLUME_STACK|K_INTERSECT_DEDICATED_LIGHT
    |K_INTERSECT_MNEE)}
/// One dispatch decision. MNEE-pending is not a real kernel: it only
/// keeps the shadow slot alive until shade_surface consumes it, so the
/// loop falls through to AO/main handling for that iteration.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Dispatch{Run{kind:PathKind,kernel:u32},Done,Invalid{kind:PathKind,kernel:u32}}
pub fn megakernel_next(queued:&QueuedKernels)->Dispatch{
    if queued.shadow!=0{
        if queued.shadow==K_SHADOW_PATH_MNEE_PENDING{
            // fall through
        }else if is_shadow_kernel(queued.shadow){
            return Dispatch::Run{kind:PathKind::Shadow,
                                 kernel:queued.shadow};}
        else{return Dispatch::Invalid{kind:PathKind::Shadow,
                                      kernel:queued.shadow};}
    }
    if queued.ao!=0{
        if is_ao_kernel(queued.ao){
            return Dispatch::Run{kind:PathKind::Ao,kernel:queued.ao};}
        return Dispatch::Invalid{kind:PathKind::Ao,kernel:queued.ao};}
    if queued.main!=0{
        if is_main_kernel(queued.main){
            return Dispatch::Run{kind:PathKind::Main,kernel:queued.main};}
        return Dispatch::Invalid{kind:PathKind::Main,kernel:queued.main};}
    Dispatch::Done}
/// Run the loop: each kernel indicates the next, so dispatch until all
/// queues drain. Shadow paths are handled before main kernels can
/// create more of them; AO likewise precedes main. The handler updates
/// the queued slots (0 = terminated) as kernels would.
pub fn integrator_megakernel(queued:&mut QueuedKernels,
    run:&mut dyn FnMut(PathKind,u32,&mut QueuedKernels))->Result<u64,Dispatch>{
    let mut steps=0u64;
    loop{
        match megakernel_next(queued){
            Dispatch::Done=>return Ok(steps),
            Dispatch::Run{kind,kernel}=>{
                run(kind,kernel,queued);steps+=1;}
            invalid=>return Err(invalid),}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn priority_shadow_ao_main(){
   let q=QueuedKernels{shadow:K_SHADE_SHADOW,ao:K_INTERSECT_SHADOW,
                        main:K_SHADE_SURFACE};
   assert_eq!(megakernel_next(&q),Dispatch::Run{
       kind:PathKind::Shadow,kernel:K_SHADE_SHADOW});
   // MNEE-pending shadow slot falls through to AO.
   let q=QueuedKernels{shadow:K_SHADOW_PATH_MNEE_PENDING,
                        ao:K_SHADE_SHADOW,main:K_SHADE_SURFACE};
   assert_eq!(megakernel_next(&q),Dispatch::Run{
       kind:PathKind::Ao,kernel:K_SHADE_SHADOW});
   assert_eq!(megakernel_next(&QueuedKernels::default()),Dispatch::Done);}
 #[test]fn loop_drains_and_rejects_invalid(){
   let mut q=QueuedKernels{shadow:0,ao:0,main:K_INTERSECT_CLOSEST};
   let mut order=Vec::new();
   let steps=integrator_megakernel(&mut q,&mut|kind,kernel,queued|{
       order.push((kind,kernel));
       match kernel{
           K_INTERSECT_CLOSEST=>{
               queued.main=K_SHADE_SURFACE;
               queued.shadow=K_INTERSECT_SHADOW;}
           K_INTERSECT_SHADOW=>queued.shadow=0,
           _=>queued.main=0}}).unwrap();
   assert_eq!(steps,3);
   assert_eq!(order[1].0,PathKind::Shadow);
   let mut q=QueuedKernels{shadow:0,ao:0,main:99};
   assert!(integrator_megakernel(&mut q,&mut|_,_,_|{}).is_err());}}
