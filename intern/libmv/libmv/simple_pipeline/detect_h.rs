//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/detect.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Feature/DetectOptions declarations. Defaults are defined in detect.cc upstream
//! (HARRIS, margin 0, min_distance 120, fast_min_trackness 128,
//! moravec_max_count 0, no pattern, harris_threshold 1e-5) and are
//! reproduced in `Default` here; the detector itself is in detect_cc.rs.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/detect.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";

pub type Ubyte = u8;

/// Stand-in for libmv `FloatImage` (row-major, channel-interleaved).
#[derive(Clone, Debug)]
pub struct FloatImage { pub width: usize, pub height: usize, pub channels: usize, pub data: Vec<f32> }
impl FloatImage {
    pub fn new(width: usize, height: usize) -> Self { Self::with_channels(width,height,1) }
    pub fn with_channels(width: usize, height: usize, channels: usize) -> Self {
        Self { width, height, channels, data: vec![0.0; width*height*channels] }
    }
    pub fn fill(&mut self, v: f32) { for d in &mut self.data { *d=v; } }
    pub fn at(&self, y: usize, x: usize) -> f32 { self.data[(y*self.width+x)*self.channels] }
    pub fn set(&mut self, y: usize, x: usize, v: f32) { self.data[(y*self.width+x)*self.channels]=v; }
    pub fn at_c(&self, y: usize, x: usize, c: usize) -> f32 { self.data[(y*self.width+x)*self.channels+c] }
    pub fn set_c(&mut self, y: usize, x: usize, c: usize, v: f32) { self.data[(y*self.width+x)*self.channels+c]=v; }
    /// Bilinear sample, clamped to the border (libmv SampleLinear stand-in).
    pub fn sample_linear(&self, y: f64, x: f64, c: usize) -> f32 {
        if self.width==0 || self.height==0 { return 0.0; }
        let x=x.clamp(0.0,(self.width-1) as f64); let y=y.clamp(0.0,(self.height-1) as f64);
        let (x0,y0)=(x.floor() as usize, y.floor() as usize);
        let (x1,y1)=((x0+1).min(self.width-1),(y0+1).min(self.height-1));
        let (fx,fy)=((x-x0 as f64) as f32,(y-y0 as f64) as f32);
        let top=self.at_c(y0,x0,c)*(1.0-fx)+self.at_c(y0,x1,c)*fx;
        let bot=self.at_c(y1,x0,c)*(1.0-fx)+self.at_c(y1,x1,c)*fx;
        top*(1.0-fy)+bot*fy
    }
    pub fn to_grayscale(&self) -> FloatImage {
        if self.channels==1 { return self.clone(); }
        let mut out=FloatImage::new(self.width,self.height);
        for i in 0..self.width*self.height {
            let mut s=0.0; for c in 0..self.channels.min(3) { s+=self.data[i*self.channels+c]; }
            out.data[i]=s/self.channels.min(3) as f32;
        }
        out
    }
    /// 2x box downsample of every channel (DownsampleChannelsBy2 stand-in).
    pub fn downsample_by_2(&self) -> FloatImage {
        let (w,h)=((self.width+1)/2,(self.height+1)/2);
        let mut out=FloatImage::with_channels(w,h,self.channels);
        for y in 0..h { for x in 0..w { for c in 0..self.channels {
            let mut s=0.0; let mut n=0.0;
            for dy in 0..2 { for dx in 0..2 {
                let (sx,sy)=(2*x+dx,2*y+dy);
                if sx<self.width && sy<self.height { s+=self.at_c(sy,sx,c); n+=1.0; }
            } }
            out.set_c(y,x,c,s/n);
        } } }
        out
    }
}
fn gaussian_kernel(sigma: f64) -> Vec<f64> {
    let radius=((3.0*sigma).ceil() as i32).max(1);
    let mut k:Vec<f64>=(-radius..=radius).map(|i| (-(i*i) as f64/(2.0*sigma*sigma)).exp()).collect();
    let sum:f64=k.iter().sum(); for v in &mut k { *v/=sum; } k
}
pub fn convolve_gaussian(image:&FloatImage, sigma:f64)->FloatImage{
    let k=gaussian_kernel(sigma); let radius=(k.len()/2) as i32;
    let mut tmp=FloatImage::with_channels(image.width,image.height,image.channels);
    let mut out=FloatImage::with_channels(image.width,image.height,image.channels);
    for y in 0..image.height as i32 { for x in 0..image.width as i32 { for c in 0..image.channels {
        let mut s=0.0;
        for (i,&w) in k.iter().enumerate() {
            let sx=(x+i as i32-radius).clamp(0,image.width as i32-1);
            s+=w*image.at_c(y as usize,sx as usize,c) as f64;
        }
        tmp.set_c(y as usize,x as usize,c,s as f32);
    } } }
    for y in 0..image.height as i32 { for x in 0..image.width as i32 { for c in 0..image.channels {
        let mut s=0.0;
        for (i,&w) in k.iter().enumerate() {
            let sy=(y+i as i32-radius).clamp(0,image.height as i32-1);
            s+=w*tmp.at_c(sy as usize,x as usize,c) as f64;
        }
        out.set_c(y as usize,x as usize,c,s as f32);
    } } }
    out
}
/// Blurred image plus x/y derivatives as 3 channels
/// (BlurredImageAndDerivativesChannels stand-in; central differences).
pub fn blurred_image_and_derivatives(image:&FloatImage, sigma:f64)->FloatImage{
    let gray=image.to_grayscale();
    let blurred=convolve_gaussian(&gray,sigma);
    let mut out=FloatImage::with_channels(image.width,image.height,3);
    for y in 0..image.height { for x in 0..image.width {
        out.set_c(y,x,0,blurred.at(y,x));
        let xm=x.saturating_sub(1); let xp=(x+1).min(image.width-1);
        let ym=y.saturating_sub(1); let yp=(y+1).min(image.height-1);
        out.set_c(y,x,1,(blurred.at(y,xp)-blurred.at(y,xm))*0.5);
        out.set_c(y,x,2,(blurred.at(yp,x)-blurred.at(ym,x))*0.5);
    } }
    out
}
pub fn pearson_correlation(a:&[f64], b:&[f64])->f64{
    let n=a.len().min(b.len()) as f64;
    if n==0.0 { return 0.0; }
    let (ma,mb)=(a.iter().sum::<f64>()/n, b.iter().sum::<f64>()/n);
    let (mut cov,mut va,mut vb)=(0.0,0.0,0.0);
    for i in 0..a.len().min(b.len()) { cov+=(a[i]-ma)*(b[i]-mb); va+=(a[i]-ma).powi(2); vb+=(b[i]-mb).powi(2); }
    if va<=0.0 || vb<=0.0 { return 0.0; }
    cov/(va*vb).sqrt()
}

