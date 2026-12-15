//! Rust port of `extern/audaspace/src/respec/filter_design.py`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/filter_design.py";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written-partial: matplotlib visualisation plots not ported; coefficient design maths and C-table formatting implemented";

/// Design script for JOS resampler coefficients: windowed sinc with a
/// Kaiser window. Presets documented upstream: high Nz=136 L=2304 B=16,
/// medium Nz=42 L=500 freq=0.916636 B=12, low Nz=16 L=128 freq=0.834068 B=10.
#[derive(Clone,Copy,Debug,PartialEq)] pub struct FilterPreset { pub name:&'static str, pub l:usize, pub nz:f64, pub beta:f64 }
pub const HIGH: FilterPreset = FilterPreset{name:"high",l:2304,nz:136.0,beta:16.0};
pub const MEDIUM: FilterPreset = FilterPreset{name:"medium",l:500,nz:42.0,beta:12.0};
pub const LOW: FilterPreset = FilterPreset{name:"low",l:128,nz:16.0,beta:10.0};
impl FilterPreset {
    /// Cutoff as fraction of Nyquist: Nz/(Nz+B/pi), as in the script.
    pub fn freq(&self)->f64{ self.nz/(self.nz+self.beta/std::f64::consts::PI) }
    pub fn len(&self)->usize{ (self.l as f64*self.nz) as usize }
}
fn bessel_i0(x:f64)->f64{ let mut s=1.0; let mut t=1.0; let y=x*x/4.0; for k in 1..60 { t*=y/((k*k) as f64); s+=t; if t<1e-18*s {break;} } s }
/// y = freq*sinc(freq*t) * kaiser(t/Nz) for t = 0, 1/L, ..., Nz.
pub fn design(p:FilterPreset)->Vec<f64>{
    let freq=p.freq(); let nz=p.nz/freq; let n=(nz*p.l as f64) as usize;
    (0..=n).map(|i|{ let t=i as f64/p.l as f64; let x=t/nz;
        let sinc=if (freq*t).abs()<1e-12 {1.0} else {(std::f64::consts::PI*freq*t).sin()/(std::f64::consts::PI*freq*t)};
        freq*sinc*bessel_i0(p.beta*(1.0-x*x).max(0.0).sqrt())/bessel_i0(p.beta) }).collect()
}
/// Format as the C++ table the script prints (10 values per line).
pub fn format_cpp_table(p:FilterPreset,coeffs:&[f64])->String{
    let mut s=format!("const int JOSResampleReader::m_len_{} = {};\nconst int JOSResampleReader::m_L_{} = {};\nconst float JOSResampleReader::m_coeff_{}[{}] = {{\n",
        p.name,p.len(),p.name,p.l,p.name,coeffs.len());
    for (i,v) in coeffs.iter().enumerate(){ s+=&format!("{v:.9e}f, "); if (i+1)%10==0 { s+="\n"; } }
    s+="};\n"; s
}
/// Magnitude response in dB at normalised frequency f (0..1 = Nyquist),
/// via direct DFT of the symmetric full filter — replaces the FFT plot data.
pub fn magnitude_db(coeffs:&[f64],l:usize,f:f64)->f64{
    let mut re=coeffs[0]; let mut im=0.0;
    for (i,&c) in coeffs.iter().enumerate().skip(1){
        let ph=std::f64::consts::PI*f*(i as f64/l as f64);
        re+=2.0*c*ph.cos(); im-=2.0*c*ph.sin();
    } 20.0*((re*re+im*im).sqrt()/l as f64).max(1e-12).log10()
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn presets(){ assert!((MEDIUM.freq()-0.9166).abs()<0.001); assert_eq!(MEDIUM.len(),21000); assert_eq!(LOW.len(),2048); }
 #[test] fn design_shape(){ let y=design(LOW); assert!(y[0]>0.8); assert!(y[y.len()-1].abs()<0.01);
   assert!(magnitude_db(&y,LOW.l,0.0).abs()<1.0); assert!(magnitude_db(&y,LOW.l,1.0)<-40.0); } }
