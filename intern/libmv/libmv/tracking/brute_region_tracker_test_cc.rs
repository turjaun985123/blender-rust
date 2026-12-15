//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/brute_region_tracker_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Brute tracker test (upstream TEST suite is misnamed
//! KltRegionTracker): 51x51, point (25,25) -> (+3,+2), tol 0.001.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/brute_region_tracker_test.cc";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial: brute tracker stand-in is a compact SAD search";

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
pub fn region_is_in_bounds(image: &FloatImage, x: f64, y: f64, hw: i32) -> bool {
    x.floor() as i32 - hw - 1 >= 0 && y.floor() as i32 - hw - 1 >= 0
        && x.ceil() as i32 + hw + 1 <= image.width as i32
        && y.ceil() as i32 + hw + 1 <= image.height as i32
}

/// Brute stand-in: exhaustive SAD over blurred images (sigma 0.9),
/// Pearson correlation gate 0.78 (full version in brute cc).
#[derive(Clone, Copy, Debug)]
pub struct BruteRegionTracker { pub half_window_size: i32, pub minimum_correlation: f64 }
impl Default for BruteRegionTracker {
    fn default() -> Self { Self { half_window_size:4, minimum_correlation:0.78 } }
}
impl RegionTracker for BruteRegionTracker {
    fn track(&self, image1:&FloatImage, image2:&FloatImage,
             x1:f64,y1:f64,x2:&mut f64,y2:&mut f64) -> bool {
        if !region_is_in_bounds(image1,x1,y1,self.half_window_size) { return false; }
        let g1 = blurred_image_and_derivatives(image1,0.9);
        let g2 = blurred_image_and_derivatives(image2,0.9);
        let hw = self.half_window_size;
        let pattern: Vec<u8> = (-hw..=hw).flat_map(|r| (-hw..=hw).map(move |c|
            (g1.sample_linear(y1+r as f64,x1+c as f64,0)*255.0) as u8)).collect();
        let width = (2*hw+1) as usize;
        let (mut best,mut bx,mut by) = (i32::MAX,0usize,0usize);
        for i in 0..image2.height-width {
            for j in 0..image2.width-width {
                let mut sad = 0i32;
                for r in 0..width { for c in 0..width {
                    sad += (pattern[r*width+c] as i32
                        - (g2.at(i+r,j+c)*255.0) as i32).abs();
                } }
                if sad < best { best=sad; bx=j; by=i; }
            }
        }
        *x2 = bx as f64 + hw as f64;
        *y2 = by as f64 + hw as f64;
        if self.minimum_correlation <= 0.0 { return true; }
        let sample = |g:&FloatImage,x:f64,y:f64| -> Vec<f64> {
            (-hw..=hw).flat_map(|r| (-hw..=hw).flat_map(move |c|
                (0..3).map(move |ch| g.sample_linear(y+r as f64,x+c as f64,ch) as f64)))
                .collect()
        };
        pearson_correlation(&sample(&g1,x1,y1),&sample(&g2,*x2,*y2))
            >= self.minimum_correlation
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn track() {
        let mut image1 = FloatImage::new(51,51);
        let mut image2 = FloatImage::new(51,51);
        let (x0,y0,dx,dy) = (25,25,3,2);
        image1.set(y0,x0,1.0);
        image2.set(y0+dy,x0+dx,1.0);
        let (mut x1,mut y1) = (x0 as f64,y0 as f64);
        let tracker = BruteRegionTracker::default();
        assert!(tracker.track(&image1,&image2,x0 as f64,y0 as f64,&mut x1,&mut y1));
        assert!((x1-(x0+dx) as f64).abs() < 0.001);
        assert!((y1-(y0+dy) as f64).abs() < 0.001);
    }
}
