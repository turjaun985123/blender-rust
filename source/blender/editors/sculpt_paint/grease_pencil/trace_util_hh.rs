//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/trace_util.hh`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/trace_util.hh";
pub const ORIGINAL_LINES: u32 = 196;
pub const STATUS: &str = "written-partial: potrace types are stand-ins; bitmap word packing implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Color4 {
    pub fn new(r:f32,g:f32,b:f32,a:f32)->Self{Self{r,g,b,a}}
    pub fn interpolate(self, o: Self, f: f32) -> Self {
        Self::new(self.r+(o.r-self.r)*f, self.g+(o.g-self.g)*f,
                  self.b+(o.b-self.b)*f, self.a+(o.a-self.a)*f)
    }
    pub fn premultiply(self) -> Self {
        Self::new(self.r*self.a, self.g*self.a, self.b*self.a, self.a)
    }
    pub fn unpremultiply(self) -> Self {
        if self.a > 0.0 { Self::new(self.r/self.a, self.g/self.a, self.b/self.a, self.a) }
        else { self }
    }
}
pub const FILL_GRAIN_SIZE: usize = 1024;

/// Word size in bytes / bits, MSB is leftmost pixel (potrace layout).
pub const BM_WORDSIZE: usize = 8;
pub const BM_WORDBITS: usize = 8 * BM_WORDSIZE;
pub const BM_HIBIT: u64 = 1u64 << (BM_WORDBITS - 1);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum TurnPolicy {
    Foreground = 0, Background = 1, Left = 2, Right = 3,
    Minority = 4, Majority = 5, Random = 6,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceParams {
    pub size_threshold: i32,
    pub turn_policy: TurnPolicy,
    pub alpha_max: f32,
    pub optimize_curves: bool,
    pub optimize_tolerance: f32,
}
impl Default for TraceParams {
    fn default() -> Self {
        Self { size_threshold: 2, turn_policy: TurnPolicy::Minority,
               alpha_max: 1.0, optimize_curves: true, optimize_tolerance: 0.2 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bitmap { pub w: i32, pub h: i32, pub dy: i32, pub map: Vec<u64> }
impl Bitmap {
    pub fn get(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return false; }
        let word = self.map[(y * self.dy + x / BM_WORDBITS as i32) as usize];
        word & (BM_HIBIT >> (x as usize & (BM_WORDBITS - 1))) != 0
    }
    pub fn set(&mut self, x: i32, y: i32, value: bool) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return; }
        let idx = (y * self.dy + x / BM_WORDBITS as i32) as usize;
        let mask = BM_HIBIT >> (x as usize & (BM_WORDBITS - 1));
        if value { self.map[idx] |= mask; } else { self.map[idx] &= !mask; }
    }
}
pub fn create_bitmap(size: (i32, i32)) -> Option<Bitmap> {
    if size.0 <= 0 || size.1 <= 0 { return None; }
    let dy = (size.0 + BM_WORDBITS as i32 - 1) / BM_WORDBITS as i32;
    Some(Bitmap { w: size.0, h: size.1, dy,
                  map: vec![0; (dy * size.1) as usize] })
}
/// Threshold float colours into a bitmap (foreground = fn returns true).
pub fn image_to_bitmap<F: Fn(Color4) -> bool>(width: i32, height: i32,
                                              colors: &[Color4], f: F) -> Option<Bitmap> {
    let mut bm = create_bitmap((width, height))?;
    for y in 0..height {
        for x in 0..width {
            if let Some(c) = colors.get((y * width + x) as usize) {
                bm.set(x, y, f(*c));
            }
        }
    }
    Some(bm)
}
pub fn bitmap_to_image(bm: &Bitmap) -> Vec<[u8; 4]> {
    let mut out = Vec::with_capacity((bm.w * bm.h) as usize);
    for y in 0..bm.h {
        for x in 0..bm.w {
            out.push(if bm.get(x, y) { [0,0,0,255] } else { [255,255,255,255] });
        }
    }
    out
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn packing_and_defaults() {
        assert_eq!(TraceParams::default().size_threshold, 2);
        let colors = vec![Color4::new(0.0,0.0,0.0,1.0), Color4::new(1.0,1.0,1.0,1.0)];
        let bm = image_to_bitmap(2, 1, &colors, |c| c.r < 0.5).unwrap();
        assert!(bm.get(0,0)); assert!(!bm.get(1,0));
        assert_eq!(bm.map[0] & BM_HIBIT, BM_HIBIT);
    } }
