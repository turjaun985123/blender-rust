//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/track_region.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! TrackRegion options/result declarations. Defaults (from cc ctor):
//! FORWARD, TRANSLATION, minimum_correlation 0, max_iterations 20,
//! use_esm true, use_brute_initialization true,
//! use_normalized_intensities false, sigma 0.9, num_extra_points 0,
//! regularization 0, corner tolerance 0.005, no mask.
//! NOTE attempt_refine_before_brute is NOT initialized by the
//! upstream constructor; defaulted false here.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/track_region.h";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackDirection { Forward, Backward }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackMode {
    Translation, TranslationRotation, TranslationScale,
    TranslationRotationScale, Affine, Homography,
}
impl TrackMode {
    /// Warp parameter counts (upstream NUM_PARAMETERS).
    pub fn num_parameters(&self) -> usize {
        match self {
            TrackMode::Translation => 2,
            TrackMode::TranslationRotation => 3,
            TrackMode::TranslationScale => 3,
            TrackMode::TranslationRotationScale => 4,
            TrackMode::Affine => 6,
            TrackMode::Homography => 8,
        }
    }
}
#[derive(Clone, Debug)]
pub struct TrackRegionOptions {
    pub direction: TrackDirection,
    pub mode: TrackMode,
    pub minimum_correlation: f64,
    pub max_iterations: i32,
    pub use_esm: bool,
    pub use_brute_initialization: bool,
    pub attempt_refine_before_brute: bool,
    pub use_normalized_intensities: bool,
    pub sigma: f64,
    pub num_extra_points: i32,
    pub regularization_coefficient: f64,
    pub minimum_corner_shift_tolerance_pixels: f64,
    pub image1_mask: Option<FloatImage>,
}
impl Default for TrackRegionOptions {
    fn default() -> Self {
        Self { direction: TrackDirection::Forward,
               mode: TrackMode::Translation,
               minimum_correlation: 0.0, max_iterations: 20,
               use_esm: true, use_brute_initialization: true,
               attempt_refine_before_brute: false,
               use_normalized_intensities: false, sigma: 0.9,
               num_extra_points: 0, regularization_coefficient: 0.0,
               minimum_corner_shift_tolerance_pixels: 0.005,
               image1_mask: None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackTermination {
    Convergence, NoConvergence, Failure,
    SourceOutOfBounds, DestinationOutOfBounds, FellOutOfBounds,
    InsufficientCorrelation, InsufficientPatternArea, ConfigurationError,
}
#[derive(Clone, Copy, Debug)]
pub struct TrackRegionResult {
    pub termination: TrackTermination,
    pub num_iterations: i32,
    pub correlation: f64,
    pub used_brute_translation_initialization: bool,
}
impl Default for TrackRegionResult {
    fn default() -> Self {
        Self { termination: TrackTermination::Failure, num_iterations: 0,
               correlation: 0.0, used_brute_translation_initialization: false }
    }
}
impl TrackRegionResult {
    pub fn is_usable(&self) -> bool {
        matches!(self.termination,
                 TrackTermination::Convergence | TrackTermination::NoConvergence)
    }
}
/// Signature of upstream TrackRegion: quad corners x1/y1 (4 +
/// num_extra_points) tracked into x2/y2 (initial guess in, result out).
pub type TrackRegionFn = fn(&FloatImage,&FloatImage,&[f64],&[f64],
                            &TrackRegionOptions,&mut [f64],&mut [f64],
                            &mut TrackRegionResult);
/// Signature of upstream SamplePlanarPatch.
pub type SamplePlanarPatchFn = fn(&FloatImage,&[f64],&[f64],usize,usize,
                                  Option<&FloatImage>,&mut FloatImage)
                                  -> Option<[f64;2]>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_parameter_counts() {
        let o = TrackRegionOptions::default();
        assert_eq!(o.max_iterations, 20);
        assert_eq!(o.sigma, 0.9);
        assert_eq!(o.minimum_corner_shift_tolerance_pixels, 0.005);
        assert_eq!(TrackMode::Homography.num_parameters(), 8);
        assert!(TrackRegionResult{termination:TrackTermination::Convergence,
            ..Default::default()}.is_usable());
        assert!(!TrackRegionResult::default().is_usable());
    }
}
