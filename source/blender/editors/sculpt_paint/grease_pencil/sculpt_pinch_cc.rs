//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_pinch.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_pinch.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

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

/// Influence is squared and scaled by 1/25 upstream.
pub const PINCH_SCALE: f32 = 25.0;
pub fn pinch_factor(influence: f32, invert: bool) -> f32 {
    let sq = influence * influence / PINCH_SCALE;
    if invert { 1.0 + sq } else { 1.0 - sq }
}
#[derive(Clone, Debug, Default)]
pub struct PinchOperation { pub invert: bool, pub prev: Vec2, pub started: bool }
impl PinchOperation {
    pub fn new(invert: bool) -> Self { Self { invert, prev: Vec2::default(), started: false } }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; self.started = true; }
    pub fn on_stroke_done(&mut self) { self.started = false; }
    /// Pull points toward mouse (invert: push away); handles likewise.
    pub fn on_stroke_extended(&mut self, positions: &mut [Vec3], view: &[Vec2],
        influences: &[f32], mask: &[usize], mouse: Vec2,
        handles_left: &mut [Vec3], view_left: &[Vec2], influences_left: &[f32],
        handles_right: &mut [Vec3], view_right: &[Vec2], influences_right: &[f32]) -> bool {
        for &i in mask {
            if i < positions.len() && i < view.len() && i < influences.len()
                && influences[i] > 0.0 {
                let f = 1.0 - pinch_factor(influences[i], self.invert);
                positions[i] = positions[i]
                    .add(project_delta(mouse.sub(view[i]).scale(f)));
            }
            for (handles, v, infl) in [(&mut *handles_left, view_left, influences_left),
                                       (&mut *handles_right, view_right, influences_right)] {
                if i < handles.len() && i < v.len() && i < infl.len() {
                    let f = 1.0 - pinch_factor(infl[i], self.invert);
                    handles[i] = handles[i].add(project_delta(mouse.sub(v[i]).scale(f)));
                }
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_pinch_operation(invert: bool) -> PinchOperation { PinchOperation::new(invert) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn pinch_toward() {
        assert!((pinch_factor(5.0, false) - 0.0).abs() < 1e-6);
        let mut op = new_pinch_operation(false);
        let mut p = vec![Vec3::default()];
        op.on_stroke_extended(&mut p, &[Vec2::default()], &[5.0], &[0], Vec2::new(10.0,0.0),
            &mut [], &[], &[], &mut [], &[], &[]);
        assert_eq!(p[0].x, 10.0);
    } }
