//! Kernel control flow: queue counters, path/shadow init-next-terminate,
//! cache-miss requeue and sorted scheduling (CPU and GPU variants).
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/state_flow.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/state_flow.h";
pub const ORIGINAL_LINES:u32=302;
pub const STATUS:&str="written";
pub const DEVICE_GPU_KERNEL_INTEGRATOR_NUM:usize=18;
pub const FLAG_VOLUME_PRIMARY_TRANSMIT:u32=1<<24;
pub const PASS_UNUSED:i32=!0;
/// Queue counters shared by GPU kernels (atomics in the original;
/// plain counters here, same arithmetic).
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct QueueCounter{
    pub num_queued:[i32;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],
    pub cache_miss:bool,
    pub sort_key_counter:Vec<Option<Vec<i32>>>,
    pub next_shadow_path_index:i32,
    pub max_shaders:i32,pub sort_partition_divisor:u32}
impl Default for QueueCounter{fn default()->Self{Self{
    num_queued:[0;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],cache_miss:false,
    sort_key_counter:vec![None;DEVICE_GPU_KERNEL_INTEGRATOR_NUM],
    next_shadow_path_index:0,max_shaders:1,sort_partition_divisor:1}}}
impl QueueCounter{
    fn inc(&mut self,kernel:u32){
        if (kernel as usize)<DEVICE_GPU_KERNEL_INTEGRATOR_NUM{
            self.num_queued[kernel as usize]+=1;}}
    fn dec(&mut self,kernel:u32){
        if (kernel as usize)<DEVICE_GPU_KERNEL_INTEGRATOR_NUM{
            self.num_queued[kernel as usize]-=1;}}
    pub fn sort_key(&self,key:u32,state:i32)->i32{
        key as i32+self.max_shaders
            *(state/self.sort_partition_divisor.max(1)as i32)}
    fn inc_sort(&mut self,kernel:u32,key:i32){
        if let Some(counter)=self.sort_key_counter
            .get_mut(kernel as usize).and_then(|c|c.as_mut()){
            if key>=0&&(key as usize)<counter.len(){
                counter[key as usize]+=1;}}}}
pub fn integrator_path_is_terminated(queued_kernel:u16)->bool{
    queued_kernel==0}
pub fn integrator_shadow_path_is_terminated(queued_kernel:u16)->bool{
    queued_kernel==0}
/// Optical-depth pass write for primary volume transmission; skipped
/// without a render buffer or the flag. Returns (depth, count=1).
pub fn write_optical_depth(has_render_buffer:bool,path_flag:u32,
    optical_depth:f32)->Option<(f32,f32)>{
    if !has_render_buffer{return None;}
    if path_flag&FLAG_VOLUME_PRIMARY_TRANSMIT!=0{
        Some((optical_depth,1.0))}else{None}}
/// GPU flow: counters track queued kernels per type.
pub mod gpu{
    use super::*;
    pub fn integrator_path_init(q:&mut QueueCounter,
        queued:&mut u16,next_kernel:u32){
        q.inc(next_kernel);*queued=next_kernel as u16;}
    pub fn integrator_path_next(q:&mut QueueCounter,queued:&mut u16,
        current_kernel:u32,next_kernel:u32){
        q.dec(current_kernel);q.inc(next_kernel);
        *queued=next_kernel as u16;}
    pub fn integrator_path_terminate(q:&mut QueueCounter,
        queued:&mut u16,current_kernel:u32){
        q.dec(current_kernel);*queued=0;}
    /// Queued kernel/counter untouched: kernel re-executes.
    pub fn integrator_path_cache_miss(q:&mut QueueCounter){
        q.cache_miss=true;}
    pub fn integrator_path_cache_miss_sorted(q:&mut QueueCounter,
        current_kernel:u32,shader_sort_key:i32){
        q.cache_miss=true;
        q.inc_sort(current_kernel,shader_sort_key);}
    /// Allocate the next shadow slot and queue its first kernel.
    pub fn integrator_shadow_path_init(q:&mut QueueCounter,
        next_kernel:u32)->i32{
        let shadow_state=q.next_shadow_path_index;
        q.next_shadow_path_index+=1;
        q.inc(next_kernel);
        shadow_state}
    pub fn integrator_shadow_path_next(q:&mut QueueCounter,
        queued:&mut u16,current_kernel:u32,next_kernel:u32){
        q.dec(current_kernel);q.inc(next_kernel);
        *queued=next_kernel as u16;}
    pub fn integrator_shadow_path_terminate(q:&mut QueueCounter,
        queued:&mut u16,current_kernel:u32){
        q.dec(current_kernel);*queued=0;}
    pub fn integrator_shadow_path_cache_miss(q:&mut QueueCounter){
        q.cache_miss=true;}
    pub fn integrator_path_init_sorted(q:&mut QueueCounter,
        queued:&mut u16,shader_sort_key:&mut i32,state:i32,
        next_kernel:u32,key:u32){
        let key_=q.sort_key(key,state);
        q.inc(next_kernel);
        *queued=next_kernel as u16;
        *shader_sort_key=key_;
        q.inc_sort(next_kernel,key_);}
    pub fn integrator_path_next_sorted(q:&mut QueueCounter,
        queued:&mut u16,shader_sort_key:&mut i32,state:i32,
        current_kernel:u32,next_kernel:u32,key:u32){
        let key_=q.sort_key(key,state);
        q.dec(current_kernel);q.inc(next_kernel);
        *queued=next_kernel as u16;
        *shader_sort_key=key_;
        q.inc_sort(next_kernel,key_);}}
