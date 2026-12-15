//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/trklt_region_tracker.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Trklt tracker: trust-region KLT variant. With A=sum gI gI^T,
//! B=sum gI gJ^T, C=sum gJ gJ^T, R=sum I gI, S=sum J gI, V=sum I gJ,
//! W=sum J gJ, Di=B^-T: U=A Di C + lambda Di C - B/2,
//! e=(A+lambda I) Di (V-W) + (S-R)/2; solve U d = e.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/trklt_region_tracker.cc";
pub const ORIGINAL_LINES: u32 = 181;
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

#[derive(Clone, Copy, Debug)]
pub struct TrkltRegionTracker {
    pub half_window_size: i32, pub max_iterations: i32,
    pub min_determinant: f64, pub min_update_squared_distance: f64,
    pub sigma: f64, pub lambda: f64,
}
impl Default for TrkltRegionTracker {
    fn default() -> Self {
        Self { half_window_size:4, max_iterations:100, min_determinant:1e-6,
               min_update_squared_distance:1e-6, sigma:0.9, lambda:0.05 }
    }
}
type Mat2 = [[f32;2];2];
fn mat2_mul(a: &Mat2, b: &Mat2) -> Mat2 {
    [[a[0][0]*b[0][0]+a[0][1]*b[1][0], a[0][0]*b[0][1]+a[0][1]*b[1][1]],
     [a[1][0]*b[0][0]+a[1][1]*b[1][0], a[1][0]*b[0][1]+a[1][1]*b[1][1]]]
}
fn mat2_vec(a: &Mat2, v: [f32;2]) -> [f32;2] {
    [a[0][0]*v[0]+a[0][1]*v[1], a[1][0]*v[0]+a[1][1]*v[1]]
}
/// Returns (U, e) of the trust-region tracking equation.
pub fn compute_tracking_equation(grad1: &FloatImage, grad2: &FloatImage,
    x1: f64, y1: f64, x2: f64, y2: f64, half_width: i32, lambda: f64)
    -> (Mat2, [f32;2]) {
    let (mut a,mut b,mut c) = ([[0f32;2];2],[[0f32;2];2],[[0f32;2];2]);
    let (mut r,mut s,mut v,mut w) = ([0f32;2],[0f32;2],[0f32;2],[0f32;2]);
    for rr in -half_width..=half_width {
        for cc in -half_width..=half_width {
            let i_val = grad1.sample_linear(y1+rr as f64,x1+cc as f64,0);
            let j_val = grad2.sample_linear(y2+rr as f64,x2+cc as f64,0);
            let gi = [grad1.sample_linear(y1+rr as f64,x1+cc as f64,1),
                      grad1.sample_linear(y1+rr as f64,x1+cc as f64,2)];
            let gj = [grad2.sample_linear(y2+rr as f64,x2+cc as f64,1),
                      grad2.sample_linear(y2+rr as f64,x2+cc as f64,2)];
            for m in 0..2 { for n in 0..2 {
                a[m][n] += gi[m]*gi[n];
                b[m][n] += gi[m]*gj[n];
                c[m][n] += gj[m]*gj[n];
            } }
            for m in 0..2 {
                r[m] += i_val*gi[m];
                s[m] += j_val*gi[m];
                v[m] += i_val*gj[m];
                w[m] += j_val*gj[m];
            }
        }
    }
    // Di = inverse(B^T)
    let bt: Mat2 = [[b[0][0],b[1][0]],[b[0][1],b[1][1]]];
    let det = bt[0][0]*bt[1][1]-bt[0][1]*bt[1][0];
    let di: Mat2 = if det != 0.0 {
        [[bt[1][1]/det,-bt[0][1]/det],[-bt[1][0]/det,bt[0][0]/det]]
    } else { [[0.0;2];2] };
    let lambda = lambda as f32;
    let a_di_c = mat2_mul(&mat2_mul(&a,&di),&c);
    let di_c = mat2_mul(&di,&c);
    let mut u = [[0f32;2];2];
    for m in 0..2 { for n in 0..2 {
        u[m][n] = a_di_c[m][n] + lambda*di_c[m][n] - 0.5*b[m][n];
    } }
    let a_plus = [[a[0][0]+lambda,a[0][1]],[a[1][0],a[1][1]+lambda]];
    let vw = [v[0]-w[0], v[1]-w[1]];
    let term = mat2_vec(&mat2_mul(&a_plus,&di), vw);
    let e = [term[0] + 0.5*(s[0]-r[0]), term[1] + 0.5*(s[1]-r[1])];
    (u,e)
}
impl RegionTracker for TrkltRegionTracker {
    fn track(&self, image1: &FloatImage, image2: &FloatImage,
             x1: f64, y1: f64, x2: &mut f64, y2: &mut f64) -> bool {
        if !region_is_in_bounds(image1,x1,y1,self.half_window_size) {
            return false;
        }
        let grad1 = blurred_image_and_derivatives(image1,self.sigma);
        let grad2 = blurred_image_and_derivatives(image2,self.sigma);
        for _ in 0..self.max_iterations {
            if !region_is_in_bounds(image2,*x2,*y2,self.half_window_size) {
                return false;
            }
            let (u,e) = compute_tracking_equation(
                &grad1,&grad2,x1,y1,*x2,*y2,self.half_window_size,self.lambda);
            let det = u[0][0]*u[1][1]-u[0][1]*u[1][0];
            let d = if det != 0.0 {
                [(u[1][1]*e[0]-u[0][1]*e[1])/det,
                 (-u[1][0]*e[0]+u[0][0]*e[1])/det]
            } else { [0.0,0.0] };
            *x2 += d[0] as f64;
            *y2 += d[1] as f64;
            if (det as f64).abs() < self.min_determinant {
                return false;
            }
            if (d[0]*d[0]+d[1]*d[1]) as f64 < self.min_update_squared_distance {
                return true;
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_upstream() {
        let t = TrkltRegionTracker::default();
        assert_eq!(t.max_iterations,100);
        assert_eq!(t.lambda,0.05);
    }
    #[test]
    fn flat_image_fails() {
        let image = FloatImage::new(51,51);
        let (mut x,mut y) = (25.0,25.0);
        assert!(!TrkltRegionTracker::default()
            .track(&image,&image,25.0,25.0,&mut x,&mut y));
    }
}
