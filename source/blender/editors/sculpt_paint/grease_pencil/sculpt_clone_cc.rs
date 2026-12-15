//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_clone.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_clone.cc";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: clipboard paste and view projection are stand-ins; one-copy-at-begin placement implemented";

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

#[derive(Clone, Debug, Default)]
pub struct CloneOperation { pub prev: Vec2, pub pasted_points: Vec<usize> }
pub fn bounds_center(positions: &[Vec3], indices: &[usize]) -> Option<Vec3> {
    if indices.is_empty() { return None; }
    let (mut lo, mut hi) = (Vec3::new(f32::MAX,f32::MAX,f32::MAX),
                            Vec3::new(f32::MIN,f32::MIN,f32::MIN));
    for &i in indices {
        let p = *positions.get(i)?;
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    Some(lo.add(hi).scale(0.5))
}
impl CloneOperation {
    pub fn new() -> Self { Self::default() }
    /// Only one copy per stroke, on the active layer only; the pasted
    /// strokes are translated so their bounds centre lands on the mouse.
    /// `view_center` is the projected bounds centre (None = projection failed).
    pub fn on_stroke_begin(&mut self, mouse: Vec2, is_active_layer: bool,
        positions: &mut [Vec3], pasted: &[usize], view_center: Option<Vec2>,
        handles_left: &mut [Vec3], handles_right: &mut [Vec3]) -> bool {
        self.prev = mouse;
        if !is_active_layer || pasted.is_empty() { return false; }
        let Some(center) = view_center else { return false };
        let delta = mouse.sub(center);
        for &i in pasted {
            if i < positions.len() { positions[i] = positions[i].add(project_delta(delta)); }
            if i < handles_left.len() { handles_left[i] = handles_left[i].add(project_delta(delta)); }
            if i < handles_right.len() { handles_right[i] = handles_right[i].add(project_delta(delta)); }
        }
        self.pasted_points = pasted.to_vec();
        true
    }
    /// Extended samples only track the mouse (stamp behaviour upstream).
    pub fn on_stroke_extended(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
}
pub fn new_clone_operation() -> CloneOperation { CloneOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn active_layer_only() {
        let mut op = new_clone_operation();
        let mut p = vec![Vec3::default()];
        assert!(!op.on_stroke_begin(Vec2::new(5.0,0.0), false, &mut p, &[0],
            Some(Vec2::default()), &mut [], &mut []));
        assert!(op.on_stroke_begin(Vec2::new(5.0,0.0), true, &mut p, &[0],
            Some(Vec2::default()), &mut [], &mut []));
        assert_eq!(p[0].x, 5.0);
        assert_eq!(bounds_center(&p, &[0]), Some(Vec3::new(5.0,0.0,0.0)));
    } }
