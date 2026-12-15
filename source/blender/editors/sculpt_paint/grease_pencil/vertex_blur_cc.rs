//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/vertex_blur.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/vertex_blur.cc";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written-partial: drawing/curve-mask retrieval and projection are stand-ins; per-curve blur logic implemented";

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

#[derive(Clone, Debug, Default)]
pub struct VertexBlurOperation { pub prev: Vec2 }
impl VertexBlurOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
    /// Per curve: average coloured points strictly inside brush radius
    /// (squared-distance test), then mix that average into the curve's
    /// coloured points by brush influence.
    pub fn on_stroke_extended(&mut self, mouse: Vec2, radius: f32,
        colors: &mut [Color4], view: &[Vec2], influences: &[f32],
        curves: &[(usize, usize)]) -> bool {
        let radius_squared = radius * radius;
        let mut changed = false;
        for &(start, len) in curves {
            let points: Vec<usize> = (start..start + len)
                .filter(|&i| i < colors.len() && i < view.len()).collect();
            let (mut sum, mut count) = ([0.0f32; 3], 0usize);
            for &i in &points {
                let d = mouse.sub(view[i]);
                if colors[i].a > 0.0 && d.dot(d) < radius_squared {
                    sum[0] += colors[i].r; sum[1] += colors[i].g;
                    sum[2] += colors[i].b; count += 1;
                }
            }
            if count == 0 { continue; }
            let n = count as f32;
            let mix = Color4::new(sum[0]/n, sum[1]/n, sum[2]/n, 1.0);
            for &i in &points {
                if i < influences.len() && colors[i].a > 0.0 && influences[i] > 0.0 {
                    colors[i] = colors[i].interpolate(mix, influences[i]);
                    changed = true;
                }
            }
        }
        self.prev = mouse; changed
    }
}
pub fn new_vertex_blur_operation() -> VertexBlurOperation { VertexBlurOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn blurs_curve_to_average() {
        let mut op = new_vertex_blur_operation();
        let mut colors = vec![Color4::new(1.0,0.0,0.0,1.0), Color4::new(0.0,0.0,1.0,1.0)];
        let view = vec![Vec2::default(), Vec2::new(1.0,0.0)];
        assert!(op.on_stroke_extended(Vec2::default(), 10.0, &mut colors, &view,
            &[1.0,0.0], &[(0,2)]));
        assert_eq!(colors[0].r, 0.5); assert_eq!(colors[1].b, 1.0);
    } }
