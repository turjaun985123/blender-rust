//! Rust port of `extern/audaspace/src/util/FFTPlan.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/FFTPlan.cpp";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: pocketfft backend replaced by in-place radix-2 Cooley-Tukey; non-power-of-two sizes unsupported";

pub const DEFAULT_N: usize = 4096;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Complex { pub re:f64, pub im:f64 }
impl Complex {
    pub fn new(re:f64,im:f64)->Self{ Self{re,im} }
    fn add(self,o:Self)->Self{ Self::new(self.re+o.re,self.im+o.im) }
    fn sub(self,o:Self)->Self{ Self::new(self.re-o.re,self.im-o.im) }
    fn mul(self,o:Self)->Self{ Self::new(self.re*o.re-self.im*o.im,self.re*o.im+self.im*o.re) }
    pub fn magnitude(self)->f64{ (self.re*self.re+self.im*self.im).sqrt() }
}
/// FFT plan for a fixed size (power of two). getBuffer/freeBuffer upstream
/// manage scratch; here buffers are owned Vec<Complex>.
pub struct FftPlan { size: usize }
impl FftPlan {
    pub fn new(size:usize)->Self{ assert!(size.is_power_of_two()&&size>0); Self{size} }
    pub fn get_size(&self)->usize{ self.size }
    pub fn get_buffer(&self)->Vec<Complex>{ vec![Complex::default();self.size] }
    pub fn free_buffer(&self,_buffer:Vec<Complex>){}
    fn transform(&self,data:&mut [Complex],inverse:bool){
        assert_eq!(data.len(),self.size);
        let n=self.size; let mut j=0usize;
        for i in 1..n { let mut bit=n>>1; while j&bit!=0 { j^=bit; bit>>=1; } j^=bit;
            if i<j { data.swap(i,j); } }
        let mut len=2;
        while len<=n {
            let ang=2.0*std::f64::consts::PI/len as f64*(if inverse {1.0} else {-1.0});
            let wlen=Complex::new(ang.cos(),ang.sin());
            for i in (0..n).step_by(len){
                let mut w=Complex::new(1.0,0.0);
                for k in 0..len/2 {
                    let u=data[i+k]; let v=data[i+k+len/2].mul(w);
                    data[i+k]=u.add(v); data[i+k+len/2]=u.sub(v); w=w.mul(wlen);
                }
            } len*=2;
        }
        if inverse { for c in data.iter_mut(){ c.re/=n as f64; c.im/=n as f64; } }
    }
    pub fn fft(&self,data:&mut [Complex]){ self.transform(data,false); }
    pub fn ifft(&self,data:&mut [Complex]){ self.transform(data,true); }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn roundtrip(){ let p=FftPlan::new(8); let mut d=p.get_buffer();
   d[0]=Complex::new(1.0,0.0); p.fft(&mut d);
   assert!(d.iter().all(|c|(c.magnitude()-1.0).abs()<1e-9));
   p.ifft(&mut d); assert!((d[0].re-1.0).abs()<1e-9); assert!(d[1].magnitude()<1e-9); } }
