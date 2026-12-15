//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/vertex_replace.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/vertex_replace.cc";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written-partial: drawing/fill retrieval and projection are stand-ins; replace logic implemented";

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
pub struct VertexReplaceOperation { pub prev: Vec2 }
impl VertexReplaceOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
    /// Replace colour (alpha forced to 1 in mix colour) only where the
    /// existing colour has alpha > 0 and influence > 0.
    #[allow(clippy::too_many_arguments)]
    pub fn on_stroke_extended(&mut self, mouse: Vec2, brush_color: [f32; 3],
        do_points: bool, do_fill: bool,
        colors: &mut [Color4], influences: &[f32], mask: &[usize],
        fill_colors: &mut [Color4], fill_groups: &[Vec<usize>],
        fill_influences: &[f32]) -> bool {
        let replace = Color4::new(brush_color[0], brush_color[1], brush_color[2], 1.0);
        if do_points {
            for &i in mask {
                if i < colors.len() && i < influences.len()
                    && influences[i] > 0.0 && colors[i].a > 0.0 {
                    colors[i] = colors[i].interpolate(replace, influences[i]);
                }
            }
        }
        if do_fill {
            for (g, group) in fill_groups.iter().enumerate() {
                if group.is_empty() { continue; }
                let influence = fill_influences.get(g).copied().unwrap_or(0.0);
                let first = group[0];
                if first < fill_colors.len() && influence > 0.0 && fill_colors[first].a > 0.0 {
                    let c = fill_colors[first].interpolate(replace, influence);
                    for &ci in group { if ci < fill_colors.len() { fill_colors[ci] = c; } }
                }
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_vertex_replace_operation() -> VertexReplaceOperation { VertexReplaceOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn skips_transparent() {
        let mut op = new_vertex_replace_operation();
        let mut colors = vec![Color4::new(0.0,0.0,0.0,0.0), Color4::new(0.0,0.0,0.0,1.0)];
        op.on_stroke_extended(Vec2::default(), [1.0,1.0,1.0], true, false,
            &mut colors, &[1.0,1.0], &[0,1], &mut [], &[], &[]);
        assert_eq!(colors[0].r, 0.0); assert_eq!(colors[1].r, 1.0);
    } }