/// CPU flow: megakernel reads queued_kernel directly, no counters;
/// cache miss is a programming error (asserted in the original).
pub mod cpu{
    pub fn integrator_path_init(queued:&mut u16,next_kernel:u32){
        *queued=next_kernel as u16;}
    pub fn integrator_path_init_sorted(queued:&mut u16,
        next_kernel:u32,_key:u32){*queued=next_kernel as u16;}
    pub fn integrator_path_next(queued:&mut u16,_current:u32,
        next_kernel:u32){*queued=next_kernel as u16;}
    pub fn integrator_path_terminate(queued:&mut u16,_current:u32){
        *queued=0;}
    pub fn integrator_path_cache_miss(){
        debug_assert!(false,"CPU has no texture cache miss");}
    pub fn integrator_path_cache_miss_sorted(){
        debug_assert!(false,"CPU has no texture cache miss");}
    pub fn integrator_path_next_sorted(queued:&mut u16,_current:u32,
        next_kernel:u32,_key:u32){*queued=next_kernel as u16;}
    /// Shadow slot is embedded: AO or regular shadow state.
    pub fn integrator_shadow_path_init(is_ao:bool,
        shadow_queued:&mut u16,ao_queued:&mut u16,next_kernel:u32)
        ->bool{
        if is_ao{*ao_queued=next_kernel as u16;}
        else{*shadow_queued=next_kernel as u16;}
        is_ao}
    pub fn integrator_shadow_path_next(queued:&mut u16,_current:u32,
        next_kernel:u32){*queued=next_kernel as u16;}
    pub fn integrator_shadow_path_terminate(queued:&mut u16,
        _current:u32){*queued=0;}
    pub fn integrator_shadow_path_cache_miss(){
        debug_assert!(false,"CPU has no texture cache miss");}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gpu_counter_flow(){
   let mut q=QueueCounter::default();
   let mut queued=0u16;
   assert!(integrator_path_is_terminated(queued));
   gpu::integrator_path_init(&mut q,&mut queued,2);
   gpu::integrator_path_next(&mut q,&mut queued,2,11);
   assert_eq!(q.num_queued[2],0);assert_eq!(q.num_queued[11],1);
   gpu::integrator_path_cache_miss(&mut q);
   assert!(q.cache_miss&&queued==11);
   gpu::integrator_path_terminate(&mut q,&mut queued,11);
   assert_eq!((queued,q.num_queued[11]),(0,0));
   let a=gpu::integrator_shadow_path_init(&mut q,3);
   let b=gpu::integrator_shadow_path_init(&mut q,3);
   assert_eq!((a,b,q.num_queued[3]),(0,1,2));}
 #[test]fn sorted_and_cpu_flow(){
   let mut q=QueueCounter{max_shaders:10,
       sort_partition_divisor:4,..Default::default()};
   q.sort_key_counter[11]=Some(vec![0;64]);
   let mut queued=0u16;let mut sort_key=0i32;
   gpu::integrator_path_init_sorted(&mut q,&mut queued,
       &mut sort_key,8,11,3);
   assert_eq!(sort_key,3+10*2);
   assert_eq!(q.sort_key_counter[11].as_ref().unwrap()[23],1);
   let(mut shadow,mut ao)=(0u16,0u16);
   assert!(cpu::integrator_shadow_path_init(true,&mut shadow,
       &mut ao,3));
   assert_eq!((shadow,ao),(0,3));
   assert_eq!(write_optical_depth(true,
       FLAG_VOLUME_PRIMARY_TRANSMIT,2.5),Some((2.5,1.0)));
   assert_eq!(write_optical_depth(false,
       FLAG_VOLUME_PRIMARY_TRANSMIT,2.5),None);}}
