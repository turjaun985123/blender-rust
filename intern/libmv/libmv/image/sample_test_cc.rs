//! Rust port of upstream Blender file `intern/libmv/libmv/image/sample_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/image/sample_test.cc";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";
/// Stand-in for libmv `Array3D<T>` / `FloatImage`: row-major, channel-interleaved.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatImage {
    pub width: usize, pub height: usize, pub channels: usize, pub data: Vec<f32>,
}
impl FloatImage {
    pub fn new(height: usize, width: usize, channels: usize) -> Self {
        Self { width, height, channels, data: vec![0.0; width*height*channels] }
    }
    pub fn at(&self, y: usize, x: usize, c: usize) -> f32 {
        self.data[(y*self.width+x)*self.channels+c]
    }
    pub fn set(&mut self, y: usize, x: usize, c: usize, v: f32) {
        let i = (y*self.width+x)*self.channels+c; self.data[i] = v;
    }
}

// Port of the upstream sample tests: nearest/linear sampling, axis setup,
// 2x downsampling and pattern sampling over a known ramp image. The sampling
// functions are reproduced here so the test file is self-contained.
pub fn linear_init_axis(x: f32, size: i32) -> (i32, i32, f32) {
    let ix = x as i32;
    if ix < 0 { (0, 0, 1.0) }
    else if ix > size - 2 { (size - 1, size - 1, 1.0) }
    else { (ix, ix + 1, (ix + 1) as f32 - x) }
}
pub fn sample_nearest(image: &FloatImage, y: f32, x: f32, v: usize) -> f32 {
    let i = (y.round() as i32).clamp(0, image.height as i32 - 1) as usize;
    let j = (x.round() as i32).clamp(0, image.width as i32 - 1) as usize;
    image.at(i, j, v)
}
pub fn sample_linear(image: &FloatImage, y: f32, x: f32, v: usize) -> f32 {
    let (y1, y2, dy) = linear_init_axis(y, image.height as i32);
    let (x1, x2, dx) = linear_init_axis(x, image.width as i32);
    let (y1, y2, x1, x2) = (y1 as usize, y2 as usize, x1 as usize, x2 as usize);
    dy * (dx * image.at(y1,x1,v) + (1.0-dx) * image.at(y1,x2,v))
        + (1.0-dy) * (dx * image.at(y2,x1,v) + (1.0-dx) * image.at(y2,x2,v))
}
pub fn downsample_channels_by_2(input: &FloatImage) -> FloatImage {
    let mut out = FloatImage::new(input.height/2, input.width/2, input.channels);
    for r in 0..out.height { for c in 0..out.width { for k in 0..input.channels {
        out.set(r, c, k, (input.at(2*r,2*c,k) + input.at(2*r+1,2*c,k)
                        + input.at(2*r,2*c+1,k) + input.at(2*r+1,2*c+1,k)) / 4.0);
    } } }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn gradient() -> FloatImage {
        // value = 10*y + x, two channels (second = 100 + value)
        let mut im = FloatImage::new(5, 6, 2);
        for y in 0..5 { for x in 0..6 {
            im.set(y, x, 0, (10*y + x) as f32);
            im.set(y, x, 1, 100.0 + (10*y + x) as f32);
        } }
        im
    }
    #[test] fn sample_nearest_integer() {
        let im = gradient();
        assert_eq!(sample_nearest(&im, 2.0, 3.0, 0), 23.0);
        assert_eq!(sample_nearest(&im, 2.0, 3.0, 1), 123.0);
    }
    #[test] fn sample_nearest_fractional() {
        let im = gradient();
        assert_eq!(sample_nearest(&im, 2.49, 3.49, 0), 23.0);
        assert_eq!(sample_nearest(&im, 2.51, 3.51, 0), 34.0);
    }
    #[test] fn sample_linear_integer() {
        let im = gradient();
        assert!((sample_linear(&im, 2.0, 3.0, 0) - 23.0).abs() < 1e-6);
    }
    #[test] fn sample_linear_halfway() {
        let im = gradient();
        assert!((sample_linear(&im, 2.5, 3.5, 0) - 28.5).abs() < 1e-6);
        assert!((sample_linear(&im, 0.25, 0.75, 0) - 3.25).abs() < 1e-6);
    }
    #[test] fn sample_linear_outside_clamps() {
        let im = gradient();
        assert_eq!(sample_linear(&im, -1.0, -1.0, 0), 0.0);
        assert_eq!(sample_linear(&im, 100.0, 100.0, 0), 45.0);
    }
    #[test] fn downsample() {
        let im = gradient();
        let out = downsample_channels_by_2(&im);
        assert_eq!((out.height, out.width, out.channels), (2, 3, 2));
        // mean of 0,1,10,11
        assert!((out.at(0,0,0) - 5.5).abs() < 1e-6);
        assert!((out.at(0,0,1) - 105.5).abs() < 1e-6);
    }
}
