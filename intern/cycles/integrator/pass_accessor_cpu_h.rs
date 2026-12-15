//! Rust port of upstream Blender file `intern/cycles/integrator/pass_accessor_cpu.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor_cpu.h";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: CPU film-convert kernels are per-pixel closures over stand-in buffers";

// CPU-side pass accessor: runs a film-convert function over every window pixel,
// writing either float components or packed half RGBA.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassFamily { Depth, Mist, VolumeMajorant, SampleCount, Float, LightPath,
    ShadowCatcher, Rgbe, Float3, Motion, Cryptomatte, ShadowCatcherMatteWithShadow,
    Combined, Float4 }
impl PassFamily { pub fn components(&self)->usize{ match self{
    Self::Depth|Self::Mist|Self::VolumeMajorant|Self::SampleCount|Self::Float=>1,
    Self::LightPath|Self::ShadowCatcher|Self::Rgbe|Self::Float3=>3, _=>4 } } }
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelFilmConvert { pub pass_offset:i32, pub exposure:f32, pub num_samples:i32,
    pub use_sample_count:bool }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub window_x:i32, pub window_y:i32, pub window_width:i32,
    pub window_height:i32, pub offset:i32, pub stride:i32, pub pass_stride:i32 }
#[derive(Clone,Debug,Default)]
pub struct Destination { pub pixels:Vec<f32>, pub half_rgba:Vec<[u16;4]>,
    pub num_components:i32, pub offset:i32, pub pixel_offset:i32,
    pub pixel_stride:i32, pub stride:i32 }
impl Destination { pub fn pixel_stride(&self)->i32{
    if self.pixel_stride!=0 {self.pixel_stride} else {self.num_components} } }

/// f32 -> IEEE half bits (round-to-nearest-even on the mantissa).
pub fn float_to_half(x:f32)->u16{
    let b=x.to_bits(); let sign=((b>>16)&0x8000) as u16;
    let exp=((b>>23)&0xff) as i32; let frac=b&0x7f_ffff;
    if exp==255 { return sign|0x7c00|if frac!=0{0x200}else{0}; }
    let e=exp-127+15;
    if e>=31 { return sign|0x7c00; }
    if e<=0 { if e<-10 { return sign; }
        let m=frac|0x80_0000; let shift=(14-e) as u32;
        let mut h=(m>>shift) as u16;
        if (m>>(shift-1))&1==1 && ((m&((1<<(shift-1))-1))!=0 || h&1==1) { h+=1; }
        return sign|h; }
    let mut h=sign|((e as u16)<<10)|((frac>>13) as u16);
    if frac&0x1000!=0 && (frac&0xfff!=0 || h&1==1) { h+=1; } h }

pub struct PassAccessorCpu { pub pass_offset:i32, pub exposure:f32, pub num_samples:i32,
    pub use_sample_count:bool }