/// 2D location of a detected feature, in pixels from the top-left corner.
/// `score`: higher means better trackable within one Detect() result
/// (absolute scale depends on the detector). `size`: approximate feature
/// size in pixels (a 5x5 region has size 5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feature { pub x: f32, pub y: f32, pub score: f32, pub size: f32 }
impl Feature {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y, score: 0.0, size: 0.0 } }
    pub fn with_score_size(x: f32, y: f32, score: f32, size: f32) -> Self {
        Self { x, y, score, size }
    }
}
impl std::fmt::Display for Feature {
    /// Upstream operator<< format.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "x: {}, y: {}, score: {}, size: {}", self.x, self.y, self.score, self.size)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorType { Fast, Moravec, Harris }
#[derive(Clone, Debug)]
pub struct DetectOptions {
    pub detector_type: DetectorType,
    /// Margin in pixels from the image boundary; no features inside it.
    pub margin: i32,
    /// Minimal distance between detected features.
    pub min_distance: i32,
    /// Minimum score to add a feature; FAST only.
    pub fast_min_trackness: i32,
    /// Maximum count to detect; MORAVEC only.
    pub moravec_max_count: i32,
    /// Optional 16x16 byte patch; MORAVEC keeps only similar features.
    pub moravec_pattern: Option<Box<[u8; 256]>>,
    /// Harris function threshold to add a feature.
    pub harris_threshold: f64,
}
impl Default for DetectOptions {
    fn default() -> Self {
        Self { detector_type: DetectorType::Harris, margin: 0, min_distance: 120,
               fast_min_trackness: 128, moravec_max_count: 0,
               moravec_pattern: None, harris_threshold: 1e-5 }
    }
}
/// Signature of upstream `Detect` (implemented in detect_cc.rs).
/// Image may have 1-4 channels; converted to grayscale if needed.
pub type DetectFn = fn(&FloatImage, &DetectOptions, &mut Vec<Feature>);
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_upstream_ctor() {
        let o = DetectOptions::default();
        assert_eq!(o.detector_type, DetectorType::Harris);
        assert_eq!((o.margin, o.min_distance, o.fast_min_trackness, o.moravec_max_count), (0, 120, 128, 0));
        assert_eq!(o.harris_threshold, 1e-5);
        assert!(o.moravec_pattern.is_none());
    }
    #[test]
    fn feature_display() {
        assert_eq!(format!("{}", Feature::with_score_size(1.0,2.0,3.0,5.0)),
                   "x: 1, y: 2, score: 3, size: 5");
    }
}
