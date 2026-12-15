//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/vertex_average.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/vertex_average.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written-partial: drawing/fill retrieval and projection are stand-ins; average-then-mix logic implemented";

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

/// Average colour of points (alpha>0) strictly inside brush radius.
pub fn average_color_under_brush(colors: &[Color4], view: &[Vec2], mask: &[usize],
                                 mouse: Vec2, radius: f32) -> Option<Color4> {
    let (mut sum, mut count) = ([0.0f32; 3], 0usize);
    for &i in mask {
        if let (Some(c), Some(p)) = (colors.get(i), view.get(i)) {
            if c.a > 0.0 && mouse.sub(*p).dot(mouse.sub(*p)) < radius * radius {
                sum[0] += c.r; sum[1] += c.g; sum[2] += c.b; count += 1;
            }
        }
    }
    if count == 0 { return None; }
    let n = count as f32;
    Some(Color4::new(sum[0]/n, sum[1]/n, sum[2]/n, 1.0))
}
#[derive(Clone, Debug, Default)]
pub struct VertexAverageOperation { pub prev: Vec2 }
impl VertexAverageOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
    /// Mix the brush-area average into points; fills use max fill influence
    /// and one shared colour per fill group.
    pub fn on_stroke_extended(&mut self, mouse: Vec2, radius: f32,
        colors: &mut [Color4], view: &[Vec2], influences: &[f32], mask: &[usize],
        fill_colors: &mut [Color4], fill_groups: &[Vec<usize>],
        fill_influences: &[f32]) -> bool {
        let Some(mix) = average_color_under_brush(colors, view, mask, mouse, radius)
            else { return false };
        for &i in mask {
            if i < colors.len() && i < influences.len() {
                colors[i] = colors[i].interpolate(mix, influences[i]);
            }
        }
        for (g, group) in fill_groups.iter().enumerate() {
            if group.is_empty() { continue; }
            let influence = fill_influences.get(g).copied().unwrap_or(0.0);
            let first = group[0];
            if first < fill_colors.len() {
                let mixed = fill_colors[first].interpolate(mix, influence);
                for &c in group { if c < fill_colors.len() { fill_colors[c] = mixed; } }
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_vertex_average_operation() -> VertexAverageOperation { VertexAverageOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn averages() {
        let mut op = new_vertex_average_operation();
        let mut colors = vec![Color4::new(1.0,0.0,0.0,1.0), Color4::new(0.0,0.0,1.0,1.0)];
        let view = vec![Vec2::default(), Vec2::new(1.0,0.0)];
        assert!(op.on_stroke_extended(Vec2::default(), 10.0, &mut colors, &view,
            &[1.0,1.0], &[0,1], &mut [], &[], &[]));
        assert_eq!(colors[0], Color4::new(0.5,0.0,0.5,1.0));
    } }
