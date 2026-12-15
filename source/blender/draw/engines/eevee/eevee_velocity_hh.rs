//! Velocity module interface: per-object/geometry step records, camera motion.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_velocity.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 192;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: step bookkeeping mirrored; geometry-step buffer filling is a descriptor";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityStep { Previous, Current, Next }
impl VelocityStep {
    pub fn index(self) -> usize { self as usize }
}

/// Transform record for one object at one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VelocityObjectData {
    pub object_id: i32,
    pub translation: Vec3,
    pub scale: Vec3,
    pub present: bool,
}
impl Default for VelocityObjectData {
    fn default() -> Self {
        Self { object_id: -1, translation: Vec3::ZERO, scale: Vec3::ONE, present: false }
    }
}

/// Deformed-geometry record header for one object at one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VelocityGeometryData {
    pub object_id: i32,
    pub vertex_count: u32,
    pub buffer_offset: u32,
}
impl VelocityGeometryData {
    pub fn has_data(&self) -> bool { self.vertex_count > 0 }
}

/// Camera state per step, for reprojection velocity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VelocityCameraData {
    pub position: Vec3,
    pub clip_near: f32,
    pub clip_far: f32,
    pub fov: f32,
}

/// Module state: records per step plus step timing.
#[derive(Debug, Default)]
pub struct VelocityModule {
    pub objects: [Vec<VelocityObjectData>; 3],
    pub geometry: [Vec<VelocityGeometryData>; 3],
    pub camera: [VelocityCameraData; 3],
    pub step_times: [f32; 3],
    pub enabled: bool,
}
impl VelocityModule {
    pub fn init(&mut self) { *self = Self::default(); }
    pub fn begin_sync(&mut self) {
        // Current becomes previous for the next frame; next is cleared.
        self.objects[0] = std::mem::take(&mut self.objects[1]);
        self.geometry[0] = std::mem::take(&mut self.geometry[1]);
        self.camera[0] = self.camera[1];
        self.step_times[0] = self.step_times[1];
        self.objects[2].clear();
        self.geometry[2].clear();
    }
    pub fn step_sync(&mut self, step: VelocityStep, time: f32) {
        self.step_times[step.index()] = time;
    }
    pub fn step_camera_sync(&mut self, step: VelocityStep, cam: VelocityCameraData) {
        self.camera[step.index()] = cam;
    }
    /// Register an object at a step; returns its record index.
    pub fn step_object_sync(&mut self, step: VelocityStep, data: VelocityObjectData) -> i32 {
        let list = &mut self.objects[step.index()];
        list.push(data);
        (list.len() - 1) as i32
    }
    /// After rendering the next step, rotate records so next becomes
    /// current for the following frame.
    pub fn step_swap(&mut self) {
        self.objects[1] = std::mem::take(&mut self.objects[2]);
        self.geometry[1] = std::mem::take(&mut self.geometry[2]);
        self.camera[1] = self.camera[2];
        self.step_times[1] = self.step_times[2];
    }
    pub fn end_sync(&mut self) {
        self.enabled = self.objects.iter().any(|l| !l.is_empty())
            || self.geometry.iter().any(|l| !l.is_empty());
    }
    pub fn camera_has_motion(&self) -> bool {
        let cur = self.camera[1].position;
        (self.camera[0].position - cur).length() > 1e-6
            || (self.camera[2].position - cur).length() > 1e-6
    }
    pub fn camera_changed_projection(&self) -> bool {
        let cur = self.camera[1];
        [self.camera[0], self.camera[2]].iter().any(|c| {
            (c.fov - cur.fov).abs() > 1e-6
                || (c.clip_near - cur.clip_near).abs() > 1e-6
                || (c.clip_far - cur.clip_far).abs() > 1e-6
        })
    }
    pub fn step_time_delta_get(&self, start: VelocityStep, end: VelocityStep) -> f32 {
        self.step_times[end.index()] - self.step_times[start.index()]
    }
    pub fn object_count(&self, step: VelocityStep) -> usize {
        self.objects[step.index()].len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_rotation() {
        let mut m = VelocityModule::default();
        let d = VelocityObjectData { object_id: 1, present: true, ..Default::default() };
        m.step_object_sync(VelocityStep::Current, d);
        m.begin_sync();
        assert_eq!(m.object_count(VelocityStep::Previous), 1);
        assert_eq!(m.object_count(VelocityStep::Current), 0);
        m.step_object_sync(VelocityStep::Next, d);
        m.step_swap();
        assert_eq!(m.object_count(VelocityStep::Current), 1);
    }
    #[test]
    fn camera_motion_and_projection() {
        let mut m = VelocityModule::default();
        assert!(!m.camera_has_motion());
        m.camera[2].position = Vec3::new(1.0, 0.0, 0.0);
        assert!(m.camera_has_motion());
        m.camera[2].fov = 1.2;
        assert!(m.camera_changed_projection());
        m.step_sync(VelocityStep::Previous, 0.0);
        m.step_sync(VelocityStep::Next, 2.0);
        assert_eq!(m.step_time_delta_get(VelocityStep::Previous, VelocityStep::Next), 2.0);
    }
}
