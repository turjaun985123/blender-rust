//! Velocity implementation: who moves, who deforms, step scheduling.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_velocity.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 470;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: motion/deform detection and step planning mirrored; evaluated geometry extraction at offset times is a descriptor";

/// Object facts relevant to velocity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VelocityObjectFacts {
    pub has_animation: bool,
    pub has_constraints: bool,
    pub has_parent_motion: bool,
    pub has_deform_modifier: bool,
    pub has_shape_keys: bool,
    pub has_physics: bool,
    pub geometry_recalc: bool,
    pub transform_recalc: bool,
    pub is_hair: bool,
}

/// An object has velocity when something can move it between shutter
/// steps: animation, constraints, a moving parent, or physics.
pub fn object_has_velocity(f: &VelocityObjectFacts) -> bool {
    f.has_animation || f.has_constraints || f.has_parent_motion
        || f.has_physics || f.transform_recalc
}

/// Deformation is the expensive kind of motion: vertices themselves
/// move, so geometry must be re-evaluated at each step instead of
/// just reusing the transform.
pub fn object_is_deform(f: &VelocityObjectFacts) -> bool {
    f.has_deform_modifier || f.has_shape_keys || f.geometry_recalc || f.is_hair
}

/// What one object needs at the offset steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityNeed { None, TransformOnly, GeometrySteps }
pub fn velocity_need(f: &VelocityObjectFacts) -> VelocityNeed {
    if object_is_deform(f) { VelocityNeed::GeometrySteps }
    else if object_has_velocity(f) { VelocityNeed::TransformOnly }
    else { VelocityNeed::None }
}

/// Shutter timing: step times relative to the current frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShutterTiming {
    pub shutter_open: f32,
    pub shutter_close: f32,
    pub motion_blur_enabled: bool,
}
impl Default for ShutterTiming {
    fn default() -> Self {
        Self { shutter_open: -0.5, shutter_close: 0.5, motion_blur_enabled: false }
    }
}
impl ShutterTiming {
    pub fn step_times(&self, frame_time: f32) -> [f32; 3] {
        [frame_time + self.shutter_open, frame_time, frame_time + self.shutter_close]
    }
    pub fn shutter_duration(&self) -> f32 {
        (self.shutter_close - self.shutter_open).max(0.0)
    }
    pub fn needs_steps(&self) -> bool {
        self.motion_blur_enabled && self.shutter_duration() > 0.0
    }
}

/// Plan for filling geometry steps: which objects, at which steps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeometryStepPlan {
    pub object_ids: Vec<i32>,
    pub steps: Vec<i32>,
}
pub fn geometry_steps_fill(objects: &[(i32, VelocityObjectFacts)]) -> GeometryStepPlan {
    let object_ids: Vec<i32> = objects.iter()
        .filter(|(_, f)| velocity_need(f) == VelocityNeed::GeometrySteps)
        .map(|(id, _)| *id)
        .collect();
    let steps = if object_ids.is_empty() { Vec::new() } else { vec![-1, 1] };
    GeometryStepPlan { object_ids, steps }
}

/// Camera motion detection from per-step positions/projections.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraStep { pub position: [f32; 3], pub fov: f32 }
pub fn camera_has_motion(steps: &[CameraStep; 3]) -> bool {
    steps[0].position != steps[1].position || steps[2].position != steps[1].position
}
pub fn camera_changed_projection(steps: &[CameraStep; 3]) -> bool {
    (steps[0].fov - steps[1].fov).abs() > 1e-6
        || (steps[2].fov - steps[1].fov).abs() > 1e-6
}

/// Per-frame velocity summary for budgeting and debug output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VelocitySummary {
    pub moving: usize,
    pub deforming: usize,
    pub static_objects: usize,
}
pub fn summarize(objects: &[VelocityObjectFacts]) -> VelocitySummary {
    let mut s = VelocitySummary::default();
    for f in objects {
        match velocity_need(f) {
            VelocityNeed::None => s.static_objects += 1,
            VelocityNeed::TransformOnly => s.moving += 1,
            VelocityNeed::GeometrySteps => { s.moving += 1; s.deforming += 1; }
        }
    }
    s
}

/// Interpolated position between steps for a shutter fraction in
/// [-1, 1] (previous..next through current).
pub fn interpolate_position(prev: f32, cur: f32, next: f32, t: f32) -> f32 {
    if t < 0.0 { cur + (cur - prev) * t } else { cur + (next - cur) * t }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn need_classification() {
        let still = VelocityObjectFacts::default();
        assert_eq!(velocity_need(&still), VelocityNeed::None);
        let moving = VelocityObjectFacts { has_animation: true, ..still };
        assert_eq!(velocity_need(&moving), VelocityNeed::TransformOnly);
        let deforming = VelocityObjectFacts { has_deform_modifier: true, ..still };
        assert_eq!(velocity_need(&deforming), VelocityNeed::GeometrySteps);
    }
    #[test]
    fn geometry_plan_only_deformers() {
        let objs = vec![
            (1, VelocityObjectFacts { has_animation: true, ..Default::default() }),
            (2, VelocityObjectFacts { has_shape_keys: true, ..Default::default() }),
        ];
        let plan = geometry_steps_fill(&objs);
        assert_eq!(plan.object_ids, vec![2]);
        assert_eq!(plan.steps, vec![-1, 1]);
    }
    #[test]
    fn shutter_and_interpolation() {
        let s = ShutterTiming { motion_blur_enabled: true, ..ShutterTiming::default() };
        assert!(s.needs_steps());
        assert_eq!(s.step_times(10.0), [9.5, 10.0, 10.5]);
        assert_eq!(interpolate_position(0.0, 10.0, 30.0, 0.5), 20.0);
        assert_eq!(interpolate_position(0.0, 10.0, 30.0, -0.5), 5.0);
    }
}
