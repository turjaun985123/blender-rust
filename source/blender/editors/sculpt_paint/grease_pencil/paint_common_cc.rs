//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/paint_common.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/paint_common.cc";
pub const ORIGINAL_LINES: u32 = 877;
pub const STATUS: &str = "written-partial: context/drawing retrieval, view projection, crazyspace deformation and auto-masking are stand-ins";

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
}
pub const GRAIN_SIZE: usize = 4096;

pub const INVALID_SCREEN_POSITION: f32 = -1e10;
/// Auto-masking stroke-distance threshold in pixels (upstream).
pub const STROKE_DISTANCE_THRESHOLD: f32 = 20.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brush {
    pub radius: f32, pub alpha: f32, pub use_size_pressure: bool,
    pub use_alpha_pressure: bool, pub invert: bool,
    /// Falloff curve sampled as (distance/radius) -> strength, linear interp.
    pub falloff: [(f32, f32); 3],
}
impl Default for Brush {
    fn default() -> Self { Self { radius: 25.0, alpha: 1.0, use_size_pressure: false,
        use_alpha_pressure: false, invert: false,
        falloff: [(0.0, 1.0), (0.5, 0.7), (1.0, 0.0)] } }
}
impl Brush {
    pub fn curve_strength(&self, distance: f32, radius: f32) -> f32 {
        if radius <= 0.0 || distance >= radius { return 0.0; }
        let t = distance / radius;
        for w in self.falloff.windows(2) {
            if t >= w[0].0 && t <= w[1].0 {
                let f = if w[1].0 > w[0].0 { (t - w[0].0) / (w[1].0 - w[0].0) } else { 0.0 };
                return w[0].1 + (w[1].1 - w[0].1) * f;
            }
        }
        0.0
    }
    /// Sensitivity curve stand-in: identity unless pressure scaling enabled.
    pub fn sensitivity(&self, pressure: f32) -> f32 { pressure.clamp(0.0, 1.0) }
}
pub fn brush_radius(brush: &Brush, pressure: f32) -> f32 {
    if brush.use_size_pressure { brush.radius * brush.sensitivity(pressure) } else { brush.radius }
}
fn influence_base(brush: &Brush, pressure: f32, multi_frame_falloff: f32) -> f32 {
    let p = if brush.use_alpha_pressure { pressure } else { 1.0 };
    brush.alpha * p * multi_frame_falloff
}
pub fn brush_point_influence(brush: &Brush, co: Vec2, mouse: Vec2, pressure: f32,
                             multi_frame_falloff: f32) -> f32 {
    let radius = brush_radius(brush, pressure);
    influence_base(brush, pressure, multi_frame_falloff)
        * brush.curve_strength(mouse.distance(co), radius)
}
/// 0 inside polygon, else distance to nearest vertex (upstream semantics).
pub fn closest_distance_to_surface_2d(pt: Vec2, verts: &[Vec2]) -> f32 {
    if verts.is_empty() { return f32::MAX; }
    let mut j = verts.len() - 1;
    let mut inside = false;
    let mut distance = f32::MAX;
    for i in 0..verts.len() {
        if (verts[i].y > pt.y) != (verts[j].y > pt.y)
            && pt.x < (verts[j].x - verts[i].x) * (pt.y - verts[i].y)
                      / (verts[j].y - verts[i].y) + verts[i].x {
            inside = !inside;
        }
        distance = distance.min(pt.distance(verts[i]));
        j = i;
    }
    if inside { 0.0 } else { distance }
}
pub fn brush_fill_influence(brush: &Brush, fill_positions: &[Vec2], mouse: Vec2,
                            pressure: f32, multi_frame_falloff: f32) -> f32 {
    let radius = brush_radius(brush, pressure);
    let distance = closest_distance_to_surface_2d(mouse, fill_positions);
    influence_base(brush, pressure, multi_frame_falloff) * brush.curve_strength(distance, radius)
}
/// Mask of selected points with positive influence, plus gathered influences.
/// Upstream compares integer-rounded coords against radius squared.
pub fn brush_point_influence_mask(brush: &Brush, mouse: Vec2, pressure: f32,
    multi_frame_falloff: f32, selection: &[usize], view_positions: &[Vec2])
    -> (Vec<usize>, Vec<f32>) {
    if selection.is_empty() || view_positions.is_empty() { return (Vec::new(), Vec::new()); }
    let radius = brush_radius(brush, pressure);
    let base = influence_base(brush, pressure, multi_frame_falloff);
    let mval = Vec2::new(mouse.x.round(), mouse.y.round());
    let (mut mask, mut influences) = (Vec::new(), Vec::new());
    for &point in selection {
        let Some(&co) = view_positions.get(point) else { continue };
        if co.x == INVALID_SCREEN_POSITION && co.y == INVALID_SCREEN_POSITION { continue; }
        let ico = Vec2::new(co.x as i32 as f32, co.y as i32 as f32);
        let d2 = ico.sub(mval).dot(ico.sub(mval));
        if d2 > radius * radius { continue; }
        let influence = base * brush.curve_strength(d2.sqrt(), radius);
        if influence > 0.0 { mask.push(point); influences.push(influence); }
    }
    (mask, influences)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushDrawMode { Active, Material, VertexColor }
pub fn brush_using_vertex_color(mode: BrushDrawMode, material_pinned_vertex: bool) -> bool {
    match mode {
        BrushDrawMode::VertexColor => true,
        BrushDrawMode::Material => false,
        BrushDrawMode::Active => material_pinned_vertex,
    }
}
pub fn is_brush_inverted(brush: &Brush, stroke_invert: bool) -> bool { brush.invert ^ stroke_invert }
/// Curve-mapping initialisation list from init_brush (names only, stand-in).
pub const INIT_BRUSH_CURVES: &[&str] = &["curve_distance_falloff", "curve_strength",
    "curve_rand_strength", "curve_sensitivity", "curve_jitter", "curve_rand_pressure",
    "curve_rand_uv", "curve_rand_hue", "curve_rand_saturation", "curve_rand_value"];
pub fn init_brush(brush: &mut Brush) {
    if brush.radius < 0.0 { brush.radius = 0.0; }
    brush.alpha = brush.alpha.clamp(0.0, 1.0);
}
/// Editable-point selection stand-in: selected, visible, unlocked.
pub fn point_mask_for_stroke_operation(selected: &[bool], use_selection_masking: bool,
                                       editable: &[bool]) -> Vec<usize> {
    (0..editable.len()).filter(|&i| editable[i]
        && (!use_selection_masking || selected.get(i).copied().unwrap_or(false))).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn influence_and_surface() {
        let b = Brush::default();
        assert!(brush_point_influence(&b, Vec2::new(0.0,0.0), Vec2::new(0.0,0.0), 1.0, 1.0) > 0.9);
        assert_eq!(brush_point_influence(&b, Vec2::new(100.0,0.0), Vec2::default(), 1.0, 1.0), 0.0);
        let square = [Vec2::new(0.0,0.0),Vec2::new(10.0,0.0),Vec2::new(10.0,10.0),Vec2::new(0.0,10.0)];
        assert_eq!(closest_distance_to_surface_2d(Vec2::new(5.0,5.0), &square), 0.0);
        assert!(closest_distance_to_surface_2d(Vec2::new(20.0,5.0), &square) > 0.0);
        let (m, _) = brush_point_influence_mask(&b, Vec2::default(), 1.0, 1.0,
            &[0,1], &[Vec2::default(), Vec2::new(999.0,0.0)]);
        assert_eq!(m, vec![0]);
    }
}
