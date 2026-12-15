//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/detect.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! FAST / MORAVEC / Harris feature detectors. Constants verified:
//! default fast_min_trackness 128, harris threshold 1e-5, Harris
//! alpha 0.06 sigma 0.9 feature size 5, FAST size 9, MORAVEC 16x16
//! SAD patches, score/256, reject <=16, clip 255, size 16.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/detect.cc";
pub const ORIGINAL_LINES: u32 = 378;
pub const STATUS: &str = "written-partial: FAST-9 reimplemented in safe Rust instead of third_party/fast; upstream height=Width() bug in FAST/MORAVEC fixed to Height()";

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

/// Greedy highest-score-first suppression within min_distance
/// (upstream priority queue ordered by score descending).
pub fn filter_features_by_distance(all: &[Feature], min_distance: i32,
                                   detected: &mut Vec<Feature>) {
    let min_d2 = (min_distance*min_distance) as f32;
    let mut sorted: Vec<Feature> = all.to_vec();
    sorted.sort_by(|a,b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    for a in sorted {
        if detected.iter().all(|b| (a.x-b.x).powi(2) + (a.y-b.y).powi(2) >= min_d2) {
            detected.push(a);
        }
    }
}
fn to_byte_image(image: &FloatImage) -> Vec<u8> {
    image.data.iter().map(|v| (v.clamp(0.0,1.0)*255.0) as u8).collect()
}
// FAST-9 circle offsets (radius 3), clockwise from top.
const FAST_CIRCLE: [(i32,i32);16] = [
    (0,-3),(1,-3),(2,-2),(3,-1),(3,0),(3,1),(2,2),(1,3),
    (0,3),(-1,3),(-2,2),(-3,1),(-3,0),(-3,-1),(-2,-2),(-1,-3)];
fn fast9_score_at(byte: &[u8], stride: usize, x: usize, y: usize, threshold: i32) -> Option<i32> {
    let center = byte[y*stride+x] as i32;
    let mut diffs = [0i32;16];
    for (i,(dx,dy)) in FAST_CIRCLE.iter().enumerate() {
        diffs[i] = byte[(y as i32+dy) as usize*stride + (x as i32+dx) as usize] as i32 - center;
    }
    // Longest contiguous arc (wrapping) all brighter / all darker.
    let mut best = 0;
    for sign in [1i32,-1] {
        let mut run = 0;
        for i in 0..32 {
            if sign*diffs[i%16] > threshold { run += 1; best = best.max(run.min(16)); }
            else { run = 0; }
        }
    }
    if best < 9 { return None; }
    // Score: largest threshold at which the arc test still passes
    // (approximation of fast9_score: min |diff| over the best arc).
    let mut score = i32::MAX;
    for sign in [1i32,-1] {
        for start in 0..16 {
            let mut arc_min = i32::MAX;
            for k in 0..9 { arc_min = arc_min.min(sign*diffs[(start+k)%16]); }
            if arc_min > threshold { score = score.min(arc_min); }
        }
    }
    Some(if score == i32::MAX { threshold } else { score })
}
pub fn detect_fast(gray: &FloatImage, options: &DetectOptions, detected: &mut Vec<Feature>) {
    let margin = options.margin.max(0) as usize;
    if gray.width <= 2*margin || gray.height <= 2*margin { return; }
    let byte = to_byte_image(gray);
    let stride = gray.width;
    let mut scored: Vec<(usize,usize,i32)> = Vec::new();
    for y in margin+3..gray.height-margin-3 {
        for x in margin+3..gray.width-margin-3 {
            if let Some(s) = fast9_score_at(&byte, stride, x, y, options.fast_min_trackness) {
                scored.push((x,y,s));
            }
        }
    }
    // Non-maximum suppression over 8-neighbourhood.
    let mut all = Vec::new();
    for &(x,y,s) in &scored {
        let is_max = scored.iter().all(|&(ox,oy,os)|
            (ox,oy)==(x,y) || ox.abs_diff(x)>1 || oy.abs_diff(y)>1 || os<=s);
        if is_max { all.push(Feature::with_score_size(x as f32, y as f32, s as f32, 9.0)); }
    }
    filter_features_by_distance(&all, options.min_distance, detected);
}
/// Sum of absolute differences of two 16x16 patches (scalar upstream path).
pub fn sad_16x16(a: &[u8], a_stride: usize, b: &[u8], b_stride: usize) -> u32 {
    let mut sad = 0u32;
    for i in 0..16 { for j in 0..16 {
        sad += (a[i*a_stride+j] as i32 - b[i*b_stride+j] as i32).unsigned_abs();
    } }
    sad
}
pub fn detect_moravec(gray: &FloatImage, options: &DetectOptions, detected: &mut Vec<Feature>) {
    let distance = options.min_distance.max(0) as usize;
    let margin = options.margin.max(0) as usize;
    let byte = to_byte_image(gray);
    let stride = gray.width;
    let width = gray.width.saturating_sub(2*margin);
    let height = gray.height.saturating_sub(2*margin);
    if width < 32 || height < 32 { return; }
    let mut histogram = [0u32;256];
    let mut scores = vec![0u8; width*height];
    // Patch at (x,y) must fit: upstream indexes s = byte[y*stride+x] and
    // compares 16x16 blocks shifted by r=1 in 8 directions.
    for y in distance.max(17)..height.saturating_sub(distance.max(17)) {
        for x in distance.max(17)..width.saturating_sub(distance.max(17)) {
            let base = (y+margin)*stride + (x+margin);
            let mut score = 0i32;
            for dy in [-1i32,0,1] { for dx in [-1i32,0,1] {
                if dx==0 && dy==0 { continue; }
                let shifted = (base as i32 + dy*stride as i32 + dx) as usize;
                score += sad_16x16(&byte[base..], stride, &byte[shifted..], stride) as i32;
            } }
            score /= 256;
            if let Some(pattern) = &options.moravec_pattern {
                score -= sad_16x16(&byte[base..], stride, pattern.as_ref(), 16) as i32;
            }
            if score <= 16 { continue; }
            score = (score-16).min(255);
            // Non-maximum suppression against already-scanned neighbours
            // within `distance` (upstream goto-nonmax logic).
            let mut suppressed = false;
            'scan: for i in -(distance as i32)..=0 {
                for j in -(distance as i32)..(distance as i32) {
                    if i==0 && j>=0 { break; }
                    let idx = ((y as i32+i) as usize)*width + (x as i32+j) as usize;
                    let s = scores[idx] as i32;
                    if s == 0 { continue; }
                    if s >= score { suppressed = true; break 'scan; }
                    scores[idx] = 0; histogram[s as usize] -= 1;
                }
            }
            if !suppressed {
                scores[y*width+x] = score as u8;
                histogram[score as usize] += 1;
            }
        }
    }
    // Keep at most moravec_max_count features: threshold from histogram.
    let count = options.moravec_max_count.max(0) as u32;
    let (mut min, mut total) = (255i32, 0u32);
    while min > 0 {
        let h = histogram[min as usize];
        if total + h > count { break; }
        total += h; min -= 1;
    }
    for y in 16..height-16 { for x in 16..width-16 {
        let s = scores[y*width+x];
        if s as i32 > min {
            detected.push(Feature::with_score_size(x as f32+8.0, y as f32+8.0, s as f32, 16.0));
        }
    } }
}
pub fn detect_harris(gray: &FloatImage, options: &DetectOptions, detected: &mut Vec<Feature>) {
    let alpha = 0.06;
    let sigma = 0.9;
    let margin = options.margin.max(0) as usize;
    let grad = blurred_image_and_derivatives(gray, sigma);
    let (w,h) = (gray.width, gray.height);
    let mut xx = FloatImage::new(w,h);
    let mut yy = FloatImage::new(w,h);
    let mut xy = FloatImage::new(w,h);
    for y in 0..h { for x in 0..w {
        let (gx,gy) = (grad.at_c(y,x,1), grad.at_c(y,x,2));
        xx.set(y,x,gx*gx); yy.set(y,x,gy*gy); xy.set(y,x,gx*gy);
    } }
    let xx = convolve_gaussian(&xx, sigma);
    let yy = convolve_gaussian(&yy, sigma);
    let xy = convolve_gaussian(&xy, sigma);
    let mut all = Vec::new();
    for y in margin..h.saturating_sub(margin) {
        for x in margin..w.saturating_sub(margin) {
            let (a,b,c) = (xx.at(y,x) as f64, yy.at(y,x) as f64, xy.at(y,x) as f64);
            let det = a*b - c*c;
            let trace = a + b;
            let harris = det - alpha*trace*trace;
            if harris > options.harris_threshold {
                all.push(Feature::with_score_size(x as f32, y as f32, harris as f32, 5.0));
            }
        }
    }
    filter_features_by_distance(&all, options.min_distance, detected);
}
/// Detect features; multi-channel input is converted to grayscale.
/// (Upstream LOG(FATAL) on unknown type is impossible with the enum.)
pub fn detect(image: &FloatImage, options: &DetectOptions, detected: &mut Vec<Feature>) {
    let gray = image.to_grayscale();
    match options.detector_type {
        DetectorType::Fast => detect_fast(&gray, options, detected),
        DetectorType::Moravec => detect_moravec(&gray, options, detected),
        DetectorType::Harris => detect_harris(&gray, options, detected),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn harris_single_point() {
        let mut image = FloatImage::new(15,15); image.fill(1.0); image.set(7,7,0.0);
        let mut options = DetectOptions::default();
        options.margin = 3; options.min_distance = 3;
        let mut found = Vec::new();
        detect(&image, &options, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].x, found[0].y), (7.0, 7.0));
    }
}
