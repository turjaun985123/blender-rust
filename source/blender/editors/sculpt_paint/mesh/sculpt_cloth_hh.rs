//! Cloth brush simulation types (header): node states, length constraints,
//! and the simulation data block shared by brush and filter.
//! Stand-in: PBVH node identity is an index, collider cache is a count,
//! element positions are indices into the simulation arrays (no raw pointers).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_cloth.hh";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: PBVH node pointers as indices, ColliderCache/BVH collision omitted, GPU cursor drawing declared only";
pub type Float3 = [f32; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NodeSimState {
    /// Constraints not built for this node; cannot be simulated.
    #[default]
    Uninitialized,
    /// Constraints exist but the node is not simulated.
    Inactive,
    /// Constraints exist and are used by the solver.
    Active,
}
impl NodeSimState {
    pub fn is_active(self) -> bool { self == NodeSimState::Active }
    pub fn needs_constraints(self) -> bool { self == NodeSimState::Uninitialized }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ConstraintType {
    Structural = 0,
    Deformation = 1,
    Softbody = 2,
    Pin = 3,
}
impl ConstraintType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Structural), 1 => Some(Self::Deformation),
                  2 => Some(Self::Softbody), 3 => Some(Self::Pin), _ => None }
    }
}

/// One length constraint. Element A is always a mesh vertex; element B may be
/// another vertex or an arbitrary target position (then indices coincide so a
/// single vertex is not pulled twice). Positions are resolved by the solver
/// from `SimulationData` arrays according to `kind`.
#[derive(Clone, Copy, Debug)]
pub struct LengthConstraint {
    pub elem_index_a: i32,
    pub elem_index_b: i32,
    pub length: f32,
    pub strength: f32,
    /// Index into `SimulationData::node_state`; solver skips inactive nodes.
    pub node: i32,
    pub kind: ConstraintType,
}
impl LengthConstraint {
    pub fn new(a: i32, b: i32, length: f32, strength: f32, node: i32, kind: ConstraintType) -> Self {
        Self { elem_index_a: a, elem_index_b: b, length, strength, node, kind }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SimulationData {
    pub length_constraints: Vec<LengthConstraint>,
    pub length_constraint_tweak: Vec<f32>,
    /// Anchors moved by deformation brushes; constraints pull verts to them.
    pub deformation_pos: Vec<Float3>,
    pub deformation_strength: Vec<f32>,
    pub mass: f32,
    pub damping: f32,
    pub softbody_strength: f32,
    pub acceleration: Vec<Float3>,
    pub pos: Vec<Float3>,
    pub init_pos: Vec<Float3>,
    pub init_no: Vec<Float3>,
    pub softbody_pos: Vec<Float3>,
    pub prev_pos: Vec<Float3>,
    pub last_iteration_pos: Vec<Float3>,
    /// Stand-in for the collider cache list: number of cached colliders.
    pub collider_count: usize,
    pub totnode: i32,
    /// PBVH node index -> index into `node_state`.
    pub node_state_index: Vec<(i32, i32)>,
    pub node_state: Vec<NodeSimState>,
}
impl SimulationData {
    pub fn new(vert_count: usize, mass: f32, damping: f32, softbody_strength: f32,
               needs_deform_coords: bool) -> Self {
        let deform = if needs_deform_coords { vert_count } else { 0 };
        Self {
            length_constraint_tweak: vec![0.0; vert_count],
            deformation_pos: vec![[0.0; 3]; deform],
            deformation_strength: vec![0.0; deform],
            mass, damping, softbody_strength,
            acceleration: vec![[0.0; 3]; vert_count],
            pos: vec![[0.0; 3]; vert_count],
            init_pos: vec![[0.0; 3]; vert_count],
            init_no: vec![[0.0; 3]; vert_count],
            softbody_pos: vec![[0.0; 3]; vert_count],
            prev_pos: vec![[0.0; 3]; vert_count],
            last_iteration_pos: vec![[0.0; 3]; vert_count],
            ..Default::default()
        }
    }
    pub fn vert_count(&self) -> usize { self.pos.len() }
    pub fn node_state_of(&self, node: i32) -> NodeSimState {
        self.node_state_index.iter().find(|&&(n, _)| n == node)
            .and_then(|&(_, i)| self.node_state.get(i as usize).copied())
            .unwrap_or_default()
    }
    pub fn set_node_state(&mut self, node: i32, state: NodeSimState) {
        if let Some(&(_, i)) = self.node_state_index.iter().find(|&&(n, _)| n == node) {
            if let Some(s) = self.node_state.get_mut(i as usize) { *s = state; }
        } else {
            let i = self.node_state.len() as i32;
            self.node_state.push(state);
            self.node_state_index.push((node, i));
            self.totnode = self.node_state.len() as i32;
        }
    }
    pub fn active_node_count(&self) -> usize {
        self.node_state.iter().filter(|s| s.is_active()).count()
    }
}

/// Brush parameters the cloth entry points read (stand-in for `Brush` fields).
#[derive(Clone, Copy, Debug, Default)]
pub struct ClothBrushParams {
    pub is_cloth_brush: bool,
    pub deform_grab: bool,
    pub deform_snake_hook: bool,
    pub simulation_area_global: bool,
    pub simulation_area_local: bool,
    pub sim_limit: f32,
    pub sim_falloff: f32,
    pub constraint_softbody_strength: f32,
    pub persistent: bool,
}
/// Non-cloth brushes that still deform through the simulation (grab/snake hook
/// variants and pose/elastic style deformers upstream).
pub fn is_cloth_deform_brush(p: &ClothBrushParams) -> bool {
    (p.is_cloth_brush && (p.deform_grab || p.deform_snake_hook))
        || (!p.is_cloth_brush && (p.deform_grab || p.deform_snake_hook))
}

/// Cursor drawing inputs (GPU submission itself is out of scope here).
#[derive(Clone, Copy, Debug)]
pub struct SimulationLimitsDraw {
    pub location: Float3,
    pub normal: Float3,
    pub radius: f32,
    pub line_width: f32,
    pub outline_color: Float3,
    pub alpha: f32,
}
pub fn simulation_limits_draw_params(location: Float3, normal: Float3, radius: f32,
    line_width: f32, outline_color: Float3, alpha: f32) -> SimulationLimitsDraw {
    SimulationLimitsDraw { location, normal, radius, line_width, outline_color, alpha }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constraint_type_values() {
        assert_eq!(ConstraintType::Structural as i32, 0);
        assert_eq!(ConstraintType::Pin as i32, 3);
        assert_eq!(ConstraintType::from_i32(2), Some(ConstraintType::Softbody));
        assert_eq!(ConstraintType::from_i32(9), None);
    }
    #[test]
    fn node_states() {
        let mut sim = SimulationData::new(4, 1.0, 0.1, 0.5, true);
        assert_eq!(sim.vert_count(), 4);
        assert_eq!(sim.deformation_pos.len(), 4);
        sim.set_node_state(7, NodeSimState::Active);
        sim.set_node_state(7, NodeSimState::Inactive);
        assert_eq!(sim.node_state_of(7), NodeSimState::Inactive);
        assert_eq!(sim.node_state_of(99), NodeSimState::Uninitialized);
        assert_eq!(sim.active_node_count(), 0);
    }
}
