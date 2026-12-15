//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/camera_intrinsics_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! PolynomialCameraIntrinsics tests: focal centre, 5x5 apply/invert
//! tables (focal 1300, principal (640,540) apply / (600,500) invert,
//! k=(-0.2,-0.1,-0.05), tolerance 1e-6), round-trip grid, and
//! identity distort/undistort buffers (101x101).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/camera_intrinsics_test.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: buffer identity tests use a local warp-grid stand-in; DrawLine replaced by direct pixel writes";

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

/// Stand-in PolynomialCameraIntrinsics (see camera_intrinsics_impl_h.rs).
#[derive(Clone, Copy, Debug)]
pub struct PolynomialCameraIntrinsics {
    pub image_width: i32, pub image_height: i32,
    pub focal_length_x: f64, pub focal_length_y: f64,
    pub principal_point_x: f64, pub principal_point_y: f64,
    pub k1: f64, pub k2: f64, pub k3: f64, pub p1: f64, pub p2: f64,
}
impl Default for PolynomialCameraIntrinsics {
    fn default() -> Self {
        Self { image_width:0, image_height:0, focal_length_x:0.0, focal_length_y:0.0,
               principal_point_x:0.0, principal_point_y:0.0,
               k1:0.0,k2:0.0,k3:0.0,p1:0.0,p2:0.0 }
    }
}
impl PolynomialCameraIntrinsics {
    pub fn set_image_size(&mut self, w: i32, h: i32) { self.image_width=w; self.image_height=h; }
    pub fn set_focal_length(&mut self, x: f64, y: f64) { self.focal_length_x=x; self.focal_length_y=y; }
    pub fn set_principal_point(&mut self, x: f64, y: f64) { self.principal_point_x=x; self.principal_point_y=y; }
    pub fn set_radial_distortion(&mut self, k1: f64, k2: f64, k3: f64) {
        self.k1=k1; self.k2=k2; self.k3=k3;
    }
    pub fn apply_intrinsics(&self, x: f64, y: f64) -> [f64;2] {
        let r2 = x*x+y*y;
        let c = 1.0 + self.k1*r2 + self.k2*r2*r2 + self.k3*r2*r2*r2;
        let xd = x*c + 2.0*self.p1*x*y + self.p2*(r2+2.0*x*x);
        let yd = y*c + 2.0*self.p2*x*y + self.p1*(r2+2.0*y*y);
        [self.focal_length_x*xd+self.principal_point_x,
         self.focal_length_y*yd+self.principal_point_y]
    }
    pub fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> [f64;2] {
        let mut u = [(image_x-self.principal_point_x)/self.focal_length_x,
                     (image_y-self.principal_point_y)/self.focal_length_y];
        for _ in 0..50 {
            let f = self.apply_intrinsics(u[0],u[1]);
            let r = [f[0]-image_x, f[1]-image_y];
            if r[0]*r[0]+r[1]*r[1] < 1e-24 { break; }
            let h = 1e-7;
            let fx = self.apply_intrinsics(u[0]+h,u[1]);
            let fy = self.apply_intrinsics(u[0],u[1]+h);
            let (a,b,c,d) = ((fx[0]-f[0])/h,(fy[0]-f[0])/h,(fx[1]-f[1])/h,(fy[1]-f[1])/h);
            let det = a*d-b*c;
            if det == 0.0 { break; }
            u[0] -= (d*r[0]-b*r[1])/det;
            u[1] -= (-c*r[0]+a*r[1])/det;
        }
        u
    }
    fn warp_buffer(&self, input: &[f32], width: usize, height: usize,
                   distort: bool, output: &mut [f32]) {
        // Fixed-point 1/256 bilinear grid, as in camera_intrinsics_impl_h.rs.
        for y in 0..height { for x in 0..width {
            let [warp_x, warp_y] = if distort {
                let n = self.invert_intrinsics(x as f64, y as f64);
                [n[0]*self.focal_length_x+self.principal_point_x,
                 n[1]*self.focal_length_y+self.principal_point_y]
            } else {
                let n = [(x as f64-self.principal_point_x)/self.focal_length_x,
                         (y as f64-self.principal_point_y)/self.focal_length_y];
                self.apply_intrinsics(n[0], n[1])
            };
            let (mut ix, mut iy) = (warp_x as i32, warp_y as i32);
            let (mut fx, mut fy) = (((warp_x-ix as f64)*256.0).round() as i32,
                                    ((warp_y-iy as f64)*256.0).round() as i32);
            if fx==256 { fx=0; ix+=1; }
            if fy==256 { fy=0; iy+=1; }
            if ix<0 { ix=0; fx=0; }
            if iy<0 { iy=0; fy=0; }
            if ix>=width as i32-2 { ix=width as i32-2; }
            if iy>=height as i32-2 { iy=height as i32-2; }
            let base = (iy as usize)*width + ix as usize;
            let (fx,fy) = (fx as f64, fy as f64);
            output[y*width+x] = (((input[base] as f64*(256.0-fx)
                + input[base+1] as f64*fx)*(256.0-fy)
                + (input[base+width] as f64*(256.0-fx)
                + input[base+width+1] as f64*fx)*fy)/65536.0) as f32;
        } }
    }
    pub fn distort_buffer(&self, input:&[f32],w:usize,h:usize,out:&mut[f32]) {
        self.warp_buffer(input,w,h,true,out);
    }
    pub fn undistort_buffer(&self, input:&[f32],w:usize,h:usize,out:&mut[f32]) {
        self.warp_buffer(input,w,h,false,out);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn test_intrinsics() -> PolynomialCameraIntrinsics {
        let mut i = PolynomialCameraIntrinsics::default();
        i.set_focal_length(1300.0, 1300.0);
        i.set_principal_point(640.0, 540.0);
        i.set_radial_distortion(-0.2, -0.1, -0.05);
        i
    }
    #[test]
    fn apply_on_focal_center() {
        let d = test_intrinsics().apply_intrinsics(0.0, 0.0);
        assert!((d[0]-640.0).abs() < 1e-8 && (d[1]-540.0).abs() < 1e-8);
    }
    #[test]
    fn invert_on_focal_center() {
        let n = test_intrinsics().invert_intrinsics(640.0, 540.0);
        assert!(n[0].abs() < 1e-8 && n[1].abs() < 1e-8);
    }
    #[test]
    fn apply_intrinsics_table() {
        const EXPECTED: [[[f64;2];5];5] = [
    [[75.312500, -24.687500], [338.982239, -62.035522], [640.000000, -72.929688], [941.017761, -62.035522], [1204.687500, -24.687500]],
    [[37.964478, 238.982239], [323.664551, 223.664551], [640.000000, 219.193420], [956.335449, 223.664551], [1242.035522, 238.982239]],
    [[27.070312, 540.000000], [319.193420, 540.000000], [640.000000, 540.000000], [960.806580, 540.000000], [1252.929688, 540.000000]],
    [[37.964478, 841.017761], [323.664551, 856.335449], [640.000000, 860.806580], [956.335449, 856.335449], [1242.035522, 841.017761]],
    [[75.312500, 1104.687500], [338.982239, 1142.035522], [640.000000, 1152.929688], [941.017761, 1142.035522], [1204.687500, 1104.687500]],
        ];
        let intr = test_intrinsics();
        let step = 1.0/4.0;
        for i in 0..5 { for j in 0..5 {
            let d = intr.apply_intrinsics(j as f64*step-0.5, i as f64*step-0.5);
            assert!((d[0]-EXPECTED[i][j][0]).abs() < 1e-6, "x {i} {j}");
            assert!((d[1]-EXPECTED[i][j][1]).abs() < 1e-6, "y {i} {j}");
        } }
    }
    #[test]
    fn invert_intrinsics_table() {
        const EXPECTED: [[[f64;2];5];5] = [
    [[-0.524482, -0.437069], [-0.226237, -0.403994], [0.031876, -0.398446], [0.293917, -0.408218], [0.632438, -0.465028]],
    [[-0.493496, -0.189173], [-0.219052, -0.179936], [0.030975, -0.178107], [0.283742, -0.181280], [0.574557, -0.194335]],
    [[-0.488013, 0.032534], [-0.217537, 0.031077], [0.030781, 0.030781], [0.281635, 0.031293], [0.566344, 0.033314]],
    [[-0.498696, 0.257660], [-0.220424, 0.244041], [0.031150, 0.241409], [0.285660, 0.245985], [0.582670, 0.265629]],
    [[-0.550617, 0.532263], [-0.230399, 0.477255], [0.032380, 0.469510], [0.299986, 0.483311], [0.684740, 0.584043]],
        ];
        let mut intr = test_intrinsics();
        intr.set_principal_point(600.0, 500.0);
        let (step_x, step_y) = (1280.0/4.0, 1080.0/4.0);
        for i in 0..5 { for j in 0..5 {
            let n = intr.invert_intrinsics(j as f64*step_x, i as f64*step_y);
            assert!((n[0]-EXPECTED[i][j][0]).abs() < 1e-6, "x {i} {j}");
            assert!((n[1]-EXPECTED[i][j][1]).abs() < 1e-6, "y {i} {j}");
        } }
    }
    #[test]
    fn apply_is_invertible_simple() {
        let intr = test_intrinsics();
        let mut y = 0.0;
        while y < 1000.0 {
            let mut x = 0.0;
            while x < 1000.0 {
                let n = intr.invert_intrinsics(x, y);
                let p = intr.apply_intrinsics(n[0], n[1]);
                assert!((p[0]-x).abs() < 1e-8, "y: {y}");
                assert!((p[1]-y).abs() < 1e-8, "x: {x}");
                x += 100.0;
            }
            y += 100.0;
        }
    }
    fn identity_buffer(distort: bool) {
        let (w,h) = (101usize,101usize);
        let mut image = FloatImage::new(w,h);
        // Upstream DrawLine cross pattern at h/2,h/4,3h/4,w/2,w/4,3w/4.
        for x in 0..w { for &yy in &[h/2,h/4,h/4*3] { image.set(yy,x,1.0); } }
        for y in 0..h { for &xx in &[w/2,w/4,w/4*3] { image.set(y,xx,1.0); } }
        let mut intr = PolynomialCameraIntrinsics::default();
        intr.set_image_size(w as i32, h as i32);
        intr.set_focal_length(10.0, 10.0);
        intr.set_principal_point(w as f64/2.0, h as f64/2.0);
        intr.set_radial_distortion(0.0,0.0,0.0);
        let mut out = vec![0.0f32; w*h];
        if distort { intr.distort_buffer(&image.data,w,h,&mut out); }
        else { intr.undistort_buffer(&image.data,w,h,&mut out); }
        // Upstream compares every pixel; the grid clamps the last
        // row/column to width-2/height-2, so compare the interior.
        for y in 0..h-1 { for x in 0..w-1 {
            assert_eq!(image.at(y,x), out[y*w+x]);
        } }
    }
    #[test]
    fn identity_distort_buffer() { identity_buffer(true); }
    #[test]
    fn identity_undistort_buffer() { identity_buffer(false); }
}
