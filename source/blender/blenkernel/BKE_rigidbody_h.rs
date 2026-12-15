//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_rigidbody.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Rigid-body world/objects/constraints interface.
//! Omissions: Bullet dynamics world and depsgraph sync; records,
//! validation, volume/center-of-mass and cache state are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_rigidbody.h";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidBodyObType { Active, Passive }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidBodyConType {
    Fixed, Point, Hinge, Slider, Piston, Generic, GenericSpring, Motor,
}
#[derive(Clone, Debug)]
pub struct RigidBodyOb {
    pub object_name: String,
    pub ob_type: RigidBodyObType,
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub collision_shape: String,
    pub loc: [f32; 3],
    pub rot_quat: [f32; 4],
    pub lin_vel: [f32; 3],
    pub ang_vel: [f32; 3],
    pub enabled: bool,
    pub kinematic: bool,
}
impl Default for RigidBodyOb {
    fn default() -> Self {
        Self { object_name: String::new(), ob_type: RigidBodyObType::Active,
            mass: 1.0, friction: 0.5, restitution: 0.0,
            linear_damping: 0.04, angular_damping: 0.1,
            collision_shape: "ConvexHull".into(), loc: [0.0; 3],
            rot_quat: [1.0, 0.0, 0.0, 0.0], lin_vel: [0.0; 3], ang_vel: [0.0; 3],
            enabled: true, kinematic: false }
    }
}
impl RigidBodyOb {
    pub fn get_mass(&self) -> f32 {
        if self.ob_type == RigidBodyObType::Passive || self.kinematic { 0.0 } else { self.mass }
    }
    pub fn is_affected_by_simulation(&self) -> bool {
        self.enabled && self.ob_type == RigidBodyObType::Active && !self.kinematic
    }
    /// One explicit Euler step with gravity (stand-in integration).
    pub fn integrate(&mut self, dt: f32, gravity: [f32; 3]) {
        if !self.is_affected_by_simulation() { return; }
        for i in 0..3 {
            self.lin_vel[i] += gravity[i] * dt;
            self.lin_vel[i] *= 1.0 - self.linear_damping * dt;
            self.loc[i] += self.lin_vel[i] * dt;
        }
    }
}
#[derive(Clone, Debug)]
pub struct RigidBodyCon {
    pub object_name: String,
    pub con_type: RigidBodyConType,
    pub object1: Option<String>,
    pub object2: Option<String>,
    pub enabled: bool,
    pub breaking_threshold: f32,
    pub use_breaking: bool,
}
impl Default for RigidBodyCon {
    fn default() -> Self {
        Self { object_name: String::new(), con_type: RigidBodyConType::Fixed,
            object1: None, object2: None, enabled: true,
            breaking_threshold: 10.0, use_breaking: false }
    }
}
#[derive(Clone, Debug, Default)]
pub struct RigidBodyWorld {
    pub objects: Vec<RigidBodyOb>,
    pub constraints: Vec<RigidBodyCon>,
    pub collection_name: Option<String>,
    pub constraints_collection_name: Option<String>,
    pub gravity: [f32; 3],
    pub time_scale: f32,
    pub substeps_per_frame: i32,
    pub solver_iterations: i32,
    pub sim_running: bool,
    pub cache_baked: bool,
    pub runtime_initialized: bool,
}
impl RigidBodyWorld {
    pub fn create_world() -> Self {
        Self { gravity: [0.0, 0.0, -9.81], time_scale: 1.0,
               substeps_per_frame: 10, solver_iterations: 10, ..Default::default() }
    }
    pub fn create_object(&mut self, object_name: &str, ob_type: RigidBodyObType) -> usize {
        self.objects.push(RigidBodyOb { object_name: object_name.into(), ob_type,
                                        ..Default::default() });
        self.objects.len() - 1
    }
    pub fn create_constraint(&mut self, object_name: &str, con_type: RigidBodyConType) -> usize {
        self.constraints.push(RigidBodyCon { object_name: object_name.into(), con_type,
                                             ..Default::default() });
        self.constraints.len() - 1
    }
    pub fn add_object(&mut self, object: RigidBodyOb) { self.objects.push(object); }
    pub fn remove_object(&mut self, object_name: &str) -> bool {
        let before = self.objects.len();
        self.objects.retain(|o| o.object_name != object_name);
        self.objects.len() != before
    }
    pub fn remove_constraint(&mut self, object_name: &str) -> bool {
        let before = self.constraints.len();
        self.constraints.retain(|c| c.object_name != object_name);
        self.constraints.len() != before
    }
    pub fn ensure_local_object(&mut self, object_name: &str) -> usize {
        match self.objects.iter().position(|o| o.object_name == object_name) {
            Some(i) => i,
            None => self.create_object(object_name, RigidBodyObType::Active),
        }
    }
    pub fn objects_collection_validate(&self, collection_objects: &[String]) -> bool {
        self.objects.iter().all(|o| collection_objects.contains(&o.object_name))
    }
    pub fn constraints_collection_validate(&self, collection_objects: &[String]) -> bool {
        self.constraints.iter().all(|c| collection_objects.contains(&c.object_name))
    }
    pub fn world_copy(&self) -> Self { self.clone() }
    pub fn init_runtime(&mut self) { self.runtime_initialized = true; }
    pub fn validate_sim_world(&self) -> bool {
        self.runtime_initialized && self.substeps_per_frame > 0 && self.solver_iterations > 0
    }
    pub fn check_sim_running(&self) -> bool { self.sim_running }
    pub fn cache_reset(&mut self) { self.cache_baked = false; }
    pub fn rebuild_world(&mut self) { self.runtime_initialized = true; self.cache_baked = false; }
    /// Advance the simulation by one frame (substepped Euler).
    pub fn do_simulation(&mut self, frame_dt: f32) {
        if !self.validate_sim_world() { return; }
        self.sim_running = true;
        let dt = frame_dt * self.time_scale / self.substeps_per_frame.max(1) as f32;
        for _ in 0..self.substeps_per_frame.max(1) {
            for object in &mut self.objects { object.integrate(dt, self.gravity); }
        }
    }
    pub fn eval_simulation(&mut self, frame_dt: f32) { self.do_simulation(frame_dt); }
    pub fn sync_transforms(&self) -> Vec<(String, [f32; 3], [f32; 4])> {
        self.objects.iter().map(|o| (o.object_name.clone(), o.loc, o.rot_quat)).collect()
    }
}
/// Volume of a triangle mesh (signed tetrahedra sum).
pub fn rigidbody_calc_volume(positions: &[[f32; 3]], faces: &[[usize; 3]]) -> f32 {
    let mut volume = 0.0f32;
    for face in faces {
        let (a, b, c) = (positions[face[0]], positions[face[1]], positions[face[2]]);
        let cross = [b[1]*c[2]-b[2]*c[1], b[2]*c[0]-b[0]*c[2], b[0]*c[1]-b[1]*c[0]];
        volume += (a[0]*cross[0] + a[1]*cross[1] + a[2]*cross[2]) / 6.0;
    }
    volume.abs()
}
/// Center of mass of a triangle mesh (volume-weighted tetrahedra).
pub fn rigidbody_calc_center_of_mass(positions: &[[f32; 3]], faces: &[[usize; 3]])
    -> [f32; 3] {
    let mut total = 0.0f32;
    let mut center = [0.0f32; 3];
    for face in faces {
        let (a, b, c) = (positions[face[0]], positions[face[1]], positions[face[2]]);
        let cross = [b[1]*c[2]-b[2]*c[1], b[2]*c[0]-b[0]*c[2], b[0]*c[1]-b[1]*c[0]];
        let v = (a[0]*cross[0] + a[1]*cross[1] + a[2]*cross[2]) / 6.0;
        total += v;
        for i in 0..3 { center[i] += v * (a[i] + b[i] + c[i]) / 4.0; }
    }
    if total.abs() < 1e-9 {
        if positions.is_empty() { return [0.0; 3]; }
        let n = positions.len() as f32;
        return [positions.iter().map(|p| p[0]).sum::<f32>() / n,
                positions.iter().map(|p| p[1]).sum::<f32>() / n,
                positions.iter().map(|p| p[2]).sum::<f32>() / n];
    }
    [center[0] / total, center[1] / total, center[2] / total]
}
#[cfg(test)]
mod tests { use super::*; #[test] fn world_and_volume() {
    let mut world = RigidBodyWorld::create_world();
    world.init_runtime();
    let i = world.create_object("Cube", RigidBodyObType::Active);
    world.objects[i].loc = [0.0, 0.0, 10.0];
    world.do_simulation(1.0 / 24.0);
    assert!(world.objects[i].loc[2] < 10.0);
    // Unit tetrahedron volume = 1/6.
    let pos = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
    let faces = [[0,2,1],[0,1,3],[0,3,2],[1,2,3]];
    assert!((rigidbody_calc_volume(&pos, &faces) - 1.0/6.0).abs() < 1e-6);
    let com = rigidbody_calc_center_of_mass(&pos, &faces);
    assert!((com[0] - 0.25).abs() < 1e-6);
} }
