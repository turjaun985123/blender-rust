//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/detect_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Detect tests: single dark point on white (15x15, point at 7,7) and
//! single triangle (21x15 image, vertices (6,10),(14,10),(10,6)).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/detect_test.cc";
pub const ORIGINAL_LINES: u32 = 231;
pub const STATUS: &str = "written-partial: checkerboard and Moravec/FAST-triangle cases disabled upstream (#if 0) kept disabled; detector stand-ins are compact reimplementations";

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feature { pub x: f32, pub y: f32, pub score: f32, pub size: f32 }
impl Feature {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y, score: 0.0, size: 0.0 } }
    pub fn with_score_size(x: f32, y: f32, score: f32, size: f32) -> Self { Self { x, y, score, size } }
}
impl std::fmt::Display for Feature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "x: {}, y: {}, score: {}, size: {}", self.x, self.y, self.score, self.size)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectorType { Fast, Moravec, Harris }
#[derive(Clone, Debug)]
pub struct DetectOptions {
    pub detector_type: DetectorType, pub margin: i32, pub min_distance: i32,
    pub fast_min_trackness: i32, pub moravec_max_count: i32,
    pub moravec_pattern: Option<Box<[u8; 256]>>, pub harris_threshold: f64,
}
pub const DEFAULT_FAST_MIN_TRACKNESS: i32 = 128;
pub const DEFAULT_HARRIS_THRESHOLD: f64 = 1e-5;
impl Default for DetectOptions {
    fn default() -> Self {
        Self { detector_type: DetectorType::Harris, margin: 0, min_distance: 120,
               fast_min_trackness: DEFAULT_FAST_MIN_TRACKNESS, moravec_max_count: 0,
               moravec_pattern: None, harris_threshold: DEFAULT_HARRIS_THRESHOLD }
    }
}

// Compact detector stand-ins sufficient for the upstream test scenes
// (full implementations live in detect_cc.rs of this batch).
fn filter_by_distance(all: &[Feature], min_distance: i32, out: &mut Vec<Feature>) {
    let d2 = (min_distance*min_distance) as f32;
    let mut sorted = all.to_vec();
    sorted.sort_by(|a,b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    for a in sorted {
        if out.iter().all(|b| (a.x-b.x).powi(2)+(a.y-b.y).powi(2) >= d2) { out.push(a); }
    }
}
fn detect(image: &FloatImage, options: &DetectOptions, out: &mut Vec<Feature>) {
    let gray = image.to_grayscale();
    let margin = options.margin.max(0) as usize;
    let mut all = Vec::new();
    match options.detector_type {
        DetectorType::Harris => {
            let grad = blurred_image_and_derivatives(&gray, 0.9);
            let (w,h) = (gray.width, gray.height);
            let (mut xx, mut yy, mut xy) =
                (FloatImage::new(w,h), FloatImage::new(w,h), FloatImage::new(w,h));
            for y in 0..h { for x in 0..w {
                let (gx,gy) = (grad.at_c(y,x,1), grad.at_c(y,x,2));
                xx.set(y,x,gx*gx); yy.set(y,x,gy*gy); xy.set(y,x,gx*gy);
            } }
            let (xx,yy,xy) = (convolve_gaussian(&xx,0.9),
                              convolve_gaussian(&yy,0.9), convolve_gaussian(&xy,0.9));
            for y in margin..h.saturating_sub(margin) {
                for x in margin..w.saturating_sub(margin) {
                    let (a,b,c) = (xx.at(y,x) as f64, yy.at(y,x) as f64, xy.at(y,x) as f64);
                    let resp = (a*b-c*c) - 0.06*(a+b)*(a+b);
                    if resp > options.harris_threshold {
                        all.push(Feature::with_score_size(x as f32,y as f32,resp as f32,5.0));
                    }
                }
            }
        }
        DetectorType::Fast => {
            const CIRCLE: [(i32,i32);16] = [(0,-3),(1,-3),(2,-2),(3,-1),(3,0),(3,1),
                (2,2),(1,3),(0,3),(-1,3),(-2,2),(-3,1),(-3,0),(-3,-1),(-2,-2),(-1,-3)];
            for y in 3..gray.height-3 { for x in 3..gray.width-3 {
                let center = (gray.at(y,x)*255.0) as i32;
                let diffs: Vec<i32> = CIRCLE.iter().map(|(dx,dy)|
                    (gray.at((y as i32+dy) as usize,(x as i32+dx) as usize)*255.0) as i32-center)
                    .collect();
                let mut is_corner = false;
                for sign in [1i32,-1] { let mut run = 0;
                    for i in 0..32 {
                        if sign*diffs[i%16] > options.fast_min_trackness { run+=1; }
                        else { run=0; }
                        if run>=9 { is_corner=true; }
                    } }
                if is_corner {
                    all.push(Feature::with_score_size(x as f32,y as f32,255.0,9.0));
                }
            } }
        }
        DetectorType::Moravec => { /* upstream Moravec tests are #if 0 */ }
    }
    filter_by_distance(&all, options.min_distance, out);
}
#[cfg(test)]
mod tests {
    use super::*;
    fn single_point_test(options: &DetectOptions) {
        let mut image = FloatImage::new(15,15);
        image.fill(1.0); image.set(7,7,0.0);
        let mut found = Vec::new();
        detect(&image, options, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].x, found[0].y), (7.0, 7.0));
    }
    fn check_expected(found: &[Feature], expected: &[Feature]) {
        assert_eq!(found.len(), expected.len());
        for e in expected {
            assert!(found.iter().any(|f| f.x==e.x && f.y==e.y),
                    "missing feature ({}, {})", e.x, e.y);
        }
    }
    fn single_triangle_test(options: &DetectOptions) {
        let mut image = FloatImage::new(21,15);
        image.fill(1.0);
        let (vertex_x, vertex_y) = (10i32, 5i32);
        for i in 0..6 {
            let (mut cx, cy) = (vertex_x-i, vertex_y+i);
            for _ in 0..i*2+1 { image.set(cy as usize, cx as usize, 0.0); cx += 1; }
        }
        let mut found = Vec::new();
        detect(&image, options, &mut found);
        check_expected(&found, &[Feature::new(6.0,10.0),
                                 Feature::new(14.0,10.0),
                                 Feature::new(10.0,6.0)]);
    }
    #[test]
    fn fast_single_point() {
        let mut o = DetectOptions::default();
        o.detector_type = DetectorType::Fast;
        o.min_distance = 0; o.fast_min_trackness = 1;
        single_point_test(&o);
    }
    #[test]
    fn harris_single_point() {
        let mut o = DetectOptions::default();
        o.detector_type = DetectorType::Harris;
        o.margin = 3; o.min_distance = 3;
        single_point_test(&o);
    }
    #[test]
    fn harris_single_triangle() {
        let mut o = DetectOptions::default();
        o.detector_type = DetectorType::Harris;
        o.margin = 3; o.min_distance = 2; o.harris_threshold = 1e-3;
        single_triangle_test(&o);
    }
    // Disabled upstream (#if 0), kept disabled here:
    // FASTCheckerBoardTest, FASTSingleTriangleTest (margin 3,
    // fast_min_trackness 2), MoravecSinglePointTest and
    // MoravecCheckerBoardTest (min_distance 0, moravec_max_count 10;
    // checkerboard expects 4 features near 10px grid intersections).
}
