//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_twist.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_twist.cc";
pub const ORIGINAL_LINES: u32 = 133;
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

/// One degree in radians; upstream angle = DEG2RAD(+-1) * influence.
pub const DEG2RAD_1: f32 = 0.017453292519943295;
pub fn twist_angle(influence: f32, invert: bool) -> f32 {
    (if invert { -DEG2RAD_1 } else { DEG2RAD_1 }) * influence
}
/// Rotate a screen-space point around `center` by `angle`.
pub fn rotate_by_angle(co: Vec2, center: Vec2, angle: f32) -> Vec2 {
    let d = co.sub(center);
    let (s, c) = angle.sin_cos();
    center.add(Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c))
}
#[derive(Clone, Debug, Default)]
pub struct TwistOperation { pub invert: bool, pub prev: Vec2, pub started: bool }
impl TwistOperation {
    pub fn new(invert: bool) -> Self { Self { invert, prev: Vec2::default(), started: false } }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; self.started = true; }
    pub fn on_stroke_done(&mut self) { self.started = false; }
    pub fn on_stroke_extended(&mut self, positions: &mut [Vec3], view: &[Vec2],
        influences: &[f32], mask: &[usize], mouse: Vec2,
        handles_left: &mut [Vec3], view_left: &[Vec2], influences_left: &[f32],
        handles_right: &mut [Vec3], view_right: &[Vec2], influences_right: &[f32]) -> bool {
        for &i in mask {
            if i < positions.len() && i < view.len() && i < influences.len()
                && influences[i] > 0.0 {
                let rotated = rotate_by_angle(view[i], mouse, twist_angle(influences[i], self.invert));
                positions[i] = positions[i].add(project_delta(rotated.sub(view[i])));
            }
            for (handles, v, infl) in [(&mut *handles_left, view_left, influences_left),
                                       (&mut *handles_right, view_right, influences_right)] {
                if i < handles.len() && i < v.len() && i < infl.len() && infl[i] > 0.0 {
                    let rotated = rotate_by_angle(v[i], mouse, twist_angle(infl[i], self.invert));
                    handles[i] = handles[i].add(project_delta(rotated.sub(v[i])));
                }
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_twist_operation(invert: bool) -> TwistOperation { TwistOperation::new(invert) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn rotates() {
        let r = rotate_by_angle(Vec2::new(1.0,0.0), Vec2::default(), std::f32::consts::FRAC_PI_2);
        assert!(r.x.abs() < 1e-6 && (r.y - 1.0).abs() < 1e-6);
        assert!(twist_angle(2.0, true) < 0.0);
    } }
