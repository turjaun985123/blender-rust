//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_push.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_push.cc";
pub const ORIGINAL_LINES: u32 = 108;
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

#[derive(Clone, Debug, Default)]
pub struct PushOperation { pub prev: Vec2, pub started: bool, pub positions_changed: bool }
impl PushOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; self.started = true; }
    pub fn on_stroke_done(&mut self) { self.started = false; }
    /// Move points (and bezier handles, with their own influences) by
    /// mouse_delta * influence. Handle slices may be empty.
    pub fn on_stroke_extended(&mut self, positions: &mut [Vec3], view: &[Vec2],
        influences: &[f32], mask: &[usize], mouse: Vec2,
        handles_left: &mut [Vec3], influences_left: &[f32],
        handles_right: &mut [Vec3], influences_right: &[f32]) -> bool {
        let delta = mouse.sub(self.prev);
        for &i in mask {
            if i < positions.len() && i < influences.len() && influences[i] > 0.0 {
                let _ = view.get(i);
                positions[i] = positions[i].add(project_delta(delta.scale(influences[i])));
            }
            if i < handles_left.len() && i < influences_left.len() {
                handles_left[i] = handles_left[i]
                    .add(project_delta(delta.scale(influences_left[i])));
            }
            if i < handles_right.len() && i < influences_right.len() {
                handles_right[i] = handles_right[i]
                    .add(project_delta(delta.scale(influences_right[i])));
            }
        }
        self.positions_changed = true; self.prev = mouse; true
    }
}
pub fn new_push_operation() -> PushOperation { PushOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn pushes_by_influence() {
        let mut op = new_push_operation(); op.on_stroke_begin(Vec2::default());
        let mut p = vec![Vec3::default()];
        op.on_stroke_extended(&mut p, &[Vec2::default()], &[0.5], &[0],
            Vec2::new(10.0, 0.0), &mut [], &[], &mut [], &[]);
        assert_eq!(p[0].x, 5.0);
    } }
