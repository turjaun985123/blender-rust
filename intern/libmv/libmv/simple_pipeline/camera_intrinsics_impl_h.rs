//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/camera_intrinsics_impl.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! LookupWarpGrid template implementation: fixed-point (1/256) bilinear
//! warp grid with overscan, cached until size/overscan changes.
//! DistortBuffer warps with the invert function and vice versa
//! (upstream naming), channels asserted 1..=4.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/camera_intrinsics_impl.h";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: parallel_for rows executed serially; pixel type fixed to f32";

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

/// Stand-in intrinsics used by the warp functions (polynomial model).
#[derive(Clone, Copy, Debug)]
pub struct CameraIntrinsicsStandin {
    pub image_width: i32, pub image_height: i32,
    pub focal_length_x: f64, pub focal_length_y: f64,
    pub principal_point_x: f64, pub principal_point_y: f64,
    pub k1: f64, pub k2: f64, pub k3: f64, pub p1: f64, pub p2: f64,
}
impl CameraIntrinsicsStandin {
    pub fn apply_intrinsics(&self, x: f64, y: f64) -> [f64;2] {
        let r2 = x*x + y*y;
        let c = 1.0 + self.k1*r2 + self.k2*r2*r2 + self.k3*r2*r2*r2;
        let xd = x*c + 2.0*self.p1*x*y + self.p2*(r2 + 2.0*x*x);
        let yd = y*c + 2.0*self.p2*x*y + self.p1*(r2 + 2.0*y*y);
        [self.focal_length_x*xd + self.principal_point_x,
         self.focal_length_y*yd + self.principal_point_y]
    }
    pub fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> [f64;2] {
        let mut u = [(image_x-self.principal_point_x)/self.focal_length_x,
                     (image_y-self.principal_point_y)/self.focal_length_y];
        for _ in 0..50 {
            let f = self.apply_intrinsics(u[0], u[1]);
            let r = [f[0]-image_x, f[1]-image_y];
            if r[0]*r[0]+r[1]*r[1] < 1e-24 { break; }
            let h = 1e-7;
            let fx = self.apply_intrinsics(u[0]+h, u[1]);
            let fy = self.apply_intrinsics(u[0], u[1]+h);
            let (a,b) = ((fx[0]-f[0])/h, (fy[0]-f[0])/h);
            let (c,d) = ((fx[1]-f[1])/h, (fy[1]-f[1])/h);
            let det = a*d - b*c;
            if det == 0.0 { break; }
            u[0] -= ( d*r[0] - b*r[1])/det;
            u[1] -= (-c*r[0] + a*r[1])/det;
        }
        u
    }
    pub fn image_space_to_normalized(&self, x: f64, y: f64) -> [f64;2] {
        [(x-self.principal_point_x)/self.focal_length_x,
         (y-self.principal_point_y)/self.focal_length_y]
    }
    pub fn normalized_to_image_space(&self, x: f64, y: f64) -> [f64;2] {
        [x*self.focal_length_x + self.principal_point_x,
         y*self.focal_length_y + self.principal_point_y]
    }
}
/// ApplyIntrinsicsFunction: image -> normalized (pinhole) -> distorted.
pub fn apply_intrinsics_warp(i: &CameraIntrinsicsStandin, x: f64, y: f64) -> [f64;2] {
    let n = i.image_space_to_normalized(x, y);
    i.apply_intrinsics(n[0], n[1])
}
/// InvertIntrinsicsFunction: image -> undistorted normalized -> image.
pub fn invert_intrinsics_warp(i: &CameraIntrinsicsStandin, x: f64, y: f64) -> [f64;2] {
    let n = i.invert_intrinsics(x, y);
    i.normalized_to_image_space(n[0], n[1])
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WarpOffset { pub ix: i16, pub iy: i16, pub fx: u8, pub fy: u8 }

/// Cached fixed-point warp grid (upstream internal::LookupWarpGrid).
#[derive(Clone, Debug, Default)]
pub struct LookupWarpGrid {
    offset: Option<Vec<WarpOffset>>,
    width: usize, height: usize, overscan: f64,
}
impl LookupWarpGrid {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) { self.offset = None; }
    fn compute<F: Fn(&CameraIntrinsicsStandin,f64,f64)->[f64;2]>(
        &mut self, intrinsics: &CameraIntrinsicsStandin,
        width: usize, height: usize, overscan: f64, warp: F) {
        let w = width as f64/(1.0+overscan);
        let h = height as f64/(1.0+overscan);
        let aspx = w/intrinsics.image_width as f64;
        let aspy = h/intrinsics.image_height as f64;
        let mut offsets = vec![WarpOffset::default(); width*height];
        for y in 0..height { for x in 0..width {
            let src_x = (x as f64 - 0.5*overscan*w)/aspx;
            let src_y = (y as f64 - 0.5*overscan*h)/aspy;
            let [mut warp_x, mut warp_y] = warp(intrinsics, src_x, src_y);
            warp_x = warp_x*aspx + 0.5*overscan*w;
            warp_y = warp_y*aspy + 0.5*overscan*h;
            let (mut ix, mut iy) = (warp_x as i32, warp_y as i32);
            let (mut fx, mut fy) = (((warp_x-ix as f64)*256.0).round() as i32,
                                    ((warp_y-iy as f64)*256.0).round() as i32);
            if fx == 256 { fx = 0; ix += 1; }
            if fy == 256 { fy = 0; iy += 1; }
            if ix < 0 { ix = 0; fx = 0; }
            if iy < 0 { iy = 0; fy = 0; }
            if ix >= width as i32 - 2 { ix = width as i32 - 2; }
            if iy >= height as i32 - 2 { iy = height as i32 - 2; }
            offsets[y*width+x] = WarpOffset {
                ix: (ix - x as i32) as i16, iy: (iy - y as i32) as i16,
                fx: fx as u8, fy: fy as u8 };
        } }
        self.offset = Some(offsets);
    }
    pub fn update<F: Fn(&CameraIntrinsicsStandin,f64,f64)->[f64;2]>(
        &mut self, intrinsics: &CameraIntrinsicsStandin,
        width: usize, height: usize, overscan: f64, warp: F) {
        if self.width != width || self.height != height || self.overscan != overscan {
            self.reset();
        }
        if self.offset.is_none() {
            self.compute(intrinsics, width, height, overscan, warp);
        }
        self.width = width; self.height = height; self.overscan = overscan;
    }
    /// Bilinear resample with 1/256 fixed-point weights (integer math
    /// upstream; f32 arithmetic here gives the same weights).
    pub fn apply(&self, input: &[f32], width: usize, height: usize,
                 channels: usize, output: &mut [f32]) {
        let offsets = self.offset.as_ref().expect("grid not computed");
        for y in 0..height { for x in 0..width {
            let o = offsets[y*width+x];
            let sx = (x as i32 + o.ix as i32) as usize;
            let sy = (y as i32 + o.iy as i32) as usize;
            let base = (sy*width + sx)*channels;
            for i in 0..channels {
                let s00 = input[base+i] as f64;
                let s10 = input[base+channels+i] as f64;
                let s01 = input[base+width*channels+i] as f64;
                let s11 = input[base+width*channels+channels+i] as f64;
                let (fx, fy) = (o.fx as f64, o.fy as f64);
                output[(y*width+x)*channels+i] =
                    (((s00*(256.0-fx) + s10*fx)*(256.0-fy)
                    + (s01*(256.0-fx) + s11*fx)*fy)/(256.0*256.0)) as f32;
            }
        } }
    }
}