impl PassAccessorCpu {
    pub fn new(pass_offset:i32,exposure:f32,num_samples:i32)->Self{
        Self{pass_offset,exposure,num_samples,use_sample_count:true} }
    fn convert(&self)->KernelFilmConvert{ KernelFilmConvert{pass_offset:self.pass_offset,
        exposure:self.exposure,num_samples:self.num_samples,
        use_sample_count:self.use_sample_count} }
    /// Float destination: `func(convert, src_pixel, dst_pixel)` per window pixel.
    pub fn run_float<F:FnMut(&KernelFilmConvert,&[f32],&mut [f32])>(&self,
            buffer:&[f32],params:&BufferParams,dst:&mut Destination,mut func:F){
        let k=self.convert(); let stride=dst.pixel_stride().max(1) as usize;
        let row_stride=if dst.stride!=0{dst.stride}else{params.window_width*dst.pixel_stride()};
        for y in 0..params.window_height.max(0) {
            for x in 0..params.window_width.max(0) {
                let src=params.offset as usize
                    + ((params.window_y+y)*params.stride+params.window_x+x) as usize
                      *params.pass_stride.max(0) as usize + self.pass_offset.max(0) as usize;
                let d=(dst.offset + y*row_stride + x*dst.pixel_stride()) as usize
                      + dst.pixel_offset.max(0) as usize;
                if d+stride>dst.pixels.len() { continue; }
                let src_slice=if src<buffer.len(){&buffer[src..]}else{&[]};
                let mut tmp=vec![0.0f32;stride];
                func(&k,src_slice,&mut tmp);
                dst.pixels[d..d+stride].copy_from_slice(&tmp);
            } } }
    /// Half-RGBA destination (display path): always 4 components.
    pub fn run_half_rgba<F:FnMut(&KernelFilmConvert,&[f32])->[f32;4]>(&self,
            buffer:&[f32],params:&BufferParams,dst:&mut Destination,mut func:F){
        let k=self.convert();
        let row_stride=if dst.stride!=0{dst.stride}else{params.window_width};
        for y in 0..params.window_height.max(0) {
            for x in 0..params.window_width.max(0) {
                let src=params.offset as usize
                    + ((params.window_y+y)*params.stride+params.window_x+x) as usize
                      *params.pass_stride.max(0) as usize + self.pass_offset.max(0) as usize;
                let d=(dst.offset + y*row_stride + x) as usize;
                if d>=dst.half_rgba.len() { continue; }
                let src_slice=if src<buffer.len(){&buffer[src..]}else{&[]};
                let c=func(&k,src_slice);
                dst.half_rgba[d]=[float_to_half(c[0]),float_to_half(c[1]),
                                  float_to_half(c[2]),float_to_half(c[3])];
            } } }
    /// Generic family entry: scale by exposure / sample count as the kernels do
    /// for accumulated passes; scalar passes copy through.
    pub fn get_pass(&self,family:PassFamily,buffer:&[f32],params:&BufferParams,
            dst:&mut Destination){
        let n=family.components();
        let scale=match family{ PassFamily::Depth|PassFamily::Mist
            |PassFamily::SampleCount|PassFamily::VolumeMajorant=>1.0,
            _=>{ let s=if self.use_sample_count && self.num_samples>0
                        {1.0/self.num_samples as f32}else{1.0}; s*self.exposure } };
        if !dst.half_rgba.is_empty() {
            self.run_half_rgba(buffer,params,dst,|_,src|{
                let mut c=[0.0,0.0,0.0,1.0];
                for i in 0..n.min(4){ c[i]=src.get(i).copied().unwrap_or(0.0)*scale; } c });
        } else {
            self.run_float(buffer,params,dst,|_,src,out|{
                for i in 0..out.len(){ out[i]=if i<n{src.get(i).copied().unwrap_or(0.0)*scale}
                    else if i==3{1.0}else{0.0}; } });
        } }
    pub fn get_pass_depth(&self,b:&[f32],p:&BufferParams,d:&mut Destination){
        self.get_pass(PassFamily::Depth,b,p,d) }
    pub fn get_pass_mist(&self,b:&[f32],p:&BufferParams,d:&mut Destination){
        self.get_pass(PassFamily::Mist,b,p,d) }
    pub fn get_pass_combined(&self,b:&[f32],p:&BufferParams,d:&mut Destination){
        self.get_pass(PassFamily::Combined,b,p,d) }
    pub fn get_pass_float3(&self,b:&[f32],p:&BufferParams,d:&mut Destination){
        self.get_pass(PassFamily::Float3,b,p,d) }
    pub fn get_pass_float4(&self,b:&[f32],p:&BufferParams,d:&mut Destination){
        self.get_pass(PassFamily::Float4,b,p,d) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn half_bits(){ assert_eq!(float_to_half(1.0),0x3c00);
    assert_eq!(float_to_half(0.0),0); assert_eq!(float_to_half(-2.0),0xc000); }
  #[test] fn combined_scales_by_samples(){ let a=PassAccessorCpu::new(0,1.0,2);
    let p=BufferParams{window_width:1,window_height:1,stride:1,pass_stride:4,..Default::default()};
    let mut d=Destination{pixels:vec![0.0;4],num_components:4,..Default::default()};
    a.get_pass_combined(&[2.0,4.0,6.0,2.0],&p,&mut d);
    assert_eq!(d.pixels,vec![1.0,2.0,3.0,1.0]); } }
