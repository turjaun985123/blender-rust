//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/hybrid_region_tracker.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Hybrid tracker: coarse result seeds fine tracker; success iff
//! refinement shift < 2.0 px, result is the fine position.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/hybrid_region_tracker.cc";
pub const ORIGINAL_LINES: u32 = 69;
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

pub trait RegionTracker {
    fn track(&self, image1: &FloatImage, image2: &FloatImage,
             x1: f64, y1: f64, x2: &mut f64, y2: &mut f64) -> bool;
}
pub fn region_is_in_bounds(image: &FloatImage, x: f64, y: f64,
                           half_window_size: i32) -> bool {
    let min_x = x.floor() as i32 - half_window_size - 1;
    let min_y = y.floor() as i32 - half_window_size - 1;
    if min_x < 0 || min_y < 0 { return false; }
    let max_x = x.ceil() as i32 + half_window_size + 1;
    let max_y = y.ceil() as i32 + half_window_size + 1;
    max_x <= image.width as i32 && max_y <= image.height as i32
}

pub struct HybridRegionTracker {
    pub coarse_tracker: Box<dyn RegionTracker>,
    pub fine_tracker: Box<dyn RegionTracker>,
}
impl HybridRegionTracker {
    pub fn new(coarse: Box<dyn RegionTracker>, fine: Box<dyn RegionTracker>) -> Self {
        Self { coarse_tracker: coarse, fine_tracker: fine }
    }
}
impl RegionTracker for HybridRegionTracker {
    fn track(&self, image1: &FloatImage, image2: &FloatImage,
             x1: f64, y1: f64, x2: &mut f64, y2: &mut f64) -> bool {
        let (mut x2_coarse, mut y2_coarse) = (*x2,*y2);
        if !self.coarse_tracker.track(image1,image2,x1,y1,&mut x2_coarse,&mut y2_coarse) {
            return false;
        }
        let (mut x2_fine, mut y2_fine) = (x2_coarse,y2_coarse);
        if !self.fine_tracker.track(image1,image2,x1,y1,&mut x2_fine,&mut y2_fine) {
            return false;
        }
        let dx = x2_coarse-x2_fine;
        let dy = y2_coarse-y2_fine;
        if (dx*dx+dy*dy).sqrt() < 2.0 {
            *x2 = x2_fine; *y2 = y2_fine;
            true
        } else { false }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct ShiftTracker(f64,f64);
    impl RegionTracker for ShiftTracker {
        fn track(&self,_a:&FloatImage,_b:&FloatImage,x1:f64,y1:f64,
                 x2:&mut f64,y2:&mut f64) -> bool {
            *x2 = x1+self.0; *y2 = y1+self.1; true
        }
    }
    #[test]
    fn refinement_gate() {
        let img = FloatImage::new(10,10);
        let ok = HybridRegionTracker::new(
            Box::new(ShiftTracker(3.0,2.0)), Box::new(ShiftTracker(3.5,2.0)));
        let (mut x,mut y) = (0.0,0.0);
        assert!(ok.track(&img,&img,10.0,10.0,&mut x,&mut y));
        assert_eq!((x,y),(13.5,12.0));
        let bad = HybridRegionTracker::new(
            Box::new(ShiftTracker(3.0,2.0)), Box::new(ShiftTracker(6.0,2.0)));
        assert!(!bad.track(&img,&img,10.0,10.0,&mut x,&mut y));
    }
}
