//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/pyramid_region_tracker_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Pyramid KLT test: 100x100, 2x2 block (25,25) -> (+6,+5),
//! half_window 3; plain KLT must fail, 3-level pyramid succeeds
//! within 0.001.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/pyramid_region_tracker_test.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written-partial: KLT/pyramid stand-ins are compact reimplementations";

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

/// KLT stand-in (full version in klt_region_tracker_cc.rs).
#[derive(Clone, Copy, Debug)]
pub struct KltRegionTracker {
    pub half_window_size: i32, pub max_iterations: i32,
    pub min_determinant: f64, pub min_update_squared_distance: f64,
    pub sigma: f64,
}
impl Default for KltRegionTracker {
    fn default() -> Self {
        Self { half_window_size:4, max_iterations:16, min_determinant:1e-6,
               min_update_squared_distance:1e-6, sigma:0.9 }
    }
}
impl RegionTracker for KltRegionTracker {
    fn track(&self, image1:&FloatImage, image2:&FloatImage,
             x1:f64,y1:f64,x2:&mut f64,y2:&mut f64) -> bool {
        if !region_is_in_bounds(image1,x1,y1,self.half_window_size) { return false; }
        let g1 = blurred_image_and_derivatives(image1,self.sigma);
        let g2 = blurred_image_and_derivatives(image2,self.sigma);
        for _ in 0..self.max_iterations {
            if !region_is_in_bounds(image2,*x2,*y2,self.half_window_size) { return false; }
            let (mut gxx,mut gxy,mut gyy,mut ex,mut ey) = (0f32,0f32,0f32,0f32,0f32);
            for r in -self.half_window_size..=self.half_window_size {
                for c in -self.half_window_size..=self.half_window_size {
                    let i = g1.sample_linear(y1+r as f64,x1+c as f64,0);
                    let j = g2.sample_linear(*y2+r as f64,*x2+c as f64,0);
                    let gx = g2.sample_linear(*y2+r as f64,*x2+c as f64,1);
                    let gy = g2.sample_linear(*y2+r as f64,*x2+c as f64,2);
                    gxx+=gx*gx; gxy+=gx*gy; gyy+=gy*gy;
                    ex+=(i-j)*gx; ey+=(i-j)*gy;
                }
            }
            let det = gxx*gyy-gxy*gxy;
            let dx = (gyy*ex-gxy*ey)/det;
            let dy = (gxx*ey-gxy*ex)/det;
            *x2 += dx as f64; *y2 += dy as f64;
            if (det as f64) < self.min_determinant { return false; }
            if (dx*dx+dy*dy) as f64 < self.min_update_squared_distance { return true; }
        }
        false
    }
}

/// Pyramid stand-in (full version in pyramid_region_tracker_cc.rs).
pub struct PyramidRegionTracker {
    pub tracker: Box<dyn RegionTracker>, pub num_levels: i32,
}
impl PyramidRegionTracker {
    pub fn new(tracker: Box<dyn RegionTracker>, num_levels: i32) -> Self {
        Self { tracker, num_levels }
    }
}
impl RegionTracker for PyramidRegionTracker {
    fn track(&self, image1:&FloatImage, image2:&FloatImage,
             x1:f64,y1:f64,x2:&mut f64,y2:&mut f64) -> bool {
        *x2 /= 2f64.powi(self.num_levels);
        *y2 /= 2f64.powi(self.num_levels);
        let mut pyramid1 = vec![image1.clone()];
        let mut pyramid2 = vec![image2.clone()];
        for i in 1..self.num_levels as usize {
            pyramid1.push(pyramid1[i-1].downsample_by_2());
            pyramid2.push(pyramid2[i-1].downsample_by_2());
        }
        for i in (0..self.num_levels).rev() {
            let xx = x1/2f64.powi(i);
            let yy = y1/2f64.powi(i);
            *x2 *= 2.0; *y2 *= 2.0;
            let (mut xn,mut yn) = (*x2,*y2);
            if self.tracker.track(&pyramid1[i as usize],&pyramid2[i as usize],
                                  xx,yy,&mut xn,&mut yn) {
                *x2=xn; *y2=yn;
            } else if i==0 {
                return false;
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn track() {
        let mut image1 = FloatImage::new(100,100);
        let mut image2 = FloatImage::new(100,100);
        let (x1,y1) = (25usize,25usize);
        for dy in 0..2 { for dx in 0..2 { image1.set(y1+dy,x1+dx,1.0); } }
        let (x2,y2) = (x1+6,y1+5);
        for dy in 0..2 { for dx in 0..2 { image2.set(y2+dy,x2+dx,1.0); } }
        let half_window_size = 3;
        {
            let (mut xa,mut ya) = (x1 as f64,y1 as f64);
            let mut tracker = KltRegionTracker::default();
            tracker.half_window_size = half_window_size;
            assert!(!tracker.track(&image1,&image2,x1 as f64,y1 as f64,&mut xa,&mut ya));
        }
        {
            let (mut xa,mut ya) = (x1 as f64,y1 as f64);
            let mut klt = KltRegionTracker::default();
            klt.half_window_size = half_window_size;
            let tracker = PyramidRegionTracker::new(Box::new(klt),3);
            assert!(tracker.track(&image1,&image2,x1 as f64,y1 as f64,&mut xa,&mut ya));
            assert!((xa-x2 as f64).abs() < 0.001);
            assert!((ya-y2 as f64).abs() < 0.001);
        }
    }
}
