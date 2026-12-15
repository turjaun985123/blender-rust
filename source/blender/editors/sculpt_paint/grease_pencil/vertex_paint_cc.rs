//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/vertex_paint.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/vertex_paint.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: blend-mode colour mixing beyond Mix and drawing/fill retrieval are stand-ins";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendMode { Mix, Add, Subtract, Multiply, Screen, Overlay, Darken, Lighten }
pub fn mix_colors(mode: BlendMode, base: Color4, paint: Color4, factor: f32) -> Color4 {
    let f = factor.clamp(0.0, 1.0);
    let blend = |a: f32, b: f32| match mode {
        BlendMode::Mix => b,
        BlendMode::Add => a + b,
        BlendMode::Subtract => a - b,
        BlendMode::Multiply => a * b,
        BlendMode::Screen => 1.0 - (1.0 - a) * (1.0 - b),
        BlendMode::Overlay => if a < 0.5 { 2.0*a*b } else { 1.0 - 2.0*(1.0-a)*(1.0-b) },
        BlendMode::Darken => a.min(b),
        BlendMode::Lighten => a.max(b),
    };
    Color4::new(base.r + (blend(base.r, paint.r) - base.r) * f,
                base.g + (blend(base.g, paint.g) - base.g) * f,
                base.b + (blend(base.b, paint.b) - base.b) * f,
                base.a + (paint.a - base.a) * f)
}
/// Paint one colour: unpremultiply, blend, premultiply (upstream order).
pub fn paint_color(color: Color4, mix: Color4, mode: BlendMode, influence: f32) -> Color4 {
    mix_colors(mode, color.unpremultiply(), mix, influence).premultiply()
}
pub fn erase_color(mut color: Color4, influence: f32) -> Color4 {
    color.a = (color.a - influence).max(0.0); color
}
#[derive(Clone, Debug, Default)]
pub struct VertexPaintOperation { pub invert: bool, pub prev: Vec2 }
impl VertexPaintOperation {
    pub fn new(invert: bool) -> Self { Self { invert, prev: Vec2::default() } }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
    #[allow(clippy::too_many_arguments)]
    pub fn on_stroke_extended(&mut self, mouse: Vec2, brush_color: [f32; 3],
        mode: BlendMode, do_points: bool, do_fill: bool,
        colors: &mut [Color4], influences: &[f32], mask: &[usize],
        fill_colors: &mut [Color4], fill_groups: &[Vec<usize>],
        fill_influences: &[f32]) -> bool {
        let mix = Color4::new(brush_color[0], brush_color[1], brush_color[2], 1.0);
        if do_points {
            for &i in mask {
                if i < colors.len() && i < influences.len() {
                    colors[i] = if self.invert { erase_color(colors[i], influences[i]) }
                                else { paint_color(colors[i], mix, mode, influences[i]) };
                }
            }
        }
        if do_fill {
            for (g, group) in fill_groups.iter().enumerate() {
                if group.is_empty() { continue; }
                let influence = fill_influences.get(g).copied().unwrap_or(0.0);
                let first = group[0];
                if first < fill_colors.len() {
                    let c = if self.invert { erase_color(fill_colors[first], influence) }
                            else { paint_color(fill_colors[first], mix, mode, influence) };
                    for &ci in group { if ci < fill_colors.len() { fill_colors[ci] = c; } }
                }
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_vertex_paint_operation(invert: bool) -> VertexPaintOperation {
    VertexPaintOperation::new(invert)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn paint_and_erase() {
        let mut op = new_vertex_paint_operation(false);
        let mut colors = vec![Color4::new(0.0,0.0,0.0,1.0)];
        op.on_stroke_extended(Vec2::default(), [1.0,0.0,0.0], BlendMode::Mix,
            true, false, &mut colors, &[1.0], &[0], &mut [], &[], &[]);
        assert_eq!(colors[0].r, 1.0);
        assert_eq!(erase_color(colors[0], 0.25).a, 0.75);
    } }
