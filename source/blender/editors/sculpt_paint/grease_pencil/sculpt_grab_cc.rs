//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_grab.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_grab.cc";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written-partial: drawing retrieval/projection/crazyspace are stand-ins; cached-weight grab logic implemented";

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

/// Weights cached at stroke begin (pressure forced to 1.0 upstream).
#[derive(Clone, Debug, Default)]
pub struct PointWeights {
    pub layer_index: i32, pub frame_number: i32, pub multi_frame_falloff: f32,
    pub point_mask: Vec<usize>, pub point_mask_left: Vec<usize>,
    pub point_mask_right: Vec<usize>,
    pub weights: Vec<f32>, pub weights_left: Vec<f32>, pub weights_right: Vec<f32>,
}
impl PointWeights {
    pub fn is_empty(&self) -> bool { self.point_mask.is_empty() }
    /// Cache only points with positive influence; empty mask skips the drawing.
    pub fn cache(layer_index: i32, frame_number: i32, falloff: f32,
                 influences: &[f32], influences_left: &[f32],
                 influences_right: &[f32], selection: &[usize]) -> Self {
        let pick = |infl: &[f32]| {
            let (mut m, mut w) = (Vec::new(), Vec::new());
            for &i in selection {
                if let Some(&v) = infl.get(i) { if v > 0.0 { m.push(i); w.push(v); } }
            }
            (m, w)
        };
        let (point_mask, weights) = pick(influences);
        if point_mask.is_empty() { return Self::default(); }
        let (point_mask_left, weights_left) = pick(influences_left);
        let (point_mask_right, weights_right) = pick(influences_right);
        Self { layer_index, frame_number, multi_frame_falloff: falloff,
               point_mask, point_mask_left, point_mask_right,
               weights, weights_left, weights_right }
    }
}
#[derive(Clone, Debug, Default)]
pub struct GrabOperation { pub prev: Vec2, pub drawing_data: Vec<PointWeights> }
impl GrabOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self, mouse: Vec2, drawings: Vec<PointWeights>) {
        self.prev = mouse; self.drawing_data = drawings;
    }
    pub fn on_stroke_done(&mut self) { self.drawing_data.clear(); }
    /// Translate cached points/handles by mouse delta * cached weight.
    pub fn on_stroke_extended(&mut self, drawing: usize, positions: &mut [Vec3],
        handles_left: &mut [Vec3], handles_right: &mut [Vec3], mouse: Vec2) -> bool {
        let Some(data) = self.drawing_data.get(drawing) else { return false };
        if data.is_empty() { return false; }
        let delta = mouse.sub(self.prev);
        let apply = |pts: &mut [Vec3], mask: &[usize], weights: &[f32]| {
            for (k, &i) in mask.iter().enumerate() {
                if i < pts.len() {
                    pts[i] = pts[i].add(project_delta(delta.scale(weights[k])));
                }
            }
        };
        apply(positions, &data.point_mask, &data.weights);
        apply(handles_left, &data.point_mask_left, &data.weights_left);
        apply(handles_right, &data.point_mask_right, &data.weights_right);
        self.prev = mouse; true
    }
}
pub fn new_grab_operation() -> GrabOperation { GrabOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cached_weights() {
        let d = PointWeights::cache(0, 1, 1.0, &[0.5, 0.0], &[], &[], &[0, 1]);
        assert_eq!(d.point_mask, vec![0]);
        let mut op = new_grab_operation();
        op.on_stroke_begin(Vec2::default(), vec![d]);
        let mut p = vec![Vec3::default(), Vec3::default()];
        assert!(op.on_stroke_extended(0, &mut p, &mut [], &mut [], Vec2::new(10.0,0.0)));
        assert_eq!(p[0].x, 5.0); assert_eq!(p[1].x, 0.0);
    } }
