//! Rust port of `extern/audaspace/include/util/FFTPlan.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/FFTPlan.h";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

/// FFT plan for a power-of-two size with reusable complex buffers.
/// Implements iterative Cooley-Tukey radix-2 (reference logic).
#[derive(Clone,Debug)] pub struct FFTPlan{size:usize,rev:Vec<usize>,roots:Vec<(f32,f32)>}
impl FFTPlan{pub fn new(size:usize)->Self{let size=size.next_power_of_two().max(2);
  let bits=size.trailing_zeros();let rev=(0..size).map(|i|(i as u32).reverse_bits()>>(32-bits)).map(|v|v as usize).collect();
  let roots=(0..size/2).map(|k|{let a=-2.0*std::f32::consts::PI*k as f32/size as f32;(a.cos(),a.sin())}).collect();
  Self{size,rev,roots}}
 pub fn get_size(&self)->usize{self.size}
 pub fn get_buffer(&self)->Vec<(f32,f32)>{vec![(0.0,0.0);self.size]}
 pub fn free_buffer(&self,_buffer:Vec<(f32,f32)>) {}
 fn transform(&self,data:&mut [(f32,f32)],inverse:bool){let n=self.size.min(data.len());
  for i in 0..n{let j=self.rev[i];if j>i&&j<n{data.swap(i,j);}}
  let mut len=2;while len<=n{let step=self.size/len;
   for base in (0..n).step_by(len){for k in 0..len/2{let (mut wr,mut wi)=self.roots[k*step];
    if inverse{wi=-wi;}let (ur,ui)=data[base+k];let (xr,xi)=data[base+k+len/2];
    let vr=xr*wr-xi*wi;let vi=xr*wi+xi*wr;
    data[base+k]=(ur+vr,ui+vi);data[base+k+len/2]=(ur-vr,ui-vi);}}
   len*=2;}
  if inverse{for v in data.iter_mut().take(n){v.0/=n as f32;v.1/=n as f32;}}}
 pub fn fft(&self,data:&mut [(f32,f32)]){self.transform(data,false);}
 pub fn ifft(&self,data:&mut [(f32,f32)]){self.transform(data,true);}
 pub fn magnitudes(&self,data:&[(f32,f32)])->Vec<f32>{data.iter().map(|(r,i)|(r*r+i*i).sqrt()).collect()}}
#[cfg(test)] mod tests{use super::*;#[test] fn roundtrip(){let p=FFTPlan::new(4);
 let mut d=vec![(1.0,0.0),(0.0,0.0),(0.0,0.0),(0.0,0.0)];p.fft(&mut d);
 assert!(d.iter().all(|(r,i)|(r-1.0).abs()<1e-5&&i.abs()<1e-5));p.ifft(&mut d);
 assert!((d[0].0-1.0).abs()<1e-5);}}
