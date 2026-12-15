//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_xpbd_solver.cc`
//! (upstream 7d892b4e). XPBD Solver node (experimental): declaration,
//! world/solver-data bundle types, and the solver step over particle
//! stand-ins — inertial update, distance/pin/damping constraint solve
//! with compliance and lambda accumulation, velocity update, residual
//! error. Mesh colliders, rods, rotations and BVH contact gathering are
//! represented as data records; the particle core mirrors upstream
//! constants and substep/iteration structure.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/geometry/nodes/node_geo_xpbd_solver.cc";
pub const ORIGINAL_LINES: u32 = 3426;
pub const STATUS: &str =
    "written-partial: mesh-collider BVH contacts, rod stretch/shear and bend/twist, pin rotation and geometry-bundle gathering omitted (particle-core stand-ins)";

pub const NODE_IDNAME: &str = "GeometryNodeXPBDSolver";
pub const NODE_UI_NAME: &str = "XPBD Solver";
pub const NODE_LABEL: &str = "XPBD Solver (Experimental)";
pub const NODE_DESCRIPTION: &str = "Simulate physics using the XPBD framework";
pub const NODE_DEFAULT_WIDTH: i32 = 200;

pub mod attribute_names {
    pub const POSITION: &str = "position";
    pub const VELOCITY: &str = "velocity";
    pub const ROTATION: &str = "rotation";
    pub const ANGULAR_VELOCITY: &str = "angular_velocity";
    pub const EXTERNAL_FORCE: &str = "external_force";
    pub const EXTERNAL_TORQUE: &str = "external_torque";
    pub const MASS: &str = "mass";
    pub const MOMENT_OF_INERTIA: &str = "moment_of_inertia";
    pub const STATIC_FRICTION: &str = "static_friction";
    pub const DYNAMIC_FRICTION: &str = "dynamic_friction";
    pub const RADIUS: &str = "radius";
}

pub const SOLVER_DATA_BUNDLE_NAME: &str = "Blender.XPBDSolverData";
pub const WORLD_BUNDLE_NAME: &str = "Blender.XPBDSolverWorld";
pub const RESIDUAL_ERROR_KEY: &str = "residual_error";
pub const RESIDUAL_ERROR_DESCRIPTION: &str =
    "Average remaining relative error, values smaller than one are below the constraint threshold.";

/// Flat bundle types nested in the world type, in upstream order.
pub const WORLD_BUNDLE_TYPES: &[&str] = &[
    "Blender.XPBDSolverData",
    "Blender.Damping",
    "Blender.Collider.Mesh",
    "Blender.CollisionContacts",
    "Blender.Constraint.RodStretchShear",
    "Blender.Constraint.RodBendTwist",
    "Blender.Constraint.PinPosition",
    "Blender.Constraint.PinRotation",
    "Blender.Constraint.EdgeLength",
    "Blender.Constraint.CrossEdgeLength",
];

/// Registered for completeness but not used by the node itself.
pub const REGISTERED_ONLY_BUNDLE_TYPES: &[&str] = &[
    "Blender.Force",
    "Blender.CustomEffector.Geometry",
    "Blender.CustomEffector.World",
];

#[derive(Clone, Debug, PartialEq)]
pub struct SocketDecl {
    pub name: &'static str,
    pub socket_type: &'static str,
    pub panel: Option<&'static str>,
    pub default_float: Option<f32>,
    pub default_int: Option<i32>,
    pub default_string: Option<&'static str>,
    pub min_float: Option<f32>,
    pub description: Option<&'static str>,
}

const fn decl(name: &'static str, socket_type: &'static str) -> SocketDecl {
    SocketDecl {
        name,
        socket_type,
        panel: None,
        default_float: None,
        default_int: None,
        default_string: None,
        min_float: None,
        description: None,
    }
}

