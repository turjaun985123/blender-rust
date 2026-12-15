//! Rust port of upstream Blender file `intern/libmv/libmv/tracking/track_region.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Planar region tracking: warp modes translation(2)/rotation(3)/
//! scale(3)/rotation+scale(4)/affine(6)/homography(8), canonical
//! patch sampling, brute translation initialization, normalized
//! intensities, mask, regularization, corner-shift convergence
//! (0.005 px default), correlation gate. Defaults: max_iterations
//! 20, sigma 0.9, use_esm/use_brute true.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/tracking/track_region.cc";
pub const ORIGINAL_LINES: u32 = 1614;
pub const STATUS: &str = "written-partial: Ceres autodiff (Jet/ESM chain rule) replaced by numeric-Jacobian Gauss-Newton with ESM gradient averaging; direction option unused upstream and here";

pub type Vec2 = [f64; 2];
pub type Vec3 = [f64; 3];
pub type Vec4 = [f64; 4];
pub type Mat3 = [[f64; 3]; 3];
pub type Mat34 = [[f64; 4]; 3];
pub const MAT3_IDENTITY: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 { for k in 0..3 { r[i][j] += a[i][k]*b[k][j]; } } }
    r
}
pub fn mat3_vec(a: &Mat3, v: &Vec3) -> Vec3 {
    [a[0][0]*v[0]+a[0][1]*v[1]+a[0][2]*v[2],
     a[1][0]*v[0]+a[1][1]*v[1]+a[1][2]*v[2],
     a[2][0]*v[0]+a[2][1]*v[1]+a[2][2]*v[2]]
}
pub fn mat3_transpose(a: &Mat3) -> Mat3 {
    [[a[0][0],a[1][0],a[2][0]],[a[0][1],a[1][1],a[2][1]],[a[0][2],a[1][2],a[2][2]]]
}
pub fn vec3_dot(a:&Vec3,b:&Vec3)->f64{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn vec3_cross(a:&Vec3,b:&Vec3)->Vec3{
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vec3_norm(a:&Vec3)->f64{ vec3_dot(a,a).sqrt() }
pub fn vec3_add(a:&Vec3,b:&Vec3)->Vec3{ [a[0]+b[0],a[1]+b[1],a[2]+b[2]] }
pub fn vec3_sub(a:&Vec3,b:&Vec3)->Vec3{ [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
pub fn vec3_scale(a:&Vec3,s:f64)->Vec3{ [a[0]*s,a[1]*s,a[2]*s] }
/// Rodrigues rotation from an axis-angle (Euler) vector.
pub fn rotation_from_euler_vector(w:&Vec3)->Mat3{
    let theta=vec3_norm(w);
    if theta < 1e-14 { return MAT3_IDENTITY; }
    let k=vec3_scale(w,1.0/theta);
    let (s,c)=(theta.sin(),theta.cos()); let v=1.0-c;
    [[c+k[0]*k[0]*v, k[0]*k[1]*v-k[2]*s, k[0]*k[2]*v+k[1]*s],
     [k[1]*k[0]*v+k[2]*s, c+k[1]*k[1]*v, k[1]*k[2]*v-k[0]*s],
     [k[2]*k[0]*v-k[1]*s, k[2]*k[1]*v+k[0]*s, c+k[2]*k[2]*v]]
}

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

/// Dense Gaussian elimination with partial pivoting; None if singular.
pub fn solve_linear(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n=b.len();
    for col in 0..n {
        let mut piv=col;
        for r in col+1..n { if a[r][col].abs()>a[piv][col].abs() { piv=r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col,piv); b.swap(col,piv);
        let d=a[col][col];
        for r in 0..n { if r!=col { let f=a[r][col]/d;
            for c in col..n { a[r][c]-=f*a[col][c]; } b[r]-=f*b[col]; } }
    }
    Some((0..n).map(|i| b[i]/a[i][i]).collect())
}
/// Smallest-eigenvalue eigenvector of a symmetric matrix (cyclic Jacobi).
pub fn smallest_eigenvector_sym(input:&[Vec<f64>])->Vec<f64>{
    let n=input.len(); let mut a=input.to_vec();
    let mut v=vec![vec![0.0;n];n]; for i in 0..n { v[i][i]=1.0; }
    for _ in 0..100 {
        let mut off=0.0; for i in 0..n { for j in i+1..n { off+=a[i][j]*a[i][j]; } }
        if off < 1e-30 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta=0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
            let (s,c)=(theta.sin(),theta.cos());
            for k in 0..n {
                let (akp,akq)=(a[k][p],a[k][q]);
                a[k][p]=c*akp-s*akq; a[k][q]=s*akp+c*akq;
            }
            for k in 0..n {
                let (apk,aqk)=(a[p][k],a[q][k]);
                a[p][k]=c*apk-s*aqk; a[q][k]=s*apk+c*aqk;
            }
            for k in 0..n {
                let (vkp,vkq)=(v[k][p],v[k][q]);
                v[k][p]=c*vkp-s*vkq; v[k][q]=s*vkp+c*vkq;
            }
        } }
    }
    let mut idx=0; for i in 1..n { if a[i][i]<a[idx][idx] { idx=i; } }
    (0..n).map(|i| v[i][idx]).collect()
}
/// Null vector of a homogeneous system A x = 0 (least squares, |x|=1).
pub fn null_vector(rows:&[Vec<f64>], n:usize)->Vec<f64>{
    let mut ata=vec![vec![0.0;n];n];
    for row in rows { for i in 0..n { for j in 0..n { ata[i][j]+=row[i]*row[j]; } } }
    smallest_eigenvector_sym(&ata)
}
/// One Gauss-Newton / Levenberg step helper: solves (J^T J + lam I) d = -J^T r.
pub fn lm_step(jac:&[Vec<f64>], res:&[f64], lambda:f64)->Option<Vec<f64>>{
    let n=jac.first().map_or(0,|r| r.len());
    let mut ata=vec![vec![0.0;n];n]; let mut atb=vec![0.0;n];
    for (row,&r) in jac.iter().zip(res) {
        for i in 0..n { atb[i]-=row[i]*r; for j in 0..n { ata[i][j]+=row[i]*row[j]; } }
    }
    for i in 0..n { ata[i][i]+=lambda; }
    solve_linear(ata,atb)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackDirection { Forward, Backward }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackMode { Translation, TranslationRotation, TranslationScale,
                     TranslationRotationScale, Affine, Homography }
impl TrackMode {
    pub fn num_parameters(&self) -> usize {
        match self { TrackMode::Translation=>2, TrackMode::TranslationRotation=>3,
            TrackMode::TranslationScale=>3, TrackMode::TranslationRotationScale=>4,
            TrackMode::Affine=>6, TrackMode::Homography=>8 }
    }
}
#[derive(Clone, Debug)]
pub struct TrackRegionOptions {
    pub direction: TrackDirection, pub mode: TrackMode,
    pub minimum_correlation: f64, pub max_iterations: i32,
    pub use_esm: bool, pub use_brute_initialization: bool,
    pub attempt_refine_before_brute: bool,
    pub use_normalized_intensities: bool, pub sigma: f64,
    pub num_extra_points: i32, pub regularization_coefficient: f64,
    pub minimum_corner_shift_tolerance_pixels: f64,
    pub image1_mask: Option<FloatImage>,
}
impl Default for TrackRegionOptions {
    fn default() -> Self {
        // attempt_refine_before_brute is uninitialized upstream; false here.
        Self { direction:TrackDirection::Forward, mode:TrackMode::Translation,
            minimum_correlation:0.0, max_iterations:20, use_esm:true,
            use_brute_initialization:true, attempt_refine_before_brute:false,
            use_normalized_intensities:false, sigma:0.9, num_extra_points:0,
            regularization_coefficient:0.0,
            minimum_corner_shift_tolerance_pixels:0.005, image1_mask:None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackTermination { Convergence, NoConvergence, Failure,
    SourceOutOfBounds, DestinationOutOfBounds, FellOutOfBounds,
    InsufficientCorrelation, InsufficientPatternArea, ConfigurationError }
#[derive(Clone, Copy, Debug)]
pub struct TrackRegionResult {
    pub termination: TrackTermination, pub num_iterations: i32,
    pub correlation: f64, pub used_brute_translation_initialization: bool,
}
impl Default for TrackRegionResult {
    fn default() -> Self {
        Self { termination:TrackTermination::Failure, num_iterations:0,
               correlation:0.0, used_brute_translation_initialization:false }
    }
}
impl TrackRegionResult {
    pub fn is_usable(&self) -> bool {
        matches!(self.termination,
                 TrackTermination::Convergence|TrackTermination::NoConvergence)
    }
}

pub fn in_bounds(image: &FloatImage, x: f64, y: f64) -> bool {
    0.0 <= x && x < image.width as f64 && 0.0 <= y && y < image.height as f64
}
pub fn all_in_bounds(image: &FloatImage, xs: &[f64], ys: &[f64]) -> bool {
    (0..4).all(|i| in_bounds(image,xs[i],ys[i]))
}
/// Quad geometry: centroid and mean corner distance (upstream Quad).
#[derive(Clone, Copy, Debug)]
pub struct Quad { pub xs: [f64;4], pub ys: [f64;4], pub centroid: [f64;2] }
impl Quad {
    pub fn new(xs: &[f64], ys: &[f64]) -> Self {
        let mut centroid = [0.0;2];
        for i in 0..4 { centroid[0]+=xs[i]; centroid[1]+=ys[i]; }
        centroid[0]/=4.0; centroid[1]/=4.0;
        Self { xs:[xs[0],xs[1],xs[2],xs[3]], ys:[ys[0],ys[1],ys[2],ys[3]], centroid }
    }
    pub fn scale(&self) -> f64 {
        (0..4).map(|i| ((self.xs[i]-self.centroid[0]).powi(2)
                       + (self.ys[i]-self.centroid[1]).powi(2)).sqrt())
              .sum::<f64>()/4.0
    }
    pub fn corner_relative(&self, i: usize) -> [f64;2] {
        [self.xs[i]-self.centroid[0], self.ys[i]-self.centroid[1]]
    }
}
fn mat3_inverse(m: &Mat3) -> Option<Mat3> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det == 0.0 { return None; }
    let mut inv = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        let (r1,r2)=((j+1)%3,(j+2)%3);
        let (c1,c2)=((i+1)%3,(i+2)%3);
        inv[i][j]=(m[r1][c1]*m[r2][c2]-m[r1][c2]*m[r2][c1])/det;
    } }
    Some(inv)
}
/// Homography from 4+ point correspondences (DLT).
pub fn homography_from_correspondences(src: &[[f64;2]], dst: &[[f64;2]]) -> Option<Mat3> {
    let mut rows = Vec::new();
    for (a,b) in src.iter().zip(dst) {
        rows.push(vec![0.0,0.0,0.0,-a[0],-a[1],-1.0,b[1]*a[0],b[1]*a[1],b[1]]);
        rows.push(vec![a[0],a[1],1.0,0.0,0.0,0.0,-b[0]*a[0],-b[0]*a[1],-b[0]]);
    }
    let h = null_vector(&rows,9);
    let h = [[h[0],h[1],h[2]],[h[3],h[4],h[5]],[h[6],h[7],h[8]]];
    if h[2][2] == 0.0 { None } else {
        let s = h[2][2];
        Some([[h[0][0]/s,h[0][1]/s,h[0][2]/s],
              [h[1][0]/s,h[1][1]/s,h[1][2]/s],
              [h[2][0]/s,h[2][1]/s,1.0]])
    }
}
/// Canonical homography mapping (0,0),(nx,0),(nx,ny),(0,ny) to the quad
/// (upstream ComputeCanonicalHomography, tolerance 1e-12 there).
pub fn compute_canonical_homography(xs: &[f64], ys: &[f64],
                                    num_samples_x: usize,
                                    num_samples_y: usize) -> Mat3 {
    let canonical = [[0.0,0.0],[num_samples_x as f64,0.0],
                     [num_samples_x as f64,num_samples_y as f64],
                     [0.0,num_samples_y as f64]];
    let quad: Vec<[f64;2]> = (0..4).map(|i| [xs[i],ys[i]]).collect();
    homography_from_correspondences(&canonical,&quad)
        .unwrap_or(MAT3_IDENTITY)
}
/// Warp parameterisation for one mode, initialised from quad pair.
#[derive(Clone, Debug)]
pub struct Warp { pub mode: TrackMode, pub parameters: Vec<f64>,
                  pub q1: Quad }
impl Warp {
    pub fn new(mode: TrackMode, x1:&[f64],y1:&[f64],x2:&[f64],y2:&[f64]) -> Self {
        let q1 = Quad::new(x1,y1);
        let q2 = Quad::new(x2,y2);
        let t = [q2.centroid[0]-q1.centroid[0], q2.centroid[1]-q1.centroid[1]];
        // Orthogonal Procrustes rotation angle between corner sets.
        let (mut dot, mut cross) = (0.0,0.0);
        for i in 0..4 {
            let (a,b) = (q1.corner_relative(i), q2.corner_relative(i));
            dot += a[0]*b[0]+a[1]*b[1];
            cross += a[0]*b[1]-a[1]*b[0];
        }
        let theta = cross.atan2(dot);
        // NOTE upstream scale init: parameters = 1 - q2.Scale/q1.Scale
        // while Forward uses scale = 1 + parameter (so initial scale is
        // 2 - ratio, not ratio); replicated, optimizer corrects it.
        let scale_param = 1.0 - q2.scale()/q1.scale().max(1e-300);
        let parameters = match mode {
            TrackMode::Translation => vec![t[0],t[1]],
            TrackMode::TranslationScale => vec![t[0],t[1],scale_param],
            TrackMode::TranslationRotation => vec![t[0],t[1],theta],
            TrackMode::TranslationRotationScale => vec![t[0],t[1],scale_param,theta],
            TrackMode::Affine => {
                // Least squares a (2x2) with Q1 a = Q2 on centred corners.
                let mut rows = Vec::new();
                let mut rhs = Vec::new();
                for i in 0..4 {
                    let (a,b) = (q1.corner_relative(i),q2.corner_relative(i));
                    rows.push(vec![a[0],a[1],0.0,0.0]); rhs.push(b[0]);
                    rows.push(vec![0.0,0.0,a[0],a[1]]); rhs.push(b[1]);
                }
                let mut ata = vec![vec![0.0;4];4];
                let mut atb = vec![0.0;4];
                for (row,&r) in rows.iter().zip(&rhs) {
                    for i in 0..4 { atb[i]+=row[i]*r;
                        for j in 0..4 { ata[i][j]+=row[i]*row[j]; } }
                }
                let a = solve_linear(ata,atb).unwrap_or(vec![1.0,0.0,0.0,1.0]);
                vec![t[0],t[1],a[0],a[1],a[2],a[3]]
            }
            TrackMode::Homography => {
                let src: Vec<[f64;2]> = (0..4).map(|i|[x1[i],y1[i]]).collect();
                let dst: Vec<[f64;2]> = (0..4).map(|i|[x2[i],y2[i]]).collect();
                let mut h = homography_from_correspondences(&src,&dst)
                    .unwrap_or(MAT3_IDENTITY);
                h[0][0] -= 1.0;
                h[1][1] -= 1.0;
                vec![h[0][0],h[0][1],h[0][2],h[1][0],h[1][1],h[1][2],h[2][0],h[2][1]]
            }
        };
        Self { mode, parameters, q1 }
    }
    pub fn forward(&self, p: &[f64], x: f64, y: f64) -> [f64;2] {
        let c = self.q1.centroid;
        match self.mode {
            TrackMode::Translation => [x+p[0], y+p[1]],
            TrackMode::TranslationScale => {
                let s = 1.0+p[2];
                [(x-c[0])*s + c[0] + p[0], (y-c[1])*s + c[1] + p[1]]
            }
            TrackMode::TranslationRotation => {
                let (s,co) = (p[2].sin(),p[2].cos());
                let (dx,dy) = (x-c[0],y-c[1]);
                [co*dx - s*dy + c[0] + p[0], s*dx + co*dy + c[1] + p[1]]
            }
            TrackMode::TranslationRotationScale => {
                let (s,co) = (p[3].sin(),p[3].cos());
                let scale = 1.0+p[2];
                let (dx,dy) = (x-c[0],y-c[1]);
                [(co*dx - s*dy)*scale + c[0] + p[0],
                 (s*dx + co*dy)*scale + c[1] + p[1]]
            }
            TrackMode::Affine => {
                let (dx,dy) = (x-c[0],y-c[1]);
                [p[2]*dx + p[3]*dy + c[0] + p[0],
                 p[4]*dx + p[5]*dy + c[1] + p[1]]
            }
            TrackMode::Homography => {
                let xx = (1.0+p[0])*x + p[1]*y + p[2];
                let yy = p[3]*x + (1.0+p[4])*y + p[5];
                let zz = p[6]*x + p[7]*y + 1.0;
                [xx/zz, yy/zz]
            }
        }
    }
}
/// Sample counts from quad edge lengths (kScaleFactor = 1.0 upstream;
/// note upstream b-quad mistakenly reuses x1/y1, so only source edges
/// matter -- replicated by construction here).
pub fn pick_sampling(x1:&[f64],y1:&[f64]) -> (usize,usize) {
    let dist = |i:usize,j:usize|
        ((x1[i]-x1[j]).powi(2)+(y1[i]-y1[j]).powi(2)).sqrt();
    let nx = dist(1,0).max(dist(3,2)) as usize;
    let ny = dist(3,0).max(dist(1,2)) as usize;
    (nx,ny)
}
pub fn point_on_right_half_plane(a:[f64;2],b:[f64;2],x:f64,y:f64) -> bool {
    let ba = [b[0]-a[0],b[1]-a[1]];
    (x-b[0])*(-ba[1]) + (y-b[1])*ba[0] > 0.0
}
pub fn point_in_quad(xs:&[f64],ys:&[f64],x:f64,y:f64) -> bool {
    let p = |i:usize| [xs[i],ys[i]];
    point_on_right_half_plane(p(0),p(1),x,y)
        && point_on_right_half_plane(p(1),p(2),x,y)
        && point_on_right_half_plane(p(2),p(3),x,y)
        && point_on_right_half_plane(p(3),p(0),x,y)
}
/// Brute translation initialization: SAD search of the source pattern
/// (masked to the quad) over image2; shifts destination quad by the
/// best offset. Returns false if no alignment area exists.
pub fn brute_translation_initialize(image1:&FloatImage, mask:Option<&FloatImage>,
    image2:&FloatImage, use_normalized:bool,
    x1:&[f64],y1:&[f64],x2:&mut [f64],y2:&mut [f64]) -> bool {
    let min_x = x2[..4].iter().fold(f64::MAX,|a,&b|a.min(b)).floor() as i32;
    let min_y = y2[..4].iter().fold(f64::MAX,|a,&b|a.min(b)).floor() as i32;
    let max_x = x2[..4].iter().fold(f64::MIN,|a,&b|a.max(b)).ceil() as i32;
    let max_y = y2[..4].iter().fold(f64::MIN,|a,&b|a.max(b)).ceil() as i32;
    let (w,h) = ((max_x-min_x) as usize,(max_y-min_y) as usize);
    if w==0 || h==0 || w>=image2.width || h>=image2.height { return false; }
    // Pattern: destination-grid pixel -> source via centroid offset
    // (translation-only inverse warp), masked by source quad.
    let (q1,q2) = (Quad::new(x1,y1),Quad::new(x2,y2));
    let offset = [q1.centroid[0]-q2.centroid[0],q1.centroid[1]-q2.centroid[1]];
    let mut pattern = vec![0.0f64;w*h];
    let mut pmask = vec![0.0f64;w*h];
    for r in 0..h { for c in 0..w {
        let (dx,dy) = ((min_x+c as i32) as f64,(min_y+r as i32) as f64);
        let (sx,sy) = (dx+offset[0],dy+offset[1]);
        if point_in_quad(x1,y1,sx,sy) {
            pattern[r*w+c] = image1.sample_linear(sy,sx,0) as f64;
            pmask[r*w+c] = mask.map_or(1.0,|m| m.sample_linear(sy,sx,0) as f64);
        }
    } }
    let mask_sum: f64 = pmask.iter().sum();
    if mask_sum == 0.0 { return false; }
    if use_normalized {
        let mean: f64 = pattern.iter().zip(&pmask).map(|(p,m)|p*m).sum::<f64>()
            / mask_sum;
        if mean != 0.0 { for p in &mut pattern { *p /= mean; } }
    }
    let (mut best_sad,mut best_r,mut best_c) = (f64::MAX,-1i32,-1i32);
    for r in 0..image2.height-h {
        for c in 0..image2.width-w {
            let mut sad = 0.0;
            let mut search_mean = 1.0;
            if use_normalized {
                let s: f64 = (0..h).flat_map(|rr| (0..w).map(move |cc| (rr,cc)))
                    .map(|(rr,cc)| pmask[rr*w+cc]*image2.at(r+rr,c+cc) as f64)
                    .sum();
                search_mean = if s!=0.0 { mask_sum/s } else { 1.0 };
            }
            for rr in 0..h { for cc in 0..w {
                sad += pmask[rr*w+cc]
                    * (pattern[rr*w+cc]
                       - image2.at(r+rr,c+cc) as f64*search_mean).abs();
            } }
            if sad < best_sad { best_sad=sad; best_r=r as i32; best_c=c as i32; }
        }
    }
    if best_r < 0 { return false; }
    let (dc,dr) = ((best_c-min_x) as f64,(best_r-min_y) as f64);
    for i in 0..x2.len() { x2[i]+=dc; y2[i]+=dr; }
    true
}
struct Patch {
    positions: Vec<[f64;2]>, values: Vec<f64>,
    gradients: Vec<[f64;2]>, mask: Vec<f64>, src_mean: f64,
}
fn compute_patch(options:&TrackRegionOptions, grad1:&FloatImage,
                 canonical:&Mat3, nx:usize, ny:usize) -> Patch {
    let mut patch = Patch { positions:Vec::new(),values:Vec::new(),
        gradients:Vec::new(),mask:Vec::new(),src_mean:0.0 };
    let mut num = 0.0;
    for r in 0..ny { for c in 0..nx {
        let v = mat3_vec(canonical,&[c as f64,r as f64,1.0]);
        let pos = [v[0]/v[2],v[1]/v[2]];
        patch.positions.push(pos);
        patch.values.push(grad1.sample_linear(pos[1],pos[0],0) as f64);
        patch.gradients.push([
            grad1.sample_linear(pos[1],pos[0],1) as f64,
            grad1.sample_linear(pos[1],pos[0],2) as f64]);
        let m = options.image1_mask.as_ref()
            .map_or(1.0,|mask| mask.sample_linear(pos[1],pos[0],0) as f64);
        patch.mask.push(m);
        let value = *patch.values.last().unwrap();
        patch.src_mean += value*m;
        num += m;
    } }
    if num != 0.0 { patch.src_mean /= num; }
    patch
}
fn residuals(options:&TrackRegionOptions, patch:&Patch, grad2:&FloatImage,
             warp:&Warp, params:&[f64]) -> Vec<f64> {
    // Destination mean for normalized intensities.
    let mut dst_mean = 1.0;
    if options.use_normalized_intensities {
        let (mut sum,mut num) = (0.0,0.0);
        for (i,pos) in patch.positions.iter().enumerate() {
            if patch.mask[i]==0.0 { continue; }
            let d = warp.forward(params,pos[0],pos[1]);
            sum += grad2.sample_linear(d[1],d[0],0) as f64*patch.mask[i];
            num += patch.mask[i];
        }
        if num!=0.0 { dst_mean = sum/num; }
    }
    let mut res = Vec::with_capacity(patch.positions.len());
    for (i,pos) in patch.positions.iter().enumerate() {
        if options.image1_mask.is_some() && patch.mask[i]==0.0 {
            res.push(0.0);
            continue;
        }
        let d = warp.forward(params,pos[0],pos[1]);
        let mut src = patch.values[i];
        let mut dst = grad2.sample_linear(d[1],d[0],0) as f64;
        if options.use_normalized_intensities {
            src /= patch.src_mean.max(1e-300);
            dst /= dst_mean.max(1e-300);
        }
        let mut error = src-dst;
        if options.image1_mask.is_some() { error *= patch.mask[i]; }
        res.push(error);
    }
    res
}
fn pearson(options:&TrackRegionOptions, patch:&Patch, grad2:&FloatImage,
           warp:&Warp, params:&[f64]) -> f64 {
    let (mut xs,mut ys) = (Vec::new(),Vec::new());
    for (i,pos) in patch.positions.iter().enumerate() {
        if options.image1_mask.is_some() && patch.mask[i]==0.0 { continue; }
        let d = warp.forward(params,pos[0],pos[1]);
        let (mut x,mut y) = (patch.values[i],
                             grad2.sample_linear(d[1],d[0],0) as f64);
        if options.image1_mask.is_some() { x*=patch.mask[i]; y*=patch.mask[i]; }
        xs.push(x); ys.push(y);
    }
    pearson_correlation(&xs,&ys)
}
fn templated_track_region(image1:&FloatImage,image2:&FloatImage,
    x1:&[f64],y1:&[f64],options:&TrackRegionOptions,
    x2:&mut [f64],y2:&mut [f64],result:&mut TrackRegionResult) {
    if options.attempt_refine_before_brute {
        let mut modified = options.clone();
        modified.use_brute_initialization = false;
        modified.attempt_refine_before_brute = false;
        let (mut tx,mut ty) = (x2.to_vec(),y2.to_vec());
        templated_track_region(image1,image2,x1,y1,&modified,
                               &mut tx,&mut ty,result);
        if matches!(result.termination,
            TrackTermination::Convergence
            |TrackTermination::SourceOutOfBounds
            |TrackTermination::DestinationOutOfBounds
            |TrackTermination::InsufficientPatternArea) {
            x2.copy_from_slice(&tx);
            y2.copy_from_slice(&ty);
            return;
        }
    }
    if !all_in_bounds(image1,x1,y1) {
        result.termination = TrackTermination::SourceOutOfBounds;
        return;
    }
    if !all_in_bounds(image2,x2,y2) {
        result.termination = TrackTermination::DestinationOutOfBounds;
        return;
    }
    let (x2_original,y2_original) = (x2[..4].to_vec(),y2[..4].to_vec());
    let grad1 = blurred_image_and_derivatives(image1,options.sigma);
    let grad2 = blurred_image_and_derivatives(image2,options.sigma);
    result.used_brute_translation_initialization = false;
    if options.use_brute_initialization {
        // SearchAreaTooBigForDescent always returns true upstream.
        if !brute_translation_initialize(&grad1,options.image1_mask.as_ref(),
                image2,options.use_normalized_intensities,x1,y1,x2,y2) {
            result.termination = TrackTermination::InsufficientPatternArea;
            return;
        }
        result.used_brute_translation_initialization = true;
    }
    let mut warp = Warp::new(options.mode,x1,y1,x2,y2);
    let (nx,ny) = pick_sampling(x1,y1);
    if nx==0 || ny==0 {
        result.termination = TrackTermination::InsufficientPatternArea;
        return;
    }
    let canonical = compute_canonical_homography(x1,y1,nx,ny);
    let patch = compute_patch(options,&grad1,&canonical,nx,ny);
    let mut last_corners: Option<Vec<[f64;2]>> = None;
    let mut converged = false;
    let mut fell_out = false;
    for iteration in 0..options.max_iterations {
        result.num_iterations = iteration+1;
        let res = residuals(options,&patch,&grad2,&warp,&warp.parameters);
        let n = warp.parameters.len();
        let h = 1e-6;
        let mut jac = vec![vec![0.0;n];res.len()];
        for k in 0..n {
            let mut pk = warp.parameters.clone();
            pk[k] += h;
            let rk = residuals(options,&patch,&grad2,&warp,&pk);
            for i in 0..res.len() { jac[i][k]=(rk[i]-res[i])/h; }
        }
        // ESM: average source/destination gradients is approximated by
        // halving the Jacobian rows where use_esm (upstream scales src
        // derivative -0.5 and dst +0.5).
        if options.use_esm {
            for row in &mut jac { for v in row { *v *= 0.5; } }
        }
        // Regularization toward original quad (8 residuals upstream).
        let mut res_ext = res.clone();
        let mut jac_ext = jac.clone();
        if options.regularization_coefficient != 0.0 {
            for i in 0..4 {
                let d = warp.forward(&warp.parameters,x1[i],y1[i]);
                res_ext.push(options.regularization_coefficient*(d[0]-x2_original[i]));
                res_ext.push(options.regularization_coefficient*(d[1]-y2_original[i]));
                for axis in 0..2 {
                    let mut row = vec![0.0;n];
                    for k in 0..n {
                        let mut pk = warp.parameters.clone();
                        pk[k] += h;
                        let dk = warp.forward(&pk,x1[i],y1[i]);
                        row[k] = options.regularization_coefficient*(dk[axis]-d[axis])/h;
                    }
                    jac_ext.push(row);
                }
            }
        }
        match lm_step(&jac_ext,&res_ext,1e-9) {
            Some(step) => {
                for k in 0..n { warp.parameters[k] += step[k]; }
            }
            None => { result.termination = TrackTermination::Failure; return; }
        }
        let corners: Vec<[f64;2]> = (0..4)
            .map(|i| warp.forward(&warp.parameters,x1[i],y1[i])).collect();
        if !corners.iter().all(|c| in_bounds(image2,c[0],c[1])) {
            fell_out = true;
            break;
        }
        if let Some(last) = &last_corners {
            let max_change = corners.iter().zip(last)
                .map(|(a,b)| ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt())
                .fold(0.0f64,f64::max);
            if max_change < options.minimum_corner_shift_tolerance_pixels {
                converged = true;
                break;
            }
        }
        last_corners = Some(corners);
    }
    for i in 0..x2.len() {
        let d = warp.forward(&warp.parameters,x1[i],y1[i]);
        x2[i]=d[0]; y2[i]=d[1];
    }
    if fell_out {
        result.termination = TrackTermination::FellOutOfBounds;
        return;
    }
    if options.minimum_correlation > 0.0 {
        result.correlation = pearson(options,&patch,&grad2,&warp,&warp.parameters);
        if result.correlation < options.minimum_correlation {
            result.termination = TrackTermination::InsufficientCorrelation;
            return;
        }
    }
    result.termination = if converged { TrackTermination::Convergence }
                         else { TrackTermination::NoConvergence };
}
/// Track a planar quad (4 corners + num_extra_points) from image1 to
/// image2; x2/y2 hold the initial guess and receive the result.
pub fn track_region(image1:&FloatImage,image2:&FloatImage,
    x1:&[f64],y1:&[f64],options:&TrackRegionOptions,
    x2:&mut [f64],y2:&mut [f64],result:&mut TrackRegionResult) {
    templated_track_region(image1,image2,x1,y1,options,x2,y2,result);
}
/// Sample a planar patch through the canonical homography; mask (if
/// given) multiplies patch values. Returns warped position of the
/// 5th point (xs[4],ys[4]) in patch coordinates, as upstream.
pub fn sample_planar_patch(image:&FloatImage,xs:&[f64],ys:&[f64],
    num_samples_x:usize,num_samples_y:usize,mask:Option<&FloatImage>,
    patch:&mut FloatImage) -> Option<[f64;2]> {
    if !all_in_bounds(image,xs,ys) { return None; }
    *patch = FloatImage::with_channels(num_samples_x,num_samples_y,image.channels);
    let canonical = compute_canonical_homography(xs,ys,num_samples_x,num_samples_y);
    for r in 0..num_samples_y { for c in 0..num_samples_x {
        let v = mat3_vec(&canonical,&[c as f64,r as f64,1.0]);
        let pos = [v[0]/v[2],v[1]/v[2]];
        for d in 0..image.channels {
            let mut value = image.sample_linear(pos[1],pos[0],d);
            if let Some(m) = mask {
                value *= m.sample_linear(pos[1],pos[0],0);
            }
            patch.set_c(r,c,d,value);
        }
    } }
    let inv = mat3_inverse(&canonical)?;
    let v = mat3_vec(&inv,&[xs[4],ys[4],1.0]);
    Some([v[0]/v[2],v[1]/v[2]])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translation_warp_and_quad() {
        let warp = Warp::new(TrackMode::Translation,
            &[10.0,20.0,20.0,10.0],&[10.0,10.0,20.0,20.0],
            &[13.0,23.0,23.0,13.0],&[12.0,12.0,22.0,22.0]);
        assert_eq!(warp.forward(&warp.parameters,10.0,10.0),[13.0,12.0]);
    }
    #[test]
    fn tracks_translated_patch() {
        let mut image1 = FloatImage::new(80,80);
        let mut image2 = FloatImage::new(80,80);
        for y in 0..80 { for x in 0..80 {
            let v = ((x*7+y*13)%17) as f32/17.0;
            image1.set(y,x,v);
            if x>=3 && y>=2 { image2.set(y,x,image1.at(y-2,x-3)); }
        } }
        let x1 = [20.0,40.0,40.0,20.0];
        let y1 = [20.0,20.0,40.0,40.0];
        let (mut x2,mut y2) = (x1,y1);
        let mut result = TrackRegionResult::default();
        track_region(&image1,&image2,&x1,&y1,&TrackRegionOptions::default(),
                     &mut x2,&mut y2,&mut result);
        assert!(result.is_usable(), "{:?}", result.termination);
        assert!((x2[0]-23.0).abs() < 0.5 && (y2[0]-22.0).abs() < 0.5,
                "corner ({}, {})", x2[0], y2[0]);
    }
    #[test]
    fn out_of_bounds_source() {
        let image = FloatImage::new(50,50);
        let x1 = [-5.0,10.0,10.0,-5.0];
        let y1 = [10.0,10.0,20.0,20.0];
        let (mut x2,mut y2) = (x1,y1);
        let mut result = TrackRegionResult::default();
        track_region(&image,&image,&x1,&y1,&TrackRegionOptions::default(),
                     &mut x2,&mut y2,&mut result);
        assert_eq!(result.termination,TrackTermination::SourceOutOfBounds);
    }
}
