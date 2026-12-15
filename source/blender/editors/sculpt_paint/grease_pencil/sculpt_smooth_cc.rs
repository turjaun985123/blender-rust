//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_smooth.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_smooth.cc";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written-partial: essential-brush switching and GEO_smooth_curves internals are stand-ins; flag/iteration logic implemented";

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

pub const APPLY_POSITION: u32 = 1 << 0;
pub const APPLY_STRENGTH: u32 = 1 << 1;
pub const APPLY_THICKNESS: u32 = 1 << 2;
pub const APPLY_UV: u32 = 1 << 3;

pub const SMOOTH_ITERATIONS: usize = 2;
pub const SMOOTH_BRUSH_NAME: &str = "Smooth";
/// Neighbour-average smoothing of a scalar attribute along curves.
/// `curves` are (start, len, cyclic); only selected points move, blended
/// by influence. Mirrors smooth_curve_attribute call shape upstream.
pub fn smooth_curve_attribute(values: &mut [f32], curves: &[(usize, usize, bool)],
                              selection: &[bool], influences: &[f32], iterations: usize) {
    for _ in 0..iterations {
        let src = values.to_vec();
        for &(start, len, cyclic) in curves {
            if len < 2 { continue; }
            for k in 0..len {
                let i = start + k;
                if i >= values.len() || !selection.get(i).copied().unwrap_or(false) { continue; }
                let prev = if k > 0 { Some(start + k - 1) }
                           else if cyclic { Some(start + len - 1) } else { None };
                let next = if k + 1 < len { Some(start + k + 1) }
                           else if cyclic { Some(start) } else { None };
                let mut sum = src[i]; let mut count = 1.0f32;
                if let Some(p) = prev { sum += src[p]; count += 1.0; }
                if let Some(n) = next { sum += src[n]; count += 1.0; }
                let avg = sum / count;
                let f = influences.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                values[i] = src[i] + (avg - src[i]) * f;
            }
        }
    }
}
pub fn smooth_curve_positions(positions: &mut [Vec3], curves: &[(usize, usize, bool)],
                              selection: &[bool], influences: &[f32], iterations: usize) {
    for axis in 0..3 {
        let mut vals: Vec<f32> = positions.iter()
            .map(|p| [p.x, p.y, p.z][axis]).collect();
        smooth_curve_attribute(&mut vals, curves, selection, influences, iterations);
        for (p, v) in positions.iter_mut().zip(vals) {
            match axis { 0 => p.x = v, 1 => p.y = v, _ => p.z = v }
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct SmoothOperation {
    pub temp_smooth: bool, pub saved_active_brush: Option<String>,
    pub saved_smooth_size: i32, pub prev: Vec2,
}
impl SmoothOperation {
    pub fn new(temp_smooth: bool) -> Self {
        Self { temp_smooth, saved_active_brush: None, saved_smooth_size: 0, prev: Vec2::default() }
    }
    /// Switch to essential "Smooth" brush, copying current size; returns
    /// (active_brush, size). Falls back to current brush if unavailable.
    pub fn toggle_smooth_brush_on(&mut self, current: &str, current_size: i32,
                                  smooth_size: i32, smooth_available: bool)
                                  -> (String, i32) {
        if !smooth_available {
            self.saved_active_brush = None;
            return (current.to_string(), current_size);
        }
        self.saved_active_brush = Some(current.to_string());
        self.saved_smooth_size = smooth_size;
        (SMOOTH_BRUSH_NAME.to_string(), current_size)
    }
    pub fn toggle_smooth_brush_off(&mut self) -> Option<(String, i32)> {
        self.saved_active_brush.take().map(|b| (b, self.saved_smooth_size))
    }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {
        if self.temp_smooth { let _ = self.toggle_smooth_brush_off(); }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn on_stroke_extended(&mut self, mode_flag: u32, mouse: Vec2,
        positions: &mut [Vec3], opacities: &mut [f32], radii: &mut [f32],
        rotations: &mut [f32], curves: &[(usize, usize, bool)],
        selection: &[bool], influences: &[f32]) -> bool {
        let mut changed = false;
        if mode_flag & APPLY_POSITION != 0 {
            smooth_curve_positions(positions, curves, selection, influences, SMOOTH_ITERATIONS);
            changed = true;
        }
        if mode_flag & APPLY_STRENGTH != 0 {
            smooth_curve_attribute(opacities, curves, selection, influences, SMOOTH_ITERATIONS);
            changed = true;
        }
        if mode_flag & APPLY_THICKNESS != 0 {
            smooth_curve_attribute(radii, curves, selection, influences, SMOOTH_ITERATIONS);
            changed = true;
        }
        if mode_flag & APPLY_UV != 0 {
            smooth_curve_attribute(rotations, curves, selection, influences, SMOOTH_ITERATIONS);
            changed = true;
        }
        self.prev = mouse;
        changed
    }
}
pub fn new_smooth_operation(temp_smooth: bool) -> SmoothOperation { SmoothOperation::new(temp_smooth) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn smooths_spike() {
        let mut v = vec![0.0, 1.0, 0.0];
        smooth_curve_attribute(&mut v, &[(0, 3, false)], &[true; 3], &[1.0; 3], 1);
        assert!(v[1] < 1.0 && v[1] > 0.0);
        let mut op = new_smooth_operation(true);
        let (name, size) = op.toggle_smooth_brush_on("Draw", 42, 10, true);
        assert_eq!((name.as_str(), size), ("Smooth", 42));
        assert_eq!(op.toggle_smooth_brush_off(), Some(("Draw".to_string(), 10)));
    } }