/// Node declaration in upstream order (custom socket order; World output
/// passes through input 0 and aligns with it).
pub fn node_declaration() -> (Vec<SocketDecl>, Vec<SocketDecl>) {
    let mut world = decl("World", "Bundle");
    world.description = Some("World state that is updated by the solver");
    let mut delta_time = decl("Delta Time", "Float");
    delta_time.default_float = Some(1.0 / 25.0);
    delta_time.min_float = Some(0.0);
    let mut filter = decl("Filter", "String");
    filter.description = Some("Filters the geometry sets to process based on their tags");
    let mut substeps = decl("Substeps", "Int");
    substeps.panel = Some("Solver");
    substeps.default_int = Some(10);
    substeps.min_float = Some(1.0);
    let mut iterations = decl("Constraint Iterations", "Int");
    iterations.panel = Some("Solver");
    iterations.default_int = Some(1);
    iterations.min_float = Some(1.0);
    let mut solver_path = decl("Solver Path", "String");
    solver_path.panel = Some("Solver");
    solver_path.default_string = Some("");
    solver_path.description =
        Some("Optional output path in the world bundle for solver data");
    let mut begin = decl("Begin", "Float");
    begin.panel = Some("Interpolation Range");
    begin.default_float = Some(0.0);
    begin.min_float = Some(0.0);
    let mut end = decl("End", "Float");
    end.panel = Some("Interpolation Range");
    end.default_float = Some(1.0);
    end.min_float = Some(0.0);
    let inputs = vec![
        world,
        delta_time,
        filter,
        decl("Simulation to World", "Matrix"),
        substeps,
        iterations,
        solver_path,
        begin,
        end,
    ];
    let outputs = vec![decl("World", "Bundle")];
    (inputs, outputs)
}

pub const DEFAULT_ERROR_THRESHOLD: f32 = 1e-3;
pub const APPROX_POINTS_PER_CHUNK: usize = 256;
pub const CHUNK_CONSTRAINT_GRAIN: usize = 32;
pub const CHUNK_SIMULATION_GRAIN: usize = 16;
pub const MAX_CONTACT_VELOCITY: f32 = 60.0;
pub const CONTACT_EPSILON: f32 = 1e-3;

pub fn error_scale_from_threshold(error_threshold: f32) -> f32 {
    1.0 / (error_threshold * error_threshold).max(1e-12)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubstepInterval {
    pub current_i: i32,
    pub interpolate_begin: f32,
    pub interpolate_end: f32,
}

impl SubstepInterval {
    pub fn new(
        substeps: i32,
        current_i: i32,
        interpolation_begin: f32,
        interpolation_end: f32,
    ) -> Self {
        let span = interpolation_end - interpolation_begin;
        Self {
            current_i,
            interpolate_begin: current_i as f32 / substeps as f32 * span
                + interpolation_begin,
            interpolate_end: (current_i + 1) as f32 / substeps as f32 * span
                + interpolation_begin,
        }
    }

    pub fn interpolate(&self, begin: [f32; 3], end: [f32; 3], at_end: bool) -> [f32; 3] {
        let t = if at_end { self.interpolate_end } else { self.interpolate_begin };
        [
            begin[0] + t * (end[0] - begin[0]),
            begin[1] + t * (end[1] - begin[1]),
            begin[2] + t * (end[2] - begin[2]),
        ]
    }
}

/// Chunk ranges of roughly `APPROX_POINTS_PER_CHUNK` points.
pub fn prepare_chunks(total_points: usize) -> Vec<std::ops::Range<usize>> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < total_points {
        let end = (start + APPROX_POINTS_PER_CHUNK).min(total_points);
        chunks.push(start..end);
        start = end;
    }
    chunks
}

pub fn prop_attr_name(effector_path: &str, prop_name: &str) -> String {
    format!("sim:prop:{effector_path}:{prop_name}")
}