/// Distort/undistort buffer pair with cached grids (upstream members
/// distort_/undistort_ of CameraIntrinsics).
#[derive(Clone, Debug, Default)]
pub struct BufferWarper { distort: LookupWarpGrid, undistort: LookupWarpGrid }
impl BufferWarper {
    pub fn new() -> Self { Self::default() }
    pub fn distort_buffer(&mut self, intrinsics: &CameraIntrinsicsStandin,
        input: &[f32], width: usize, height: usize, overscan: f64,
        channels: usize, output: &mut [f32]) {
        assert!((1..=4).contains(&channels));
        self.distort.update(intrinsics, width, height, overscan, invert_intrinsics_warp);
        self.distort.apply(input, width, height, channels, output);
    }
    pub fn undistort_buffer(&mut self, intrinsics: &CameraIntrinsicsStandin,
        input: &[f32], width: usize, height: usize, overscan: f64,
        channels: usize, output: &mut [f32]) {
        assert!((1..=4).contains(&channels));
        self.undistort.update(intrinsics, width, height, overscan, apply_intrinsics_warp);
        self.undistort.apply(input, width, height, channels, output);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_warp_is_exact() {
        let intr = CameraIntrinsicsStandin { image_width: 101, image_height: 101,
            focal_length_x: 10.0, focal_length_y: 10.0,
            principal_point_x: 50.5, principal_point_y: 50.5,
            k1:0.0,k2:0.0,k3:0.0,p1:0.0,p2:0.0 };
        let input: Vec<f32> = (0..101*101).map(|i| (i%7) as f32).collect();
        let mut output = vec![0.0f32; 101*101];
        BufferWarper::new().distort_buffer(&intr,&input,101,101,0.0,1,&mut output);
        // Border column/row clamps to width-2 upstream; interior exact.
        for y in 0..100 { for x in 0..100 {
            assert_eq!(input[y*101+x], output[y*101+x]);
        } }
    }
}
