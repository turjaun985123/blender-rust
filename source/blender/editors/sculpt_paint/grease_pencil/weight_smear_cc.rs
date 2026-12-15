//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/weight_smear.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/weight_smear.cc";
pub const ORIGINAL_LINES: u32 = 205;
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

pub const FIND_NEAREST_POINT_EPSILON: f32 = 1e-6;
pub const BLUR_NEIGHBOUR_NUM: usize = 5;
pub const SMEAR_NEIGHBOUR_NUM: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushPoint { pub influence: f32, pub drawing_point_index: usize }
#[derive(Clone, Debug, Default)]
pub struct DrawingWeightData {
    pub active_vertex_group: i32,
    pub deform_weights: Vec<f32>,
    pub multi_frame_falloff: f32,
    pub locked_vgroups: Vec<bool>,
    pub bone_deformed_vgroups: Vec<bool>,
    pub point_positions: Vec<Vec2>,
    pub point_is_read_only: Vec<bool>,
    pub points_touched_by_brush: Vec<bool>,
    pub points_touched_by_brush_num: usize,
    pub points_in_brush: Vec<BrushPoint>,
}
impl DrawingWeightData {
    pub fn new(weights: Vec<f32>, positions: Vec<Vec2>, falloff: f32) -> Self {
        let n = positions.len();
        Self { active_vertex_group: 0, deform_weights: weights,
               multi_frame_falloff: falloff, locked_vgroups: Vec::new(),
               bone_deformed_vgroups: Vec::new(), point_positions: positions,
               point_is_read_only: vec![false; n],
               points_touched_by_brush: vec![false; n],
               points_touched_by_brush_num: 0, points_in_brush: Vec::new() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct PointsTouchedByBrush { pub positions: Vec<Vec2>, pub weights: Vec<f32> }
impl PointsTouchedByBrush {
    /// Nearest-N by brute force (KD-tree stand-in), sorted by distance.
    pub fn find_nearest_n(&self, pos: Vec2, n: usize) -> Vec<(usize, f32)> {
        let mut all: Vec<(usize, f32)> = self.positions.iter().enumerate()
            .map(|(i, p)| (i, pos.distance(*p))).collect();
        all.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        all.truncate(n);
        all
    }
}
#[derive(Clone, Debug, Default)]
pub struct WeightPaintBase {
    pub initial_brush_radius: f32, pub brush_radius: f32, pub brush_radius_wide: f32,
    pub initial_brush_strength: f32, pub brush_strength: f32, pub brush_weight: f32,
    pub mouse_position: Vec2, pub mouse_position_previous: Vec2,
    pub auto_normalize: bool, pub invert_brush_weight: bool,
    pub use_size_pressure: bool, pub use_alpha_pressure: bool,
}
impl WeightPaintBase {
    pub fn get_brush_settings(&mut self, radius: f32, strength: f32, weight: f32,
                              mouse: Vec2, auto_normalize_setting: bool,
                              deformed_by_armature: bool) {
        self.initial_brush_radius = radius;
        self.initial_brush_strength = strength;
        self.brush_weight = weight;
        self.mouse_position_previous = mouse;
        self.invert_brush_weight = false;
        self.auto_normalize = auto_normalize_setting && deformed_by_armature;
    }
    pub fn get_mouse_input_sample(&mut self, mouse: Vec2, pressure: f32,
                                  brush_widen_factor: f32) {
        self.mouse_position = mouse;
        self.brush_radius = self.initial_brush_radius
            * if self.use_size_pressure { pressure } else { 1.0 };
        self.brush_strength = self.initial_brush_strength
            * if self.use_alpha_pressure { pressure } else { 1.0 };
        self.brush_radius_wide = self.brush_radius * brush_widen_factor;
    }
    pub fn brush_bbox_contains(&self, pos: Vec2) -> bool {
        (pos.x - self.mouse_position.x).abs() <= self.brush_radius_wide
            && (pos.y - self.mouse_position.y).abs() <= self.brush_radius_wide
    }
    /// Linear falloff stand-in for brush curve strength.
    pub fn curve_strength(&self, distance: f32, radius: f32) -> f32 {
        if radius <= 0.0 { 0.0 } else { (1.0 - distance / radius).clamp(0.0, 1.0) }
    }
    pub fn add_point_under_brush_to_brush_buffer(&self, pos: Vec2,
        drawing: &mut DrawingWeightData, point_index: usize) {
        if !self.brush_bbox_contains(pos) { return; }
        let dist = pos.distance(self.mouse_position);
        if dist > self.brush_radius_wide { return; }
        if !drawing.points_touched_by_brush[point_index] {
            drawing.points_touched_by_brush_num += 1;
        }
        drawing.points_touched_by_brush[point_index] = true;
        if dist > self.brush_radius { return; }
        let influence = drawing.multi_frame_falloff * self.brush_strength
            * self.curve_strength(dist, self.brush_radius);
        if influence != 0.0 {
            drawing.points_in_brush.push(BrushPoint { influence,
                drawing_point_index: point_index });
        }
    }
    pub fn collect_points_in_brush(&self, drawing: &mut DrawingWeightData,
                                   skip_read_only: bool) {
        for i in 0..drawing.point_positions.len() {
            if skip_read_only && drawing.point_is_read_only[i] { continue; }
            let pos = drawing.point_positions[i];
            self.add_point_under_brush_to_brush_buffer(pos, drawing, i);
        }
    }
    pub fn apply_weight_to_point(&self, point: &BrushPoint, target_weight: f32,
                                 drawing: &mut DrawingWeightData) {
        let old = drawing.deform_weights[point.drawing_point_index];
        let target = if self.invert_brush_weight { 1.0 - target_weight } else { target_weight };
        drawing.deform_weights[point.drawing_point_index] =
            (old + (target - old) * point.influence).clamp(0.0, 1.0);
    }
    pub fn create_affected_points(&self, drawings: &[DrawingWeightData])
                                  -> PointsTouchedByBrush {
        let mut touched = PointsTouchedByBrush::default();
        for d in drawings {
            for i in 0..d.point_positions.len() {
                if d.points_touched_by_brush[i] {
                    touched.positions.push(d.point_positions[i]);
                    touched.weights.push(d.deform_weights[i]);
                }
            }
        }
        touched
    }
}
/// Normalise bone-deformed, unlocked group weights of one vertex to sum 1.
pub fn normalize_vertex_weights(weights: &mut [f32], active: usize,
                                locked: &[bool], bone_deformed: &[bool]) {
    let sum: f32 = weights.iter().enumerate()
        .filter(|(i, _)| bone_deformed.get(*i).copied().unwrap_or(false)
            && !locked.get(*i).copied().unwrap_or(false))
        .map(|(_, w)| *w).sum();
    if sum <= 0.0 { return; }
    for (i, w) in weights.iter_mut().enumerate() {
        if i != active && bone_deformed.get(i).copied().unwrap_or(false)
            && !locked.get(i).copied().unwrap_or(false) {
            *w /= sum;
        }
    }
}

/// Movements shorter than 3px (squared 9) don't update brush direction.
pub const MIN_DIRECTION_LENGTH_SQUARED: f32 = 9.0;
pub const DISTANCE_NORMALIZER_FACTOR: f32 = 0.95;
#[derive(Clone, Debug, Default)]
pub struct SmearWeightPaintOperation {
    pub base: WeightPaintBase,
    pub brush_direction: Vec2,
    pub brush_direction_is_set: bool,
}
impl SmearWeightPaintOperation {
    pub fn new() -> Self { Self::default() }
    pub fn on_stroke_begin(&mut self) { self.brush_direction_is_set = false; }
    pub fn on_stroke_done(&mut self) {}
    pub fn get_brush_direction(&mut self) -> bool {
        let delta = self.base.mouse_position.sub(self.base.mouse_position_previous);
        if delta.dot(delta) < MIN_DIRECTION_LENGTH_SQUARED {
            return self.brush_direction_is_set;
        }
        self.brush_direction = delta.scale(1.0 / delta.length());
        self.brush_direction_is_set = true;
        self.base.mouse_position_previous = self.base.mouse_position;
        true
    }
    /// Pick neighbour best matching brush direction and closeness; its
    /// weight is smeared onto the point.
    pub fn smear_weight_for(&self, pos: Vec2, touched: &PointsTouchedByBrush) -> Option<f32> {
        let nearest = touched.find_nearest_n(pos, SMEAR_NEIGHBOUR_NUM);
        let mut dots = vec![0.0f32; nearest.len()];
        let (mut min_d, mut max_d, mut count) = (f32::MAX, f32::MIN, 0usize);
        for (k, (i, dist)) in nearest.iter().enumerate() {
            if *dist < FIND_NEAREST_POINT_EPSILON { continue; }
            let dir = pos.sub(touched.positions[*i]);
            let len = dir.length();
            if len == 0.0 { continue; }
            dots[k] = dir.scale(1.0 / len).dot(self.brush_direction);
            if dots[k] <= 0.0 { continue; }
            count += 1;
            min_d = min_d.min(*dist); max_d = max_d.max(*dist);
        }
        if count == 0 { return None; }
        let normalizer = if min_d == max_d { 1.0 }
                         else { DISTANCE_NORMALIZER_FACTOR / (max_d - min_d) };
        let (mut best, mut max_score) = (None, 0.0f32);
        for (k, (i, dist)) in nearest.iter().enumerate() {
            if dots[k] <= 0.0 { continue; }
            let score = dots[k] * (1.0 - (dist - min_d) * normalizer);
            if score > max_score { max_score = score; best = Some(touched.weights[*i]); }
        }
        best
    }
    pub fn on_stroke_extended(&mut self, mouse: Vec2, pressure: f32,
                              drawings: &mut [DrawingWeightData]) -> bool {
        self.base.get_mouse_input_sample(mouse, pressure, 1.0);
        if !self.get_brush_direction() { return false; }
        for drawing in drawings.iter_mut() {
            self.base.collect_points_in_brush(drawing, false);
        }
        let touched = self.base.create_affected_points(drawings);
        let mut changed = false;
        for drawing in drawings.iter_mut() {
            let points = std::mem::take(&mut drawing.points_in_brush);
            for point in &points {
                if drawing.point_is_read_only[point.drawing_point_index] { continue; }
                let pos = drawing.point_positions[point.drawing_point_index];
                if let Some(w) = self.smear_weight_for(pos, &touched) {
                    self.base.apply_weight_to_point(point, w, drawing);
                    changed = true;
                }
            }
        }
        changed
    }
}
pub fn new_weight_paint_smear_operation() -> SmearWeightPaintOperation {
    SmearWeightPaintOperation::new()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn direction_gate() {
        let mut op = new_weight_paint_smear_operation();
        op.base.mouse_position = Vec2::new(1.0, 0.0);
        assert!(!op.get_brush_direction());
        op.base.mouse_position = Vec2::new(10.0, 0.0);
        assert!(op.get_brush_direction());
        assert_eq!(op.brush_direction, Vec2::new(1.0, 0.0));
    } }