pub fn prev_prop_attr_name(effector_path: &str, prop_name: &str) -> String {
    format!("sim:prop_prev:{effector_path}:{prop_name}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningType {
    Info,
    Warning,
    Error,
}

pub fn missing_attribute_warning(attribute: &str, path: &str, optional: bool) -> (WarningType, String) {
    if optional {
        (
            WarningType::Info,
            format!("Optional attribute \"{attribute}\" not found on \"{path}\""),
        )
    } else {
        (
            WarningType::Error,
            format!(
                "Attribute \"{attribute}\" not found on \"{path}\", some functionality is disabled"
            ),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    pub position: [f32; 3],
    pub prev_position: [f32; 3],
    pub velocity: [f32; 3],
    pub inv_mass: f32,
    pub external_force: [f32; 3],
    pub radius: f32,
    pub static_friction: f32,
    pub dynamic_friction: f32,
}

impl Particle {
    pub fn new(position: [f32; 3], mass: f32) -> Self {
        Self {
            position,
            prev_position: position,
            velocity: [0.0; 3],
            inv_mass: if mass > 0.0 { 1.0 / mass } else { 0.0 },
            external_force: [0.0; 3],
            radius: 0.0,
            static_friction: 0.0,
            dynamic_friction: 0.0,
        }
    }
    pub fn is_hard_pinned(&self) -> bool {
        self.inv_mass == 0.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Constraint {
    /// Edge-length / cross-edge-length distance constraint.
    Distance {
        a: usize,
        b: usize,
        rest_length: f32,
        compliance: f32,
        error_threshold: f32,
        lambda: f32,
    },
    PinPosition {
        point: usize,
        begin: [f32; 3],
        end: [f32; 3],
        compliance: f32,
        error_threshold: f32,
        lambda: [f32; 3],
    },
    Damping {
        point: usize,
        linear: f32,
        angular: f32,
    },
}

impl Constraint {
    pub fn reset_lambda(&mut self) {
        match self {
            Constraint::Distance { lambda, .. } => *lambda = 0.0,
            Constraint::PinPosition { lambda, .. } => *lambda = [0.0; 3],
            Constraint::Damping { .. } => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeshColliderRecord {
    pub path: String,
    pub margin: f32,
    pub friction: f32,
    pub compliance: f32,
    pub use_edge_contacts: bool,
    pub is_boundary: bool,
    pub error_threshold: f32,
    pub deforming: bool,
}

impl Default for MeshColliderRecord {
    fn default() -> Self {
        Self {
            path: String::new(),
            margin: 0.0,
            friction: 0.0,
            compliance: 0.0,
            use_edge_contacts: false,
            is_boundary: false,
            error_threshold: DEFAULT_ERROR_THRESHOLD,
            deforming: false,
        }
    }
}

/// Contact state preserved across substeps by (collider, point) id.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactState {
    pub active: bool,
    pub lambda_normal: f32,
    pub lambda_friction: f32,
    pub point_mix_factor: f32,
}

impl ContactState {
    pub fn init_or_preserve(previous: Option<ContactState>) -> Self {
        previous.unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolverResult {
    pub total_residual_error: f32,
}

pub struct XpbdSolverStep {
    pub particles: Vec<Particle>,
    pub constraints: Vec<Constraint>,
    pub substeps: i32,
    pub constraint_iterations: i32,
    pub sub_delta_time: f32,
    pub substep_compliance_factor: f32,
    pub interpolation_begin: f32,
    pub interpolation_end: f32,
    pub warnings: Vec<(WarningType, String)>,
    result: SolverResult,
}

impl XpbdSolverStep {
    pub fn new(
        particles: Vec<Particle>,
        constraints: Vec<Constraint>,
        total_delta_time: f32,
        substeps: i32,
        constraint_iterations: i32,
        interpolation_begin: f32,
        interpolation_end: f32,
    ) -> Self {
        let sub_delta_time = total_delta_time / substeps as f32;
        Self {
            particles,
            constraints,
            substeps,
            constraint_iterations,
            sub_delta_time,
            substep_compliance_factor: safe_rcp(sub_delta_time * sub_delta_time),
            interpolation_begin,
            interpolation_end,
            warnings: Vec::new(),
            result: SolverResult::default(),
        }
    }

    pub fn result(&self) -> SolverResult {
        self.result
    }

    pub fn do_step(&mut self) {
        let mut total_error_squared = 0.0f32;
        let mut total_error_count = 0usize;
        for substep_i in 0..self.substeps {
            let interval = SubstepInterval::new(
                self.substeps,
                substep_i,
                self.interpolation_begin,
                self.interpolation_end,
            );
            self.inertial_update();
            for constraint in &mut self.constraints {
                constraint.reset_lambda();
            }
            let mut error_squared = 0.0;
            let mut error_count = 0;
            for _ in 0..self.constraint_iterations.max(0) {
                let (e, c) = self.position_solve_iteration(&interval);
                error_squared = e;
                error_count = c;
            }
            total_error_squared = error_squared;
            total_error_count = error_count;
            self.update_velocities();
            self.velocity_solve();
        }
        let average = if total_error_count > 0 {
            total_error_squared / total_error_count as f32
        } else {
            0.0
        };
        self.result = SolverResult { total_residual_error: average.sqrt() };
    }

    fn inertial_update(&mut self) {
        let dt = self.sub_delta_time;
        for particle in &mut self.particles {
            particle.prev_position = particle.position;
            if particle.is_hard_pinned() {
                continue;
            }
            for axis in 0..3 {
                particle.velocity[axis] +=
                    particle.external_force[axis] * particle.inv_mass * dt;
                particle.position[axis] += particle.velocity[axis] * dt;
            }
        }
    }

    /// One Gauss-Seidel position iteration; returns scaled error sum.
    fn position_solve_iteration(&mut self, interval: &SubstepInterval) -> (f32, usize) {
        let dt = self.sub_delta_time;
        let mut error_squared = 0.0f32;
        let mut error_count = 0usize;
        for index in 0..self.constraints.len() {
            match &mut self.constraints[index] {
                Constraint::Distance {
                    a,
                    b,
                    rest_length,
                    compliance,
                    error_threshold,
                    lambda,
                } => {
                    let (a, b) = (*a, *b);
                    let wa = self.particles[a].inv_mass;
                    let wb = self.particles[b].inv_mass;
                    let w_sum = wa + wb;
                    if w_sum == 0.0 {
                        continue;
                    }
                    let pa = self.particles[a].position;
                    let pb = self.particles[b].position;
                    let delta = [pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]];
                    let length = length3(delta);
                    if length < f32::EPSILON {
                        continue;
                    }
                    let grad = [delta[0] / length, delta[1] / length, delta[2] / length];
                    let c = length - *rest_length;
                    let alpha_tilde = *compliance / (dt * dt);
                    let d_lambda = (-c - alpha_tilde * *lambda) / (w_sum + alpha_tilde);
                    *lambda += d_lambda;
                    for axis in 0..3 {
                        self.particles[a].position[axis] += wa * d_lambda * grad[axis];
                        self.particles[b].position[axis] -= wb * d_lambda * grad[axis];
                    }
                    error_squared += c * c * error_scale_from_threshold(*error_threshold);
                    error_count += 1;
                }
                Constraint::PinPosition {
                    point,
                    begin,
                    end,
                    compliance,
                    error_threshold,
                    lambda,
                } => {
                    let point = *point;
                    let w = self.particles[point].inv_mass;
                    if w == 0.0 {
                        continue;
                    }
                    let target = interval.interpolate(*begin, *end, true);
                    let alpha_tilde = *compliance / (dt * dt);
                    let mut c_squared = 0.0;
                    for axis in 0..3 {
                        let c = self.particles[point].position[axis] - target[axis];
                        let d_lambda =
                            (-c - alpha_tilde * lambda[axis]) / (w + alpha_tilde);
                        lambda[axis] += d_lambda;
                        self.particles[point].position[axis] += w * d_lambda;
                        c_squared += c * c;
                    }
                    error_squared +=
                        c_squared * error_scale_from_threshold(*error_threshold);
                    error_count += 1;
                }
                Constraint::Damping { .. } => {}
            }
        }
        (error_squared, error_count)
    }

    fn update_velocities(&mut self) {
        let dt = self.sub_delta_time;
        if dt == 0.0 {
            return;
        }
        for particle in &mut self.particles {
            for axis in 0..3 {
                particle.velocity[axis] =
                    (particle.position[axis] - particle.prev_position[axis]) / dt;
            }
        }
    }

    fn velocity_solve(&mut self) {
        for constraint in &self.constraints {
            if let Constraint::Damping { point, linear, .. } = constraint {
                let factor = (1.0 - linear * self.sub_delta_time).clamp(0.0, 1.0);
                for axis in 0..3 {
                    self.particles[*point].velocity[axis] *= factor;
                }
            }
        }
    }
}

fn length3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub fn safe_rcp(value: f32) -> f32 {
    if value == 0.0 {
        0.0
    } else {
        1.0 / value
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExecOutcome {
    /// No world input: default remaining outputs.
    DefaultOutputs,
    /// Substeps <= 0: world passes through unchanged.
    PassThrough,
    Solved {
        residual_error: f32,
        /// Solver-data bundle written at this path, when non-empty.
        solver_data_path: Option<String>,
        warnings: Vec<(WarningType, String)>,
    },
}

/// Node exec over particle stand-ins, mirroring upstream early-outs and
/// solver-data write-back (`Type` + `residual_error` at Solver Path).
pub fn node_geo_exec(
    has_world: bool,
    substeps: i32,
    constraint_iterations: i32,
    delta_time: f32,
    solver_path: &str,
    particles: Vec<Particle>,
    constraints: Vec<Constraint>,
    interpolation_begin: f32,
    interpolation_end: f32,
) -> (ExecOutcome, Vec<Particle>) {
    if !has_world {
        return (ExecOutcome::DefaultOutputs, particles);
    }
    if substeps <= 0 {
        return (ExecOutcome::PassThrough, particles);
    }
    let mut step = XpbdSolverStep::new(
        particles,
        constraints,
        delta_time.max(0.0),
        substeps,
        constraint_iterations,
        interpolation_begin,
        interpolation_end,
    );
    step.do_step();
    let outcome = ExecOutcome::Solved {
        residual_error: step.result().total_residual_error,
        solver_data_path: if solver_path.is_empty() {
            None
        } else {
            Some(solver_path.to_string())
        },
        warnings: step.warnings.clone(),
    };
    (outcome, step.particles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_defaults() {
        let (inputs, outputs) = node_declaration();
        assert_eq!(inputs[0].name, "World");
        assert_eq!(inputs[1].default_float, Some(1.0 / 25.0));
        assert_eq!(inputs[4].name, "Substeps");
        assert_eq!(inputs[4].default_int, Some(10));
        assert_eq!(inputs[5].default_int, Some(1));
        assert_eq!(outputs.len(), 1);
        assert_eq!(WORLD_BUNDLE_TYPES.len(), 10);
    }

    #[test]
    fn substep_interval_interpolation() {
        let interval = SubstepInterval::new(10, 0, 0.0, 1.0);
        assert_eq!(interval.interpolate_begin, 0.0);
        assert!((interval.interpolate_end - 0.1).abs() < 1e-6);
        let last = SubstepInterval::new(10, 9, 0.0, 1.0);
        assert!((last.interpolate_end - 1.0).abs() < 1e-6);
    }

    #[test]
    fn distance_constraint_solves() {
        let particles = vec![
            Particle::new([0.0, 0.0, 0.0], 0.0),
            Particle::new([2.0, 0.0, 0.0], 1.0),
        ];
        let constraints = vec![Constraint::Distance {
            a: 0,
            b: 1,
            rest_length: 1.0,
            compliance: 0.0,
            error_threshold: DEFAULT_ERROR_THRESHOLD,
            lambda: 0.0,
        }];
        let (outcome, particles) =
            node_geo_exec(true, 1, 1, 0.04, "solver", particles, constraints, 0.0, 1.0);
        assert!((particles[1].position[0] - 1.0).abs() < 1e-5);
        match outcome {
            ExecOutcome::Solved { solver_data_path, .. } => {
                assert_eq!(solver_data_path.as_deref(), Some("solver"));
            }
            _ => panic!("expected solved"),
        }
    }

    #[test]
    fn early_outs_and_error_scale() {
        let (outcome, _) =
            node_geo_exec(false, 10, 1, 0.04, "", Vec::new(), Vec::new(), 0.0, 1.0);
        assert_eq!(outcome, ExecOutcome::DefaultOutputs);
        let (outcome, _) =
            node_geo_exec(true, 0, 1, 0.04, "", Vec::new(), Vec::new(), 0.0, 1.0);
        assert_eq!(outcome, ExecOutcome::PassThrough);
        assert_eq!(error_scale_from_threshold(0.0), 1e12);
        assert_eq!(prepare_chunks(600).len(), 3);
    }
}
