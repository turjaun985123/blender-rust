//! Rust port of upstream Blender file `intern/cycles/integrator/shader_eval.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/shader_eval.cpp";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: device queues/TBB are stand-ins; kernels are closures";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalType { Displace, Background, CurveShadowTransparency, VolumeDensity }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelShaderEvalInput { pub object:i32, pub prim:i32, pub u:f32, pub v:f32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeviceType { Cpu, Gpu }
pub const GPU_CHUNK_SIZE:i32=1<<21;
pub struct ShaderEval { pub device_type:DeviceType, pub cpu_threads:i32,
    pub cancel:bool, pub device_error:bool, pub multi_device_warned:bool }
impl ShaderEval {
    pub fn new(device_type:DeviceType,cpu_threads:i32)->Self{
        Self{device_type,cpu_threads,cancel:false,device_error:false,
            multi_device_warned:false} }
    /// Fill inputs (returns point count), evaluate, read output back.
    /// Only the first device of a multi-device is used.
    pub fn eval<F,G,K>(&mut self,ty:ShaderEvalType,max_num_inputs:i32,num_channels:i32,
            num_devices:i32,mut fill_input:F,mut read_output:G,mut kernel:K)->bool
        where F:FnMut(&mut Vec<KernelShaderEvalInput>)->i32,
              G:FnMut(&[f32]), K:FnMut(ShaderEvalType,&KernelShaderEvalInput,
                                         &mut [f32],&mut bool){
        if num_devices>1 { self.multi_device_warned=true; }
        let mut input=vec![KernelShaderEvalInput::default();
                            max_num_inputs.max(0) as usize];
        let num_points=fill_input(&mut input);
        if num_points==0 { return true; }
        input.truncate(num_points as usize);
        let mut output=vec![0.0f32;(num_points*num_channels).max(0) as usize];
        let success=match self.device_type{
            DeviceType::Cpu=>self.eval_cpu(ty,&input,&mut output,num_channels,&mut kernel),
            DeviceType::Gpu=>self.eval_gpu(ty,&input,&mut output,num_channels,&mut kernel) };
        if success { read_output(&output); }
        success }
    fn eval_cpu<K>(&mut self,ty:ShaderEvalType,input:&[KernelShaderEvalInput],
            output:&mut [f32],num_channels:i32,kernel:&mut K)->bool
        where K:FnMut(ShaderEvalType,&KernelShaderEvalInput,&mut [f32],&mut bool){
        // Parallel-for in the original; sequential here, same cancel semantics.
        for (i,inp) in input.iter().enumerate() {
            if self.cancel { return false; }
            let mut cache_miss=false;
            let s=i*num_channels as usize;
            kernel(ty,inp,&mut output[s..s+num_channels as usize],&mut cache_miss);
        } true }
    fn eval_gpu<K>(&mut self,ty:ShaderEvalType,input:&[KernelShaderEvalInput],
            output:&mut [f32],num_channels:i32,kernel:&mut K)->bool
        where K:FnMut(ShaderEvalType,&KernelShaderEvalInput,&mut [f32],&mut bool){
        // Chunked so cancellation stays responsive; a chunk repeats while the
        // image cache reports misses (all items share one shader, so misses
        // are expected to be all-or-none).
        let work_size=input.len() as i32;
        debug_assert!(work_size<=0x7fff_ffff);
        let mut offset=0i32;
        while offset<work_size {
            let chunk=GPU_CHUNK_SIZE.min(work_size-offset);
            loop {
                if self.device_error || self.cancel { return false; }
                let mut cache_miss=false;
                for i in offset..offset+chunk {
                    let s=i as usize*num_channels as usize;
                    kernel(ty,&input[i as usize],
                        &mut output[s..s+num_channels as usize],&mut cache_miss);
                }
                if !cache_miss { break; }
                if self.device_error || self.cancel { return false; }
                // Image cache would be updated here before retrying.
            }
            offset+=chunk;
        } true }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn cpu_eval_and_readback(){ let mut e=ShaderEval::new(DeviceType::Cpu,4);
    let mut got=Vec::new();
    let ok=e.eval(ShaderEvalType::Background,4,3,1,
      |inp|{ inp[0].u=0.5; 1 }, |out|got=out.to_vec(),
      |_,inp,out,_|{ out[0]=inp.u; out[1]=1.0; out[2]=2.0; });
    assert!(ok); assert_eq!(got,vec![0.5,1.0,2.0]); }
  #[test] fn zero_points_skips(){ let mut e=ShaderEval::new(DeviceType::Gpu,1);
    assert!(e.eval(ShaderEvalType::Displace,4,3,2,|_|0,|_|panic!(),
      |_,_,_,_|panic!())); assert!(e.multi_device_warned); }
  #[test] fn cancel_fails(){ let mut e=ShaderEval::new(DeviceType::Cpu,1);
    e.cancel=true;
    assert!(!e.eval(ShaderEvalType::Displace,1,3,1,|_|1,|_|{},
      |_,_,_,_|{})); } }
