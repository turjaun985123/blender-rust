//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/tint.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/tint.cc";
pub const ORIGINAL_LINES: u32 = 349;
pub const STATUS: &str = "written-partial: drawing retrieval/projection/curve-mapping are stand-ins; tint stroke/fill logic implemented";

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

pub const CURVE_GRAIN_SIZE: usize = 512;
/// Fill tint is attenuated by 1/100 for smoother tinting.
pub const FILL_STRENGTH_DIVISOR: f32 = 100.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexMode { Stroke, Fill, Both }
impl VertexMode {
    pub fn tint_strokes(self) -> bool { matches!(self, Self::Stroke | Self::Both) }
    pub fn tint_fills(self) -> bool { matches!(self, Self::Fill | Self::Both) }
}
pub fn point_inside_stroke(points: &[Vec2], mouse: Vec2) -> bool {
    if points.is_empty() { return false; }
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        lo = Vec2::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = Vec2::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    if mouse.x < lo.x || mouse.x > hi.x || mouse.y < lo.y || mouse.y > hi.y {
        return false;
    }
    // Even-odd polygon test.
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        if (points[i].y > mouse.y) != (points[j].y > mouse.y)
            && mouse.x < (points[j].x - points[i].x) * (mouse.y - points[i].y)
                         / (points[j].y - points[i].y) + points[i].x {
            inside = !inside;
        }
        j = i;
    }
    inside
}
/// Alpha-over style tint of a straight-alpha colour.
pub fn tint_color(color: Color4, tint: Color4, influence: f32) -> Color4 {
    let premul = color.premultiply();
    let rgb = [premul.r + (tint.r - premul.r) * influence,
               premul.g + (tint.g - premul.g) * influence,
               premul.b + (tint.b - premul.b) * influence];
    let alpha = color.a * (1.0 - influence) + influence;
    Color4::new(rgb[0], rgb[1], rgb[2], alpha).unpremultiply()
}
#[derive(Clone, Debug, Default)]
pub struct TintOperation {
    pub radius: f32, pub strength: f32, pub temp_eraser: bool,
    pub active_layer_only: bool, pub color: Color4,
}
impl TintOperation {
    pub fn new(temp_eraser: bool) -> Self {
        Self { radius: 0.0, strength: 0.0, temp_eraser,
               active_layer_only: false, color: Color4::new(0.0,0.0,0.0,1.0) }
    }
    pub fn on_stroke_begin(&mut self, radius: f32, strength: f32, brush_color: [f32; 3]) {
        self.radius = radius; self.strength = strength;
        self.color = Color4::new(brush_color[0], brush_color[1], brush_color[2], 1.0);
    }
    pub fn on_stroke_done(&mut self) {}
    pub fn tint_strokes(&self, curves: &[(usize, usize)], screen: &[Vec2],
        mouse: Vec2, radius: f32, strength: f32,
        vertex_colors: &mut [Color4], touched: &mut [bool],
        falloff: &dyn Fn(f32, f32) -> f32) {
        for (curve, &(start, len)) in curves.iter().enumerate() {
            for point in start..start + len {
                if point >= screen.len() || point >= vertex_colors.len() { continue; }
                let distance = screen[point].distance(mouse);
                let influence = strength * falloff(distance, radius);
                if influence <= 0.0 { continue; }
                if self.temp_eraser {
                    vertex_colors[point].a =
                        (vertex_colors[point].a - influence).max(0.0);
                } else {
                    vertex_colors[point] =
                        tint_color(vertex_colors[point], self.color, influence);
                }
                if curve < touched.len() { touched[curve] = true; }
            }
        }
    }
    pub fn tint_fills(&self, curves: &[(usize, usize)], screen: &[Vec2],
        mouse: Vec2, fill_strength: f32,
        fill_colors: &mut [Color4], touched: &mut [bool]) {
        for (curve, &(start, len)) in curves.iter().enumerate() {
            if curve >= fill_colors.len() { continue; }
            let stroke_touched = touched.get(curve).copied().unwrap_or(false);
            let inside = point_inside_stroke(
                &screen[start.min(screen.len())..(start + len).min(screen.len())], mouse);
            if !stroke_touched && !inside { continue; }
            if self.temp_eraser {
                fill_colors[curve].a = (fill_colors[curve].a - fill_strength).max(0.0);
            } else {
                fill_colors[curve] = tint_color(fill_colors[curve], self.color, fill_strength);
            }
            if curve < touched.len() { touched[curve] = true; }
        }
    }
    /// Pressure curves are identity stand-ins; strength/fill clamped.
    #[allow(clippy::too_many_arguments)]
    pub fn execute_tint(&self, mouse: Vec2, pressure: f32,
        use_size_pressure: bool, use_alpha_pressure: bool, mode: VertexMode,
        curves: &[(usize, usize)], screen: &[Vec2],
        vertex_colors: &mut [Color4], fill_colors: &mut [Color4],
        falloff: &dyn Fn(f32, f32) -> f32) -> bool {
        let radius = self.radius * if use_size_pressure { pressure } else { 1.0 };
        let raw_strength = self.strength * if use_alpha_pressure { pressure } else { 1.0 };
        let strength = raw_strength.clamp(0.0, 1.0);
        let fill_strength = (raw_strength / FILL_STRENGTH_DIVISOR).clamp(0.0, 1.0);
        let mut touched = vec![false; curves.len()];
        if mode.tint_strokes() {
            self.tint_strokes(curves, screen, mouse, radius, strength,
                              vertex_colors, &mut touched, falloff);
        }
        if mode.tint_fills() && !fill_colors.is_empty() {
            self.tint_fills(curves, screen, mouse, fill_strength, fill_colors, &mut touched);
        }
        touched.iter().any(|t| *t)
    }
}
pub fn new_tint_operation(temp_eraser: bool) -> TintOperation { TintOperation::new(temp_eraser) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tint_and_fill_attenuation() {
        let mut op = new_tint_operation(false);
        op.on_stroke_begin(10.0, 1.0, [1.0, 0.0, 0.0]);
        let mut vc = vec![Color4::new(0.0,0.0,0.0,1.0)];
        let mut fc = vec![Color4::new(0.0,0.0,0.0,1.0)];
        let changed = op.execute_tint(Vec2::default(), 1.0, false, false, VertexMode::Both,
            &[(0,1)], &[Vec2::default()], &mut vc, &mut fc, &|_,_| 1.0);
        assert!(changed); assert_eq!(vc[0].r, 1.0);
        assert!(fc[0].r > 0.0 && fc[0].r < 0.1);
    } }
